"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const {createHash}=require("node:crypto");
const digest=x=>createHash("sha256").update(Buffer.from(x,"base64")).digest("hex");
module.exports=async function(browser,url){
  let distinctPhysicalTrajectories=0;
  for(const [size,language,width,height,environment,season,variant] of [
    [300,"en",1280,800,"grassland","spring","0"],
    [450,"zh",350,640,"wetland","summer","4294967295"],
    [300,"en",665,385,"wetland","winter","31758873"],
  ]){
    const origin=new URL(url).origin;
    const context=await browser.newContext({viewport:{width,height},locale:language,
      hasTouch:width<1000,serviceWorkers:"block",permissions:["clipboard-read","clipboard-write"]});
    try{
      const {generateNewWorld}=await import("../js/worldgen-recipe.mjs");
      const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
      const seed="Evolution 复现 🌱 "+size+" "+season;
      const old=generateNewWorld(size,seed,environment,S,season);
      const selected=Number(variant);
      assert.notEqual(old.terrain.simulationSeed,selected,"test needs genuinely independent starts");
      let blockedExternal=0;
      await context.route("**/*",r=>{
        if(new URL(r.request().url()).origin===origin)return r.continue();
        blockedExternal++;return r.abort();
      });
      await context.addInitScript(()=>{window.stopboot=true;});
      const page=await context.newPage(),errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      const link=new URL(url);link.searchParams.set("size",String(size));link.searchParams.set("lang",language);
      const ready=()=>page.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
      const id=()=>new URL(page.url()).searchParams.get("world");
      const waitNew=prior=>page.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==prior);
      const open=()=>page.locator(".world-manager-button").click();
      const close=()=>page.locator(".world-menu-heading button").click();
      const backup=async()=>{
        const d=page.waitForEvent("download");await page.locator(".world-backup-export").click();
        const b=JSON.parse(await fs.readFile(await(await d).path(),"utf8"));
        await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
        return b;
      };
      const state=()=>page.evaluate(()=>({tick:u.simulation_ticks(),random:Array.from(u.simulation_random_state())}));
      const save=async()=>{
        await page.locator(".world-save").click();
        await page.waitForFunction(()=>UI.state.worldStorage.status==="saved"&&!document.querySelector(".world-save")?.disabled);
      };
      const step=async()=>{
        await close();
        await page.evaluate(()=>{UI.pause();for(let i=0;i<256;i++)u.tick();});
        await open();
        return backup();
      };
      const prepare=async(label,value)=>{
        await page.locator(".world-name").fill(label);
        await page.locator(".world-new-size").selectOption(String(size));
        await page.locator(".world-terrain-options summary").click();
        await page.locator(".world-environment").selectOption(environment);
        await page.locator(".world-terrain-seed").fill(seed);
        await page.locator("[data-opening-season]").selectOption(season);
        await page.locator("[data-evolution-seed]").fill(value);
      };
      const snapFields=["format","size","cells","heat","ticks","random","birth","weather","sharedBed",
        "grassGerminations","grassSeedBirths","animalBirths","animalDeaths"];
      const equalSnapshot=(a,b,fields=snapFields)=>{
        for(const k of fields) assert.deepEqual(a.snapshot[k],b.snapshot[k],k);
      };
      await page.goto(link.href);await ready();await open();
      const originalId=id(),original=await state();assert.ok(originalId);
      await prepare("Evolution Auto","");
      await page.evaluate(()=>{
        const tx=IDBDatabase.prototype.transaction;
        let writes=0;
        IDBDatabase.prototype.transaction=function(stores,mode,...args){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){
            writes++;throw new DOMException("evolution preview must stay read-only","QuotaExceededError");
          }
          return tx.call(this,stores,mode,...args);
        };
        window.releaseEvolutionGuard=()=>{IDBDatabase.prototype.transaction=tx;return writes;};
      });
      const preview=page.locator("[data-opening-preview]");
      try{
        await page.locator("[data-evolution-seed]").fill("4294967296");
        await page.locator("[data-preview-opening]").click();
        const msg=language==="zh"?"演化种子请输入":"Enter an evolution seed";
        await page.locator(".world-error").filter({hasText:msg}).waitFor();
        await page.locator(".world-create-button").click();
        await page.waitForFunction(()=>UI.state.worldStorage.status==="error"&&
          !document.querySelector(".world-create-button")?.disabled);
        await page.locator(".world-error").filter({hasText:msg}).waitFor();
        assert.equal(id(),originalId);assert.deepEqual(await state(),original);
        await page.locator("[data-evolution-seed]").fill("");
        await page.locator("[data-preview-opening]").click();
        assert.equal(await preview.locator("[data-preview-evolution-seed]").textContent(),String(old.terrain.simulationSeed));
        assert.equal(id(),originalId);assert.deepEqual(await state(),original);
        for(const [k,v] of Object.entries(old.ledger))
          assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v));
        assert.ok(await page.locator(".world-menu").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      } finally {assert.equal(await page.evaluate(()=>window.releaseEvolutionGuard()),0);}
      await page.locator(".world-create-button").click();await waitNew(originalId);await ready();await open();
      const autoId=id(),auto=await backup();
      assert.deepEqual(auto.terrain,old.terrain);
      const autoLater=await step();
      await prepare("Evolution explicit "+variant,variant);
      await page.locator("[data-preview-opening]").click();
      assert.equal(await preview.locator("[data-preview-evolution-seed]").textContent(),variant);
      for(const [k,v] of Object.entries(old.ledger))
        assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v));
      await page.locator(".world-create-button").click();await waitNew(autoId);await ready();await open();
      const namedId=id(),named=await backup();
      assert.notEqual(namedId,autoId);
      assert.deepEqual(named.terrain,{...old.terrain,simulationSeed:selected});
      equalSnapshot(named,auto,snapFields.filter(k=>k!=="random"));
      assert.notDeepEqual(named.snapshot.random,auto.snapshot.random);
      const expected=await step();
      assert.equal(expected.snapshot.ticks,autoLater.snapshot.ticks);
      assert.notDeepEqual(expected.snapshot.random,autoLater.snapshot.random);
      const physicalTrajectoriesDiffer=expected.snapshot.cells!==autoLater.snapshot.cells||
        expected.snapshot.heat!==autoLater.snapshot.heat;
      if(physicalTrajectoriesDiffer)distinctPhysicalTrajectories++;
      await save();await page.reload();await ready();await open();
      assert.equal(id(),namedId);
      const restored=await backup();assert.deepEqual(restored.terrain,named.terrain);
      equalSnapshot(restored,expected);
      await page.locator(".world-recipe-copy").click();
      await page.waitForFunction(t=>document.querySelector(".world-recipe-status")?.textContent===t,
        language==="zh"?"已复制开局地图配方。":"Opening map recipe copied.");
      const recipeText=await page.evaluate(()=>navigator.clipboard.readText());
      assert.deepEqual(JSON.parse(recipeText),{kind:"sandspiel-map-recipe",size,...named.terrain});
      await page.locator(".world-recipe-options summary").click();
      await page.locator(".world-recipe-input").fill(recipeText);
      await page.locator(".world-recipe-name").fill("Evolution same explicit replay");
      await page.locator(".world-recipe-create").click();await waitNew(namedId);await ready();await open();
      assert.notEqual(id(),namedId);
      const replay=await backup();assert.deepEqual(replay.terrain,named.terrain);
      equalSnapshot(replay,named);
      const replayLater=await step();equalSnapshot(replayLater,expected);
      let backupRoundTrip=null;
      if(width===1280){
        const beforeImport=id();
        await page.locator(".world-backup-file").setInputFiles({name:"evolution-checkpoint.json",mimeType:"application/json",
          buffer:Buffer.from(JSON.stringify(expected))});
        await waitNew(beforeImport);await ready();await open();
        const restoredCopy=await backup();
        assert.deepEqual(restoredCopy.terrain,named.terrain);
        equalSnapshot(restoredCopy,expected);
        assert.notEqual(id(),namedId);
        backupRoundTrip=true;
      }
      const mask=await page.evaluate(()=>({h:document.documentElement.scrollWidth<=innerWidth+1,
        menu:document.querySelector(".world-menu")?.scrollWidth<=document.querySelector(".world-menu")?.clientWidth+1}));
      assert.deepEqual(mask,{h:true,menu:true});
      assert.equal(errors.length,0,errors.join("\n"));
      console.log("WORLD_EVOLUTION_SEED_BROWSER "+JSON.stringify({size,language,width,height,environment,season,
        defaultSeed:old.terrain.simulationSeed,explicitSeed:selected,initialTerrainDigest:digest(named.snapshot.cells),
        openingPhysicalBytesEqual:true,distinctActualRng:true,physicalTrajectoriesDiffer,repeatedNativeWasmSteps:256,
        repeatedCheckpointByteFields:snapFields.length,reloadPreservedRandom:true,
        previewReadOnly:true,invalidCreateReadOnly:true,actualPortableRecipe:true,backupRoundTrip,allowedExternal:0,blockedExternal}));
    }finally{await context.close();}
  }
  assert.ok(distinctPhysicalTrajectories>=1,"must observe at least one actual divergent physical trajectory");
};
