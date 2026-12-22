"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const {createHash}=require("node:crypto");
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
module.exports=async function(browser,url) {
  const {generateWorld}=await import("../js/worldgen.mjs");
  const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
  const cases=[
    [450,"en",1280,800,"wetland","spring",0,0],
    [300,"zh",330,575,"grassland","summer",96000,8],
    [450,"zh",667,375,"mountain","winter",288000,-16],
  ];
  for(const [size,lang,width,height,environment,season,tick,offset] of cases){
    const origin=new URL(url).origin;
    const context=await browser.newContext({viewport:{width,height},locale:lang,
      permissions:["clipboard-read","clipboard-write"],hasTouch:width<1000,serviceWorkers:"block"});
    try{
      await context.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await context.addInitScript(()=>{window.stopboot=true;});
      const page=await context.newPage(),errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      const entry=new URL(url);entry.searchParams.set("lang",lang);entry.searchParams.set("size",String(size));
      const ready=()=>page.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
      const id=()=>new URL(page.url()).searchParams.get("world");
      const waitNew=old=>page.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==old);
      const open=()=>page.locator(".world-manager-button").click();
      const close=()=>page.locator(".world-menu-heading button").click();
      const list=()=>page.evaluate(async()=>{
        const db=await new Promise((yes,no)=>{const q=indexedDB.open("sandspiel-worlds");q.onsuccess=()=>yes(q.result);q.onerror=no;});
        try{return await new Promise((yes,no)=>{
          const tx=db.transaction("worlds","readonly"),q=tx.objectStore("worlds").getAll();
          tx.oncomplete=()=>yes(q.result.map(({id,revision,format})=>({id,revision,format})));
          tx.onabort=no;
        });}finally{db.close();}
      });
      const backup=async()=>{
        const p=page.waitForEvent("download");await page.locator(".world-backup-export").click();
        const j=JSON.parse(await fs.readFile(await (await p).path(),"utf8"));
        await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
        return j;
      };
      const save=async()=>{
        await page.locator(".world-save").click();
        await page.waitForFunction(()=>UI.state.worldStorage.status==="saved"&&!document.querySelector(".world-save")?.disabled);
      };
      const seed=["Bare map 世界",size,environment,season].join(" / ");
      const base=generateWorld(size,seed,environment,S);
      assert.ok(base.ledger.seeds>0);
      const bare=Buffer.from(base.cells);
      let omitted=0;
      for(let i=0;i<bare.length;i+=4)if(bare[i]===S.Seed){bare.fill(0,i,i+4);omitted++;}
      const heat=Buffer.alloc(base.heat.length*2);
      base.heat.forEach((v,i)=>heat.writeInt16LE(v+offset,i*2));
      const opts=page.locator(".world-terrain-options summary");
      const flag=page.locator("[data-no-starting-seeds]");
      const preview=page.locator("[data-opening-preview]");
      const clickPreview=()=>page.locator("[data-preview-opening]").press("Enter");
      const seedCount=()=>preview.locator('[data-opening-resource="seeds"]').textContent();
      await page.goto(entry.href);await ready();await open();
      const original=id(),before=await list();
      await page.locator(".world-name").fill("Bare "+environment);
      await page.locator(".world-new-size").selectOption(String(size));
      await opts.click();
      await page.locator(".world-environment").selectOption(environment);
      await page.locator(".world-terrain-seed").fill(seed);
      await page.locator("[data-opening-season]").selectOption(season);
      await page.locator("[data-evolution-seed]").fill("0");
      assert.equal(await flag.isChecked(),false);
      await clickPreview();await preview.waitFor();assert.equal(await seedCount(),String(omitted));
      await flag.check();await preview.waitFor({state:"detached"});
      await page.evaluate(()=>{
        const native=IDBDatabase.prototype.transaction;let writes=0;
        IDBDatabase.prototype.transaction=function(s,mode,...rest){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){writes++;throw Error("preview writes");}
          return native.call(this,s,mode,...rest);
        };
        window.finishBarePreviewCheck=()=>{IDBDatabase.prototype.transaction=native;return writes;};
      });
      try{
        await clickPreview();await preview.waitFor();
        assert.equal(await seedCount(),"0");
        for(const k of ["liquid","soilWater","minerals"])
          assert.equal(await preview.locator('[data-opening-resource="'+k+'"]').textContent(),String(base.ledger[k]));
        const selectedImage=await preview.locator("[data-opening-image]").getAttribute("src");
        const entryField=page.locator(".world-terrain-seed");
        await preview.locator("[data-preview-another-opening]").press("Enter");
        const other=preview.locator("[data-preview-other-opening]");
        await other.waitFor();
        const alternateSeed=await entryField.inputValue();
        assert.ok(alternateSeed&&alternateSeed!==seed);
        const alternate=generateWorld(size,alternateSeed,environment,S);
        assert.equal(await seedCount(),"0");
        for(const k of ["liquid","soilWater","minerals"])
          assert.equal(await preview.locator('[data-opening-resource="'+k+'"]').textContent(),String(alternate.ledger[k]));
        assert.equal(await preview.locator("[data-preview-evolution-seed]").textContent(),"0");
        assert.equal(await page.locator("[data-opening-season]").inputValue(),season);
        assert.equal(await flag.isChecked(),true);
        await other.press("Enter");
        assert.equal(await entryField.inputValue(),seed);
        assert.equal(await preview.locator("[data-opening-image]").getAttribute("src"),selectedImage);
        assert.equal(await preview.locator("[data-preview-other-seed]").textContent(),alternateSeed);
        assert.equal(id(),original);
        assert.deepEqual(await list(),before);
        console.log("WORLD_PREVIEW_CHOICE_PRESERVES_DRAFT",JSON.stringify({size,lang,season,environment,evolution:0,noStartingSeeds:true,originalKept:true}));
      }finally{assert.equal(await page.evaluate(()=>window.finishBarePreviewCheck()),0);}
      assert.ok(await page.locator(".world-menu").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      await page.locator(".world-create-button").click();await waitNew(original);await ready();await open();
      const source=id(),initial=await backup();
      await page.locator("[data-saved-no-starting-seeds]").waitFor();
      assert.equal(initial.version,3);assert.equal(initial.snapshot.format,5);
      assert.equal(initial.snapshot.cells,bare.toString("base64"));assert.equal(initial.snapshot.heat,heat.toString("base64"));
      assert.equal(initial.snapshot.ticks,tick);
      assert.deepEqual(initial.terrain,{...base.terrain,simulationSeed:0,version:3,startSeason:season,noStartingSeeds:true});
      await page.locator(".world-recipe-copy").click();
      await page.waitForFunction(t=>document.querySelector(".world-recipe-status")?.textContent===t,
        lang==="zh"?"已复制开局地图配方。":"Opening map recipe copied.");
      const text=await page.evaluate(()=>navigator.clipboard.readText()),recipe=JSON.parse(text);
      assert.deepEqual(recipe,{kind:"sandspiel-map-recipe",size,...initial.terrain});
      await close();
      const edited=await page.evaluate(()=>{
        UI.pause();u.paint(19,16,1,species.Wall);
        const marker=u.species_at(19,16);
        for(let i=0;i<16;i++)u.tick();
        return {marker,ticks:u.simulation_ticks()};
      });
      assert.deepEqual(edited,{marker:S.Wall,ticks:tick+16});
      await open();await save();
      const saved=await backup();assert.deepEqual(saved.terrain,initial.terrain);
      assert.equal(saved.snapshot.ticks,tick+16);
      await page.reload();await ready();assert.equal(id(),source);
      assert.deepEqual(await page.evaluate(()=>({marker:u.species_at(19,16),ticks:u.simulation_ticks()})),edited);
      await open();await page.locator(".world-recipe-options summary").click();
      await page.locator(".world-recipe-name").fill("True rebuild");
      await page.locator(".world-recipe-input").fill(JSON.stringify({...recipe,noStartingSeeds:false}));
      const beforeBad=await list();
      await page.locator(".world-recipe-create").click();
      await page.locator(".world-error").filter({hasText:lang==="zh"?"版本不受支持":"unsupported map recipe"}).waitFor();
      assert.deepEqual(await list(),beforeBad);assert.equal(id(),source);
      await page.locator(".world-recipe-input").fill(text);
      await page.locator(".world-recipe-create").click();await waitNew(source);await ready();await open();
      const rebuilt=id(),regenerated=await backup();
      assert.deepEqual(regenerated.terrain,initial.terrain);
      for(const k of ["format","size","cells","heat","ticks","random","birth","weather","sharedBed"])
        assert.deepEqual(regenerated.snapshot[k],initial.snapshot[k],k);
      const savedBeforeInvalidBackup=await list();
      const input=page.locator(".world-backup-file");
      await input.setInputFiles({name:"mislabeled-legacy.sandspiel.json",mimeType:"application/json",
        buffer:Buffer.from(JSON.stringify({...saved,version:1}))});
      await page.locator(".world-error").waitFor();
      assert.deepEqual(await list(),savedBeforeInvalidBackup);assert.equal(id(),rebuilt);
      await input.setInputFiles({name:"bare.sandspiel.json",mimeType:"application/json",
        buffer:Buffer.from(JSON.stringify(saved))});
      await waitNew(rebuilt);await ready();await open();
      const imported=id(),restored=await backup();
      assert.equal(restored.version,3);
      assert.deepEqual(restored.terrain,saved.terrain);
      for(const k of ["cells","heat","ticks","random","birth","weather","sharedBed"])
        assert.deepEqual(restored.snapshot[k],saved.snapshot[k],k);
      await page.locator('.world-open[data-world-id="'+source+'"]').click();
      await waitNew(imported);await ready();
      assert.deepEqual(await page.evaluate(()=>({marker:u.species_at(19,16),ticks:u.simulation_ticks()})),edited);
      assert.equal((await list()).length,before.length+3);
      assert.deepEqual(errors,[]);
      console.log("NO_STARTING_SEEDS_BROWSER "+JSON.stringify({size,lang,environment,season,omitted,
        soilWater:base.ledger.soilWater,soilN:base.ledger.minerals,liquid:base.ledger.liquid,
        actualCellsSHA:hash(bare),actualHeatSHA:hash(heat),previewZeroWrites:true,
        originalRetained:true,rejectedMislabeledBackup:true,openedActualEditedBackup:true,rebuildExact:true,actualTicks:edited.ticks}));
    }finally{await context.close();}
  }
};
