"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const {createHash}=require("node:crypto");
const h=b=>createHash("sha256").update(b).digest("hex");
module.exports=async function(browser,url){
  const {generateWorld}=await import("../js/worldgen.mjs");
  const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
  const b64=b=>Buffer.from(b).toString("base64");
  for(const [size,language,width,height,environment,season,tick,number,offset,daylen] of [
    [450,"en",1280,800,"wetland","summer",96000,1,8,6400],
    [300,"zh",330,575,"grassland","winter",288000,3,-16,3200],
    [450,"zh",665,375,"mountain","autumn",192000,2,0,4800],
  ]){
    const origin=new URL(url).origin;
    const context=await browser.newContext({viewport:{width,height},locale:language,
      hasTouch:width<1000,serviceWorkers:"block",permissions:["clipboard-read","clipboard-write"]});
    try{
      await context.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await context.addInitScript(()=>{window.stopboot=true;});
      const page=await context.newPage(),errors=[];
      page.on("pageerror",err=>errors.push(err.message));
      const link=new URL(url);link.searchParams.set("lang",language);link.searchParams.set("size",String(size));
      const ready=()=>page.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
      const id=()=>new URL(page.url()).searchParams.get("world");
      const waitNew=old=>page.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==old);
      const open=()=>page.locator(".world-manager-button").click();
      const close=()=>page.locator(".world-menu-heading button").click();
      const physical=()=>page.evaluate(()=>({time:u.simulation_ticks(),season:Array.from(u.season_state()),marker:u.species_at(19,16)}));
      const list=()=>page.evaluate(async()=>{
        const db=await new Promise((resolve,reject)=>{
          const q=indexedDB.open("sandspiel-worlds");q.onsuccess=()=>resolve(q.result);q.onerror=()=>reject(q.error);
        });
        try{return await new Promise((resolve,reject)=>{
          const tx=db.transaction("worlds","readonly"),req=tx.objectStore("worlds").getAll();
          tx.oncomplete=()=>resolve(req.result.map(({id,revision,format})=>({id,revision,format})));
          tx.onabort=()=>reject(tx.error);
        });}finally{db.close();}
      });
      const backup=async()=>{
        const d=page.waitForEvent("download");await page.locator(".world-backup-export").click();
        const j=JSON.parse(await fs.readFile(await(await d).path(),"utf8"));
        await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
        return j;
      };
      const save=async()=>{
        await page.locator(".world-save").click();
        await page.waitForFunction(()=>UI.state.worldStorage.status==="saved"&&!document.querySelector(".world-save")?.disabled);
      };
      const seed="Season 复现 "+size+" 🌱 "+environment;
      const base=generateWorld(size,seed,environment,S);
      const heat=Buffer.alloc(base.heat.length*2);
      base.heat.forEach((v,i)=>heat.writeInt16LE(v+offset,i*2));
      await page.goto(link.href);await ready();await open();
      const blank=id();assert.ok(blank);
      const before=await list(),prior=await physical();
      await page.locator(".world-name").fill("Opening "+season);
      await page.locator(".world-new-size").selectOption(String(size));
      await page.locator(".world-terrain-options summary").click();
      await page.locator(".world-environment").selectOption(environment);
      const selector=page.locator("[data-opening-season]");
      assert.equal(await selector.inputValue(),"spring");
      await page.locator(".world-terrain-seed").fill(seed);
      await page.locator("[data-preview-opening]").press("Enter");
      const preview=page.locator("[data-opening-preview]");
      await preview.waitFor();
      await selector.selectOption(season);
      await preview.waitFor({state:"detached"});
      await page.evaluate(()=>{
        const tx=IDBDatabase.prototype.transaction;
        let writes=0;
        IDBDatabase.prototype.transaction=function(stores,mode,...args){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){
            writes++;
            throw new DOMException("preview must stay read-only","QuotaExceededError");
          }
          return tx.call(this,stores,mode,...args);
        };
        window.endOpeningGuard=()=>{IDBDatabase.prototype.transaction=tx;return writes;};
      });
      try{
        await page.locator("[data-preview-opening]").press("Enter");
        await preview.locator(`[data-preview-opening-season="${season}"]`).waitFor();
        for(const [k,v] of Object.entries(base.ledger)){
          assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v));
        }
        assert.equal(id(),blank);assert.deepEqual(await physical(),prior);assert.deepEqual(await list(),before);
      }finally{assert.equal(await page.evaluate(()=>window.endOpeningGuard()),0);}
      assert.ok(await page.locator(".world-menu").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      await page.locator(".world-create-button").click();await waitNew(blank);await ready();await open();
      const source=id(),pristine=await backup();
      await page.locator(`[data-saved-opening-season="${season}"]`).waitFor();
      const clock=await physical();
      assert.deepEqual(clock,{time:tick,season:[number,number*10,1,100,daylen,offset],marker:0});
      assert.equal(pristine.kind,"sandspiel-world-backup");assert.equal(pristine.version,2);
      assert.deepEqual(pristine.terrain,{...base.terrain,version:2,startSeason:season});
      assert.equal(pristine.snapshot.format,5);
      assert.equal(pristine.snapshot.ticks,tick);
      assert.equal(pristine.snapshot.cells,b64(base.cells));
      assert.equal(pristine.snapshot.heat,b64(heat));
      await page.locator(".world-recipe-copy").click();
      await page.waitForFunction(t=>document.querySelector(".world-recipe-status")?.textContent===t,
        language==="zh"?"已复制开局地图配方。":"Opening map recipe copied.");
      const text=await page.evaluate(()=>navigator.clipboard.readText());
      const recipe=JSON.parse(text);
      assert.deepEqual(recipe,{kind:"sandspiel-map-recipe",size,...pristine.terrain});
      await close();
      const painted=await page.evaluate(()=>{
        UI.pause();u.paint(19,16,1,species.Wall);
        const mark=u.species_at(19,16);
        for(let i=0;i<64;i++)u.tick();
        return mark;
      });
      assert.equal(painted,S.Wall,"the deliberately edited marker was really painted");
      const edited=await physical();assert.equal(edited.time,tick+64);assert.equal(edited.marker,S.Wall);
      await open();await save();
      const progressed=await backup();assert.equal(progressed.snapshot.ticks,tick+64);
      assert.deepEqual(progressed.terrain,pristine.terrain);
      await page.reload();await ready();
      assert.equal(id(),source);assert.deepEqual(await physical(),edited);
      await open();await page.locator(".world-recipe-options summary").click();
      const form=page.locator(".world-recipe-input");
      await page.locator(".world-recipe-name").fill("Rebuilt "+season);
      const saved=await list();
      await form.fill(JSON.stringify({...recipe,startSeason:"spring"}));
      await page.locator(".world-recipe-create").click();
      await page.locator(".world-error").filter({hasText:language==="zh"?"版本不受支持":"unsupported map recipe"}).waitFor();
      assert.equal(id(),source);assert.deepEqual(await list(),saved);assert.deepEqual(await physical(),edited);
      await form.fill(text);await page.locator(".world-recipe-create").click();
      await waitNew(source);await ready();await open();
      const rebuilt=id(),opening=await backup();
      assert.deepEqual(await physical(),clock);assert.deepEqual(opening.terrain,pristine.terrain);
      for(const k of ["format","size","cells","heat","ticks","random","birth","weather","sharedBed"]){
        assert.deepEqual(opening.snapshot[k],pristine.snapshot[k],k);
      }
      const input=page.locator(".world-backup-file");
      await input.setInputFiles({name:"seasonal.sandspiel.json",mimeType:"application/json",
        buffer:Buffer.from(JSON.stringify(progressed))});
      await waitNew(rebuilt);await ready();await open();
      const imported=id(),roundTrip=await backup();
      assert.deepEqual(await physical(),edited);
      assert.equal(roundTrip.version,2);assert.equal(roundTrip.snapshot.ticks,tick+64);
      assert.deepEqual(roundTrip.terrain,pristine.terrain);
      assert.equal(roundTrip.snapshot.cells,progressed.snapshot.cells);
      assert.equal(roundTrip.snapshot.heat,progressed.snapshot.heat);
      await page.locator(`.world-open[data-world-id="${source}"]`).click();
      await waitNew(imported);await ready();assert.equal(id(),source);assert.deepEqual(await physical(),edited);
      assert.equal((await list()).length,before.length+3);
      let cloudSameWorldPreserved=null,cloudHistoryProtected=null;
      if(language==="en"){
        // Cloud compatibility has two distinct observable cases: this real
        // run's recorded observations can't be dropped, but a local older
        // checkpoint with no such history still supports same-id replacement.
        const fieldSizes={grassSeedBirths:3,grassGerminations:3,animalBirths:3,animalDeaths:11};
        const signal=Object.entries(fieldSizes).map(([k,width])=>{
          const p=progressed.snapshot[k];
          return [k,p===undefined?{present:false,days:0,counts:0}:{
            present:true,days:(p.length-1)/width,
            counts:p.slice(1).reduce((s,x,i)=>i%width===0?s:s+x,0),
          }];
        });
        const protectedFields=signal.filter(([,v])=>v.days>1||v.counts>0).map(([k])=>k);
        console.log("SEASON_CLOUD_OBSERVED "+JSON.stringify({size,tick:edited.time,signal,protectedFields}));
        assert.ok(protectedFields.length>0,"the real 64-step seasonal fixture must demonstrate its local history");

        assert.equal(progressed.snapshot.format,5);
        const physicalCloud=Object.fromEntries(["format","size","cells","heat","ticks","history","random","birth","weather"]
          .filter(k=>Object.hasOwn(progressed.snapshot,k)).map(k=>[k,progressed.snapshot[k]]));
        physicalCloud.ticks=edited.time+8;
        let activeCloudId=source,fakeCalls=0;
        const requested=[];
        await page.route("**/save-api/**",route=>{
          const req=route.request(),where=new URL(req.url());
          if(where.origin!==origin)return route.abort();
          if(req.method()==="PUT")return route.fulfill({status:409,json:{error:"fixture_conflict"}});
          if(req.method()!=="GET")return route.abort();
          fakeCalls++;
          const meta={id:activeCloudId,name:"Same linked seasonal world",size,revision:2};
          if(where.pathname==="/save-api/session")return route.fulfill({json:{authenticated:true,checkpoint:2}});
          if(where.pathname==="/save-api/worlds")return route.fulfill({json:{worlds:[meta]}});
          if(where.pathname==="/save-api/worlds/"+activeCloudId){
            requested.push(activeCloudId);
            return route.fulfill({json:{...meta,snapshot:physicalCloud}});
          }
          return route.fulfill({status:404,json:{}});
        });
        const cloud=page.locator(".world-cloud"),openRemote=cloud.getByRole("button",{name:"Open",exact:true});
        const linkFor=async target=>{
          const local=(await list()).find(w=>w.id===target);
          const key="sandspiel-cloud-link:"+target,initial={cloudRevision:1,localRevision:local.revision};
          await page.evaluate(({key,initial})=>localStorage.setItem(key,JSON.stringify(initial)),{key,initial});
          return {local,key,initial};
        };
        const protectedLink=await linkFor(source);
        await open();
        await openRemote.click();
        await cloud.getByText(protectedFields.includes("grassSeedBirths")
          ?"Local grass seed records kept. Save the cloud version as a copy."
          :"Local ecology records kept. Save the cloud version as a copy.",{exact:true}).waitFor();
        assert.equal(id(),source);
        assert.deepEqual(await physical(),edited);
        assert.deepEqual((await list()).find(w=>w.id===source),protectedLink.local);
        assert.deepEqual(await page.evaluate(k=>JSON.parse(localStorage.getItem(k)),protectedLink.key),protectedLink.initial);
        const protectedBackup=await backup();
        assert.deepEqual(protectedBackup.terrain,pristine.terrain);
        assert.deepEqual(protectedBackup.snapshot,progressed.snapshot);
        cloudHistoryProtected=true;

        // This independent imported fixture represents a saved old client
        // whose local file lacks the four records, not a deletion in source.
        const compatibleFixture={...progressed,snapshot:{...progressed.snapshot}};
        for(const field of Object.keys(fieldSizes))delete compatibleFixture.snapshot[field];
        await page.locator(".world-backup-file").setInputFiles({name:"legacy-seasonal-without-observations.sandspiel.json",
          mimeType:"application/json",buffer:Buffer.from(JSON.stringify(compatibleFixture))});
        await waitNew(source);await ready();
        const compatible=id();
        assert.notEqual(compatible,source);
        assert.deepEqual(await physical(),edited);
        assert.equal((await list()).length,before.length+4);
        activeCloudId=compatible;
        const allowedLink=await linkFor(compatible);
        await open();
        const moved=page.waitForEvent("domcontentloaded");
        await openRemote.click();
        await moved;await ready();assert.equal(id(),compatible);
        assert.equal((await physical()).time,edited.time+8);
        assert.deepEqual(await page.evaluate(k=>JSON.parse(localStorage.getItem(k)),allowedLink.key),
          {cloudRevision:2,localRevision:allowedLink.local.revision+1});
        await open();const afterPull=await backup();
        assert.deepEqual(afterPull.terrain,pristine.terrain);
        assert.equal(afterPull.version,2);assert.equal(afterPull.snapshot.ticks,edited.time+8);
        assert.equal(afterPull.snapshot.cells,progressed.snapshot.cells);
        assert.equal(afterPull.snapshot.heat,progressed.snapshot.heat);
        assert.deepEqual(requested,[source,compatible]);
        assert.ok(fakeCalls>=6);
        cloudSameWorldPreserved=true;
      }

      assert.deepEqual(errors,[]);
      console.log("WORLD_OPENING_SEASON_BROWSER "+JSON.stringify({size,language,season,tick,offset,daylen,
        actualClock:true,actualHeat:true,unchangedTerrain:true,previewZeroWrites:true,invalidRecipeZeroWrites:true,
        dedicatedRestore:true,originalRetained:true,cloudSameWorldPreserved,cloudHistoryProtected,gridSHA:h(Buffer.from(pristine.snapshot.cells,"base64")),
        heatSHA:h(Buffer.from(pristine.snapshot.heat,"base64"))}));
    }finally {await context.close();}
  }
  await require("./world-wet-shore-browser.cjs")(browser,url);
};
