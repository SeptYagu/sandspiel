"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const {createHash}=require("node:crypto");
const h=b=>createHash("sha256").update(b).digest("hex");
module.exports=async function(browser,url){
  const {generateNewWorld}=await import("../js/worldgen-recipe.mjs");
  const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
  const b64=b=>Buffer.from(b).toString("base64");
  for(const [size,lang,width,height,seed,season,bare] of [
    [300,"en",1280,800,"shore-prewet-20261224-c-300-spring","spring",false],
    [450,"zh",330,575,"seed-hydration-20261224-h-450-autumn","autumn",true],
  ]){
    const origin=new URL(url).origin;
    const context=await browser.newContext({viewport:{width,height},locale:lang,
      hasTouch:width<1000,serviceWorkers:"block",permissions:["clipboard-read","clipboard-write"]});
    try{
      await context.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await context.addInitScript(()=>{window.stopboot=true;});
      const page=await context.newPage(),errors=[];
      page.on("pageerror",err=>errors.push(err.message));
      const link=new URL(url);link.searchParams.set("lang",lang);link.searchParams.set("size",String(size));
      const ready=()=>page.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
      const id=()=>new URL(page.url()).searchParams.get("world");
      const waitNew=old=>page.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==old);
      const open=()=>page.locator(".world-manager-button").click();
      const list=()=>page.evaluate(async()=>{
        const db=await new Promise((resolve,reject)=>{const q=indexedDB.open("sandspiel-worlds");q.onsuccess=()=>resolve(q.result);q.onerror=()=>reject(q.error);});
        try{return await new Promise((resolve,reject)=>{
          const tx=db.transaction("worlds","readonly"),req=tx.objectStore("worlds").getAll();
          tx.oncomplete=()=>resolve(req.result.map(({id,revision,format,terrain})=>({id,revision,format,terrain})));
          tx.onabort=()=>reject(tx.error);
        });}finally{db.close();}
      });
      const backup=async()=>{
        const d=page.waitForEvent("download");await page.locator(".world-backup-export").click();
        const j=JSON.parse(await fs.readFile(await(await d).path(),"utf8"));
        await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);return j;
      };
      const base=generateNewWorld(size,seed,"grassland",S,season,0,bare,false);
      const wet=generateNewWorld(size,seed,"grassland",S,season,0,bare,true);
      const heat=Buffer.alloc(wet.heat.length*2);wet.heat.forEach((v,i)=>heat.writeInt16LE(v,i*2));
      await page.goto(link.href);await ready();
      await page.evaluate(()=>{UI.pause();u.paint(19,16,1,species.Wall)});
      await open();
      const beforeId=id();assert.ok(beforeId);
      const old=await backup(),before=await list();
      await page.locator(".world-name").fill("Wet meadow "+lang);
      await page.locator(".world-new-size").selectOption(String(size));
      await page.locator(".world-terrain-options summary").click();
      const env=page.locator(".world-environment");
      await env.selectOption("wetland");assert.equal(await page.locator("[data-wet-shore]").count(),0);
      await env.selectOption("grassland");
      const option=page.locator("[data-wet-shore]");assert.equal(await option.isChecked(),false);
      await option.check();await env.selectOption("wetland");assert.equal(await option.count(),0);
      await env.selectOption("grassland");assert.equal(await option.isChecked(),false);
      await page.locator(".world-terrain-seed").fill(seed);
      await page.locator("[data-evolution-seed]").fill("0");
      await page.locator("[data-opening-season]").selectOption(season);
      if(bare)await page.locator("[data-no-starting-seeds]").check();
      await page.locator("[data-preview-opening]").press("Enter");
      const preview=page.locator("[data-opening-preview]");await preview.waitFor();
      for(const [k,v] of Object.entries(base.ledger))assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v));
      await option.check();await preview.waitFor({state:"detached"});
      await page.evaluate(()=>{
        const tx=IDBDatabase.prototype.transaction;let writes=0;
        IDBDatabase.prototype.transaction=function(stores,mode,...args){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){writes++;throw new DOMException("preview must stay read-only","QuotaExceededError");}
          return tx.call(this,stores,mode,...args);
        };
        window.endOpeningGuard=()=>{IDBDatabase.prototype.transaction=tx;return writes;};
      });
      try{
        await page.locator("[data-preview-opening]").press("Enter");
        await preview.locator("[data-preview-wet-shore]").waitFor();
        for(const[k,v]of Object.entries(wet.ledger))assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v));
        await preview.locator("[data-preview-another-opening]").click();
        await preview.locator("[data-preview-other-opening]").waitFor();
        assert.notEqual(await page.locator(".world-terrain-seed").inputValue(),seed);assert.ok(await option.isChecked());
        await preview.locator("[data-preview-other-opening]").click();
        assert.equal(await page.locator(".world-terrain-seed").inputValue(),seed);
        await preview.locator("[data-preview-wet-shore]").waitFor();
        for(const[k,v]of Object.entries(wet.ledger))assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v));
        assert.equal(id(),beforeId);assert.deepEqual(await list(),before);
        assert.equal(await page.evaluate(()=>u.species_at(19,16)),S.Wall);
      }finally{assert.equal(await page.evaluate(()=>window.endOpeningGuard()),0);}
      assert.ok(wet.ledger.soilWater>base.ledger.soilWater&&wet.ledger.minerals>base.ledger.minerals);
      assert.ok(await page.locator(".world-menu").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      await page.locator(".world-create-button").click();await waitNew(beforeId);await ready();await open();
      const created=id(),opening=await backup();
      await page.locator("[data-saved-wet-shore]").waitFor();
      assert.equal(opening.version,4);assert.deepEqual(opening.terrain,wet.terrain);
      assert.equal(opening.snapshot.cells,b64(wet.cells));assert.equal(opening.snapshot.heat,b64(heat));
      assert.equal(opening.snapshot.ticks,wet.openingTicks);
      await page.locator(".world-recipe-copy").click();
      await page.waitForFunction(t=>document.querySelector(".world-recipe-status")?.textContent===t,lang==="zh"?"已复制开局地图配方。":"Opening map recipe copied.");
      const recipe=await page.evaluate(()=>navigator.clipboard.readText());
      assert.deepEqual(JSON.parse(recipe),{kind:"sandspiel-map-recipe",size,...wet.terrain});
      await page.locator(".world-recipe-options summary").click();
      const field=page.locator(".world-recipe-input");await page.locator(".world-recipe-name").fill("Rebuilt");
      const beforeRebuild=await list();
      await field.fill(JSON.stringify({...JSON.parse(recipe),wetShore:false}));
      await page.locator(".world-recipe-create").click();
      await page.locator(".world-error").filter({hasText:lang==="zh"?"版本不受支持":"unsupported map recipe"}).waitFor();
      assert.equal(id(),created);assert.deepEqual(await list(),beforeRebuild);
      await field.fill(recipe);await page.locator(".world-recipe-create").click();await waitNew(created);await ready();await open();
      const rebuilt=id(),copy=await backup();assert.deepEqual(copy.terrain,opening.terrain);
      for(const k of ["format","size","cells","heat","ticks","random","birth","weather","sharedBed"])assert.deepEqual(copy.snapshot[k],opening.snapshot[k],k);
      await page.locator(".world-backup-file").setInputFiles({name:"wetmeadow.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(opening))});
      await waitNew(rebuilt);await ready();await open();
      const imported=id(),roundTrip=await backup();assert.equal(roundTrip.version,4);
      assert.deepEqual(roundTrip.terrain,opening.terrain);assert.equal(roundTrip.snapshot.cells,opening.snapshot.cells);
      assert.equal(roundTrip.snapshot.heat,opening.snapshot.heat);
      await page.locator(`.world-open[data-world-id="${beforeId}"]`).click();await waitNew(imported);await ready();await open();
      const restored=await backup();assert.equal(restored.version,old.version);
      assert.equal(restored.snapshot.cells,old.snapshot.cells);assert.equal(restored.snapshot.heat,old.snapshot.heat);
      assert.equal(restored.snapshot.ticks,old.snapshot.ticks);assert.deepEqual(restored.terrain,old.terrain);
      assert.equal((await list()).length,before.length+3);
      assert.deepEqual(errors,[]);
      console.log("WORLD_WET_SHORE_BROWSER "+JSON.stringify({size,lang,bare,seed,season,defaultUnchanged:true,
        previewZeroWrites:true,realSnapshotMatches:true,invalidRecipeZeroWrites:true,recipeAndBackupRestoration:true,oldWorldPreserved:true,
        gridSHA:h(Buffer.from(opening.snapshot.cells,"base64")),heatSHA:h(Buffer.from(opening.snapshot.heat,"base64"))}));
    }finally{await context.close();}
  }
};
