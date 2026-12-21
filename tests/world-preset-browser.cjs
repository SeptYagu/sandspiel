"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const {createHash}=require("node:crypto");
const sha=x=>createHash("sha256").update(x).digest("hex");
const close=(page)=>page.keyboard.press("Escape");
module.exports=async function(browser,url) {
  const {generateWorld}=await import("../js/worldgen.mjs");
  const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
  // Independently frozen from the actual v274 public receipts. The fixture
  // never reads the new production preset definitions for its expectations.
  const cases=[
    {id:"meadow",size:300,world:"grassland",word:"开局草甸",zh:true,w:320,h:568,
      totals:[295,40820,55775,25],hash:"2969d81820d596dbd1917e8ad3ee19c866c80b93d880c9b20b57cf679853029f"},
    {id:"wetland",size:450,world:"wetland",word:"Wetland shallows",zh:false,w:1280,h:800,
      totals:[2572,185714,195138,17],hash:"c7bf2c1a5a1b6da2b34a6f6271808a21db42edeb9d0864f0ac3107dd1825239d"},
    {id:"ridge",size:450,world:"mountain",word:"山地坡谷",zh:true,w:667,h:375,
      totals:[71,32218,38586,28],hash:"d02076b421aa5f8f4c9c8577d50d940543d44b1de0c95fabaa85cca0d10051ff"},
    ...[{word:"Deep natural lake",zh:false,w:1280,h:800},{word:"天然深湖",zh:true,w:320,h:568}].map(l=>({
      ...l,id:"lake",size:450,world:"wetland",seed:"dry-ridges-native-heldout-20261221-01",
      totals:[2455,178340,190266,32],hash:"3e0d64c8d8d50f7b56512d297632954e469609eaefbf783ee76f7fbe665dcab4"
    })),
  ];
  const order=["meadow","wetland","ridge","lake"];
  for(const p of cases) {
    const lang=p.zh?"zh":"en";
    const c=await browser.newContext({viewport:{width:p.w,height:p.h},locale:lang,hasTouch:p.w<1000,serviceWorkers:"block"});
    const origin=new URL(url).origin;
    try{
      await c.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await c.addInitScript(()=>{window.stopboot=true;});
      const page=await c.newPage(),errors=[];
      page.on("pageerror",error=>errors.push(error.message));
      const entry=new URL(url);entry.searchParams.set("lang",lang);entry.searchParams.set("size",p.size);
      const ready=()=>page.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,p.size);
      const id=()=>new URL(page.url()).searchParams.get("world");
      const open=()=>page.locator(".world-manager-button").click();
      const marker=()=>page.evaluate(()=>[u.species_at(19,16),u.simulation_ticks()]);
      const dialog=page.locator(".world-menu");
      const selector=page.locator("[data-opening-preset]");
      const preview=page.locator("[data-opening-preview]");
      const summary=()=>page.locator(".world-terrain-options summary").click();
      const name=page.locator(".world-name"), size=page.locator(".world-new-size");
      const environment=page.locator(".world-environment"), seedField=page.locator(".world-terrain-seed");
      const changed=old=>page.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==old);
      const save=async()=>{
        await page.locator(".world-save").click();
        await page.waitForFunction(()=>window.UI.state.worldStorage.status==="saved"&&!document.querySelector(".world-save")?.disabled);
      };
      const index=()=>page.evaluate(async()=>{
        const db=await new Promise((resolve,reject)=>{
          const q=indexedDB.open("sandspiel-worlds");q.onsuccess=()=>resolve(q.result);q.onerror=()=>reject(q.error);
        });
        try{
          return await new Promise((resolve,reject)=>{
            const tx=db.transaction("worlds","readonly"), r=tx.objectStore("worlds").getAll();
            tx.oncomplete=()=>resolve(r.result.map(x=>[x.id,x.revision,x.format]).sort());
            tx.onabort=()=>reject(tx.error);
          });
        }finally{db.close();}
      });
      const download=async()=>{
        const event=page.waitForEvent("download");
        await page.locator(".world-backup-export").click();
        const backup=JSON.parse(await fs.readFile(await (await event).path(),"utf8"));
        await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
        return backup;
      };
      const title=()=>p.word;
      const expectedSeed=p.seed??"复现 A \\ 🌱 "+p.size+" "+p.world;
      const real=generateWorld(p.size,expectedSeed,p.world,S);
      const totals=map=>["liquid","soilWater","minerals","seeds"].map(k=>map[k]);
      assert.deepEqual(totals(real.ledger),p.totals);
      assert.equal(sha(Buffer.from(real.cells).toString("base64")),p.hash);
      if(p.id==="lake"){
        let literalBottoms=0,maxDepth=0;
        for(let x=0;x<p.size;x++){
          let depth=0;
          for(let y=0;y<p.size;y++){
            const j=(x*p.size+y)*4;
            if(real.cells[j]!==S.Water)continue;
            depth++;
            if(y+1<p.size&&real.cells[j+4]!==S.Water){
              assert.deepEqual(Array.from(real.cells.subarray(j+4,j+7)),[S.Soil,6,6]);
              literalBottoms++;
            }
          }
          maxDepth=Math.max(maxDepth,depth);
        }
        assert.deepEqual([literalBottoms,maxDepth],[117,38]);
      }
      await page.goto(entry.href);await ready();
      await page.evaluate(()=>{if(!UI.state.paused)UI.pause();u.paint(19,16,1,species.Stone);u.restore_simulation_ticks(9605);});
      await open();await save();
      const original=id(),start=await index();
      assert.deepEqual(await marker(),[13,9605]);
      await summary();
      await page.evaluate(()=>{
        const original=IDBDatabase.prototype.transaction;
        let trials=0;
        IDBDatabase.prototype.transaction=function(store,mode,...extra){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){
            trials++;throw new DOMException("A preset preview cannot write saves","QuotaExceededError");
          }
          return original.call(this,store,mode,...extra);
        };
        window.restorePresetGuard=()=>{IDBDatabase.prototype.transaction=original;return trials;};
      });
      let attempts;
      try{
        assert.equal(await selector.locator("option").count(),5);
        await size.selectOption(p.size===300?"450":"300");
        // Select using actual keyboard UI; the first item is the custom choice.
        await selector.focus();await selector.press("Home");
        for(let i=0;i<order.indexOf(p.id)+1;i++)await selector.press("ArrowDown");
        assert.equal(await selector.inputValue(),p.id);
        assert.equal(await selector.locator("option:checked").textContent(),p.word+" · "+p.size+"×"+p.size);
        assert.equal(await name.inputValue(),title());
        assert.equal(await size.inputValue(),String(p.size));
        assert.equal(await environment.inputValue(),p.world);
        assert.equal(await seedField.inputValue(),expectedSeed);
        assert.equal(await preview.count(),0,"preset selects parameters only");
        await page.locator("[data-preview-opening]").press("Enter");await preview.waitFor();
        const img=page.locator("[data-opening-image]");
        await img.evaluate(x=>x.decode());
        assert.equal(await img.evaluate(x=>x.naturalWidth),p.size);
        const numbers=await Promise.all(["liquid","soilWater","minerals","seeds"].map(async k=>Number(await page.locator(`[data-opening-resource="${k}"]`).textContent())));
        assert.deepEqual(numbers,p.totals);
        assert.deepEqual(await index(),start);assert.deepEqual(await marker(),[13,9605]);assert.equal(id(),original);
        assert.ok(await dialog.evaluate(el=>el.scrollWidth<=el.clientWidth+1),"dialog fits actual viewport");
        // Edits clear the preset and invalidate the old rendered resource ledger.
        await seedField.fill(expectedSeed+" edited");
        assert.equal(await selector.inputValue(),"");await preview.waitFor({state:"detached"});
        await selector.selectOption(p.id);assert.equal(await seedField.inputValue(),expectedSeed);
        await size.selectOption(p.size===300?"450":"300");assert.equal(await selector.inputValue(),"");
        await selector.selectOption(p.id);await environment.selectOption("desert");assert.equal(await selector.inputValue(),"");
        await selector.selectOption(p.id);
        await close(page);await dialog.waitFor({state:"detached"});
        assert.deepEqual(await index(),start);assert.equal(id(),original);assert.deepEqual(await marker(),[13,9605]);
      }finally{attempts=await page.evaluate(()=>window.restorePresetGuard());}
      assert.equal(attempts,0);
      await open();await summary();await name.fill("Custom saved name "+p.size);
      await selector.selectOption(p.id);assert.equal(await name.inputValue(),"Custom saved name "+p.size,"preserving a name already typed");
      await page.locator(".world-create-button").click();await changed(original);await ready();
      const first=id();assert.notEqual(first,original);assert.deepEqual(await marker(),[0,0]);
      await open();
      const copied=await download();
      assert.equal(copied.name,"Custom saved name "+p.size);
      assert.deepEqual(copied.terrain,real.terrain);
      assert.equal(copied.snapshot.cells,Buffer.from(real.cells).toString("base64"));
      const heat=Buffer.alloc(real.heat.length*2);
      real.heat.forEach((v,i)=>heat.writeInt16LE(v,2*i));
      assert.equal(copied.snapshot.heat,heat.toString("base64"));
      assert.equal(copied.snapshot.ticks,0);assert.ok(copied.snapshot.random);
      assert.equal((await index()).length,start.length+1);
      await close(page);await dialog.waitFor({state:"detached"});
      await page.evaluate(()=>{if(!UI.state.paused)UI.pause();u.paint(19,16,1,species.Wall);u.restore_simulation_ticks(1205);});
      await open();await save();await page.reload();await ready();assert.deepEqual(await marker(),[1,1205]);
      await open();await page.locator(`.world-open[data-world-id="${original}"]`).click();await changed(first);await ready();
      assert.deepEqual(await marker(),[13,9605]);assert.deepEqual(errors,[]);
      console.log("WORLD_PRESET_BROWSER "+JSON.stringify({case:p.id,language:lang,size:p.size,environment:p.world,w:p.w,h:p.h,
        realOpening:true,ledger:real.ledger,openingGrid:sha(copied.snapshot.cells),fullHeatSame:true,editableReload:true,
        originalRetained:true,selectionAndPreviewNoWrites:true,customVerified:true,cancelUnchanged:true}));
    }finally{await c.close();}
  }
};
