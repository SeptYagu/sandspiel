"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const crypto = require("node:crypto");
const hash = text => crypto.createHash("sha256").update(text).digest("hex");
module.exports = async function(browser,url) {
  const {generateWorld}=await import("../js/worldgen.mjs");
  const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
  const palette=new Map([[S.Empty,[27,41,56]],[S.Wall,[132,139,147]],[S.Water,[60,153,222]],
    [S.Stone,[70,77,87]],[S.Sand,[220,194,117]],[S.Seed,[229,244,101]],[S.Soil,[151,110,79]]]);
  const b64=bytes=>Buffer.from(bytes).toString("base64");
  const {terrainPreviewSites}=await import("../js/terrain-preview.mjs");
  // Synthetic structural negatives: diagonal corners and the linear array
  // seam do not connect; wet Soil and a capping solid are not liquid cells.
  const n=300, bounded=new Uint8Array(n*n*4), temps=new Int16Array(n*n).fill(18);
  const at=(x,y)=>x*n+y;
  const put=(x,y,s,a=0,b=0)=>bounded.set([s,a,b,0],4*at(x,y));
  for(const [x,y] of [[0,299],[1,0],[3,3],[3,4],[4,4],[5,5]])put(x,y,S.Water);
  for(let x=20;x<=25;x++){put(x,10,S.Seed);put(x,11,S.Soil,7,4);}
  put(21,11,S.Soil,7,0);put(22,11,S.Soil,0,4);temps[at(23,11)]=0;
  put(24,9,S.Stone);put(25,11,S.Stone);put(36,0,S.Seed);put(37,299,S.Seed);
  const unchanged=[hash(bounded),hash(Buffer.from(temps.buffer))];
  assert.deepEqual(terrainPreviewSites(n,bounded,temps,S),{waterBodies:4,largestWaterBody:3,sites:[at(20,10)]});
  assert.deepEqual([hash(bounded),hash(Buffer.from(temps.buffer))],unchanged);
  assert.deepEqual(terrainPreviewSites(n,new Uint8Array(bounded.length),temps,S),{waterBodies:0,largestWaterBody:0,sites:[]});
  assert.throws(()=>terrainPreviewSites(n,bounded,new Int16Array(3),S),RangeError);
  console.log("WORLD_OPENING_SITES_GUARD "+JSON.stringify({
    diagonalDisconnected:true,arraySeamDisconnected:true,noWaterIsZero:true,
    dryBarrenFrozenCappedWrongBedExcluded:true,noWrites:true}));

  // Test oracle independent of the product's typed flood-fill queue.
  function oracle(map,size){
    const unseen=new Set(),sites=[];
    const cell=(x,y,c=0)=>map.cells[(x*size+y)*4+c];
    for(let x=0;x<size;x++)for(let y=0;y<size;y++){
      const i=x*size+y;
      if(cell(x,y)===S.Water)unseen.add(i);
      if(y>0&&y<size-1&&cell(x,y)===S.Seed&&cell(x,y-1)===S.Empty&&
         cell(x,y+1)===S.Soil&&cell(x,y+1,1)>0&&cell(x,y+1,2)>0&&map.heat[i+1]>0)sites.push(i);
    }
    let waterBodies=0,largestWaterBody=0,total=0;
    while(unseen.size){
      const start=unseen.values().next().value;
      const component=[start];unseen.delete(start);waterBodies++;
      let count=0;
      while(component.length){
        const i=component.pop(),x=Math.floor(i/size),y=i%size;
        count++;
        for(const [a,b] of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]]){
          const j=a*size+b;
          if(a>=0&&a<size&&b>=0&&b<size&&unseen.delete(j))component.push(j);
        }
      }
      total+=count;largestWaterBody=Math.max(largestWaterBody,count);
    }
    assert.equal(total,map.ledger.liquid);
    return {waterBodies,largestWaterBody,sites};
  }
  for (const [size,language,width,height,env] of [
    [450,"en",1280,800,"wetland"], [300,"zh",320,568,"grassland"], [450,"zh",667,375,"mountain"],
  ]) {
    const origin = new URL(url).origin;
    const c = await browser.newContext({viewport:{width,height}, locale:language,
      hasTouch:width<1000, serviceWorkers:"block", permissions:["clipboard-read","clipboard-write"]});
    try {
      await c.route("**/*",r=>new URL(r.request().url()).origin===origin ? r.continue() : r.abort());
      await c.addInitScript(()=>{window.stopboot=true;});
      const page = await c.newPage();
      const errors = [];
      page.on("pageerror",e=>errors.push(e.message));
      const entry = new URL(url);
      entry.searchParams.set("lang",language);entry.searchParams.set("size",size);
      const nSize = () => size;
      const ready = () => page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u?.width()===n,nSize());
      const open = () => page.locator(".world-manager-button").click();
      const id = () => new URL(page.url()).searchParams.get("world");
      const marker = () => page.evaluate(()=>[u.species_at(19,16),u.simulation_ticks()]);
      const save = async () => {
        await page.locator(".world-save").click();
        await page.waitForFunction(()=>window.UI.state.worldStorage.status==="saved" &&
          !document.querySelector(".world-save")?.disabled);
      };
      const exportBackup = async () => {
        const d=page.waitForEvent("download");
        await page.locator(".world-backup-export").click();
        const data=JSON.parse(await fs.readFile(await (await d).path(),"utf8"));
        await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
        return data;
      };
      const index = () => page.evaluate(async () => {
        const d=await new Promise((resolve,reject)=>{
          const req=indexedDB.open("sandspiel-worlds");
          req.onsuccess=()=>resolve(req.result);req.onerror=()=>reject(req.error);
        });
        try{
          const all=await new Promise((resolve,reject)=>{
            const t=d.transaction("worlds","readonly"), req=t.objectStore("worlds").getAll();
            t.oncomplete=()=>resolve(req.result);t.onabort=()=>reject(t.error);
          });
          return all.map(({id,revision,format})=>({id,revision,format}));
        }finally{d.close();}
      });
      const hasChange = old => page.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==old);
      await page.goto(entry.href);await ready();await open();
      assert.equal(await page.locator(".world-recipe-copy").count(),0,"blank has no original recipe");
      const blank=id(), seed="复现 A \\ 🌱 "+size+" "+env;
      await page.locator(".world-name").fill("Source "+size);
      await page.locator(".world-new-size").selectOption(String(size));
      await page.locator(".world-terrain-options summary").click();
      await page.locator(".world-environment").selectOption(env);
      await page.locator(".world-terrain-seed").fill(seed);
      await page.evaluate(()=>{if(!UI.state.paused)UI.pause();});
      const beforePreview=await index(),beforeMarker=await marker();
      // Reject every IndexedDB write while trying the actual preview. The
      // renderer may decode PNGs normally but opening an IDB write is a bug.
      await page.evaluate(()=>{
        const original=IDBDatabase.prototype.transaction;
        let attempts=0;
        IDBDatabase.prototype.transaction=function(stores,mode,...args){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){
            attempts++;
            throw new DOMException("Preview cannot write worlds","QuotaExceededError");
          }
          return original.call(this,stores,mode,...args);
        };
        window.finishOpeningPreviewGuard=()=>{
          IDBDatabase.prototype.transaction=original;
          return attempts;
        };
      });
      let attempts, expected, openingPng, alternateSeed, alternateCellsSHA;
      const preview=page.locator("[data-opening-preview]");
      const buttonPreview=page.locator("[data-preview-opening]");
      const seedEntry=page.locator(".world-terrain-seed");
      const image=page.locator("[data-opening-image]");
      const highlight=page.locator("[data-highlight-opening-seed-beds]");
      const marks=preview.locator("[data-opening-seed-cell]");
      const bareEntry=page.locator("[data-no-starting-seeds]");
      async function measure(actualSeed,noSeeds=false) {
        await preview.waitFor({state:"visible"});
        const map=generateWorld(size,actualSeed,env,S);
        if(noSeeds){
          for(let k=0;k<map.cells.length;k+=4)if(map.cells[k]===S.Seed)map.cells.fill(0,k,k+4);
          map.ledger.seeds=0;
        }
        const {waterBodies,largestWaterBody,sites}=oracle(map,size);
        for (const [k,v] of Object.entries({...map.ledger,waterBodies,largestWaterBody,seedBeds:sites.length})) {
          assert.equal(await preview.locator(`[data-opening-resource="${k}"]`).textContent(),String(v),k);
        }
        await image.evaluate(img=>img.decode());
        const isMarked=await highlight.isChecked();
        const actualMarkers=await marks.evaluateAll(items=>items.map(v=>[
          Number(v.getAttribute("data-opening-seed-cell")),Number(v.getAttribute("cx")),Number(v.getAttribute("cy"))]));
        assert.deepEqual(actualMarkers,isMarked?sites.map(i=>[i,Math.floor(i/size)+.5,i%size+.5]):[]);
        if(isMarked){
          const report=await preview.locator("[data-opening-seed-sites]").evaluate(v=>{
            const mesh=v.getBoundingClientRect();
            const img=v.parentElement.querySelector("[data-opening-image]").getBoundingClientRect();
            return [v.getAttribute("viewBox"),mesh.x===img.x&&mesh.y===img.y&&
              Math.abs(mesh.width-img.width)<.1&&Math.abs(mesh.height-img.height)<.1];
          });
          assert.deepEqual(report,[`0 0 ${size} ${size}`,true]);
        }
        // Match real opening pixels of each material and soil moisture
        // from the generator; the raster must not show Stone as liquid.
        const examples=new Map();
        for(let i=0;i<map.cells.length;i+=4){
          const k=map.cells[i], wet=k===S.Soil?map.cells[i+2]:0;
          if(!examples.has(k+":"+wet)){
            const q=i/4,c=palette.get(k);
            examples.set(k+":"+wet,{x:Math.floor(q/size),y:q%size,expected:[c[0]-9*wet,c[1]-6*wet,c[2]-4*wet,255]});
          }
        }
        const pix=Array.from(examples.values());
        const crop=await image.evaluate(async(img,positions)=>{
          await img.decode();
          const out=document.createElement("canvas");
          out.width=img.naturalWidth;out.height=img.naturalHeight;
          const ctx=out.getContext("2d");ctx.drawImage(img,0,0);
          return [out.width,out.height, ...positions.map(({x,y})=>Array.from(ctx.getImageData(x,y,1,1).data))];
        },pix);
        assert.deepEqual(crop,[size,size,...pix.map(x=>x.expected)]);
        assert.ok(await page.locator(".world-menu").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
        return [map,await image.getAttribute("src"),{waterBodies,largestWaterBody,sites}];
      }
      try{
        await seedEntry.fill("");
        await buttonPreview.press("Enter");
        await preview.waitFor();
        const randomSeed=await seedEntry.inputValue();
        assert.ok(randomSeed.length>0&&randomSeed.length<=80);
        await measure(randomSeed);
        assert.equal(id(),blank);assert.deepEqual(await marker(),beforeMarker);assert.deepEqual(await index(),beforePreview);
        await page.keyboard.press("Escape");await page.locator(".world-menu").waitFor({state:"detached"});
        assert.equal(id(),blank);assert.deepEqual(await index(),beforePreview);
        await open();
        await page.locator(".world-name").fill("Source "+size);
        await page.locator(".world-new-size").selectOption(String(size));
        await page.locator(".world-terrain-options summary").click();
        await page.locator(".world-environment").selectOption(env);
        await seedEntry.fill(seed);
        await buttonPreview.press("Enter");
        [expected,openingPng]=await measure(seed);
        assert.equal(await highlight.isChecked(),false);
        await highlight.check();
        const [_,painted,primary]=await measure(seed);
        assert.equal(painted,openingPng,"optional marker does not change the original raster");
        assert(primary.sites.length>0&&primary.waterBodies>=0&&primary.largestWaterBody>=0);
        await bareEntry.check();await preview.waitFor({state:"detached"});
        await buttonPreview.press("Enter");
        const [,,bare]=await measure(seed,true);
        assert.equal(bare.sites.length,0);
        assert.equal(bare.largestWaterBody,primary.largestWaterBody);
        await bareEntry.uncheck();await preview.waitFor({state:"detached"});
        await buttonPreview.press("Enter");
        await measure(seed);
        await seedEntry.fill(seed+" different");
        await preview.waitFor({state:"detached"});
        await seedEntry.fill(seed);
        await buttonPreview.press("Enter");
        await preview.waitFor();
        assert.equal(await image.getAttribute("src"),openingPng);
        await page.locator(".world-new-size").selectOption(size===300?"450":"300");
        await preview.waitFor({state:"detached"});
        await page.locator(".world-new-size").selectOption(String(size));
        await buttonPreview.press("Enter");
        await preview.waitFor();
        assert.equal(await image.getAttribute("src"),openingPng);
        assert.equal(await preview.locator("[data-preview-other-opening]").count(),0);
        const another=preview.locator("[data-preview-another-opening]");
        const other=preview.locator("[data-preview-other-opening]");
        await another.press("Enter");await other.waitFor();
        alternateSeed=await seedEntry.inputValue();
        assert.ok(alternateSeed&&alternateSeed!==seed);
        const [alternateMap,alternatePng,alternateSites]=await measure(alternateSeed);
        alternateCellsSHA=hash(b64(alternateMap.cells));
        assert.notEqual(alternateCellsSHA,hash(b64(expected.cells)));
        assert.notEqual(alternatePng,openingPng);
        assert.equal(await preview.locator("[data-preview-other-seed]").textContent(),seed);
        for(const [selected,compared,png,otherSites] of [
          [seed,alternateSeed,openingPng,alternateSites],
          [alternateSeed,seed,alternatePng,primary],
          [seed,alternateSeed,openingPng,alternateSites]
        ]){
          await other.press("Enter");
          assert.equal(await seedEntry.inputValue(),selected);
          assert.equal(await image.getAttribute("src"),png);
          assert.equal(await preview.locator("[data-preview-other-seed]").textContent(),compared);
          assert.equal(await preview.locator("[data-preview-other-largest-water]").textContent(),String(otherSites.largestWaterBody));
          assert.equal(await preview.locator("[data-preview-other-seed-beds]").textContent(),String(otherSites.sites.length));
          await measure(selected);
        }
        await highlight.uncheck();
        assert.equal(await preview.locator("[data-opening-seed-sites]").count(),0);
        assert.equal(await image.getAttribute("src"),openingPng);
        console.log("WORLD_OPENING_SITES_BROWSER",JSON.stringify({size,language,environment:env,
          waterBodies:primary.waterBodies,largestWaterBody:primary.largestWaterBody,seedBeds:primary.sites.length,
          countedRealLiquidAndSites:true,preciseReadOnlyMarks:true,markerToggleKeptRaster:true,
          twoRealPreviewsReversible:true,noStartingSeedsMeansZero:true}));
        assert.equal(id(),blank);
        assert.deepEqual(await marker(),beforeMarker);
        assert.deepEqual(await index(),beforePreview);
      }finally{attempts=await page.evaluate(()=>window.finishOpeningPreviewGuard());}
      assert.equal(attempts,0);
      await page.locator(".world-create-button").click();
      await hasChange(blank);await ready();await open();
      const source=id(), pristine=await exportBackup(), initialMark=await marker();
      assert.equal(initialMark[0],0);
      assert.equal(pristine.snapshot.ticks,0);
      assert.ok(pristine.snapshot.random,"real WASM initialized RNG captured");
      assert.deepEqual(pristine.terrain,expected.terrain);
      assert.equal(pristine.snapshot.cells,b64(expected.cells));
      const exactHeat=Buffer.alloc(2*expected.heat.length);
      for(let i=0;i<expected.heat.length;i++)exactHeat.writeInt16LE(expected.heat[i],i*2);
      assert.equal(pristine.snapshot.heat,b64(exactHeat));
      console.log("WORLD_OPENING_PREVIEW_BROWSER",JSON.stringify({language,size,width,height,environment:env,
        variantSeedLocked:true,realOpeningRaster:true,fullCreatedBytesEqual:true,cancelUnchanged:true,
        stalePreviewCleared:true,noWrites:attempts===0,ledger:expected.ledger,openingGrid:hash(pristine.snapshot.cells)}));
      console.log("WORLD_PREVIEW_CHOICE_BROWSER",JSON.stringify({language,size,width,height,environment:env,activeSeed:seed,alternateSeed,
        distinctOpening:true,reversibleSelection:true,originalWorldUnchanged:true,noWrites:attempts===0,selectedCreatedBytes:true,
        activeGrid:hash(pristine.snapshot.cells),alternateGrid:alternateCellsSHA}));
      await page.locator(".world-recipe-copy").press("Enter");
      const status = page.locator(".world-recipe-status");
      await page.waitForFunction(t=>document.querySelector(".world-recipe-status")?.textContent===t,
        language==="zh"?"已复制开局地图配方。":"Opening map recipe copied.");
      const text=await page.evaluate(()=>navigator.clipboard.readText());
      const recipe=JSON.parse(text);
      assert.deepEqual(recipe,{kind:"sandspiel-map-recipe",size,...pristine.terrain});
      assert.equal(recipe.seed,seed);
      await page.locator(".world-seed-copy").click();
      await page.waitForFunction(t=>document.querySelector(".world-seed-status")?.textContent===t,
        language==="zh"?"已复制地图种子。":"Seed copied.");
      assert.equal(await page.evaluate(()=>navigator.clipboard.readText()),seed);
      // Change the living source before recreating it. Copy still exports only metadata.
      await page.locator(".world-menu-heading button").click();
      await page.evaluate(()=>{UI.pause();u.paint(19,16,1,species.Stone);u.restore_simulation_ticks(9605);});
      assert.deepEqual(await marker(),[13,9605]);await open();await save();
      await page.evaluate(()=>Object.defineProperty(navigator.clipboard,"writeText",{configurable:true,
        value:()=>Promise.reject(Error("clipboard denied in fixture"))}));
      await page.locator(".world-recipe-copy").click();
      await status.filter({hasText:language==="zh"?"请手动复制已选中的配方。":"Copy the selected recipe manually."}).waitFor();
      assert.equal(await page.locator(".world-recipe-manual").inputValue(),text);
      assert.ok(await page.locator(".world-recipe-manual").evaluate(el=>el===document.activeElement &&
        el.selectionStart===0 && el.selectionEnd===el.value.length));
      // Keep the UI creation controls separate. The recipe must pick the size.
      await page.locator(".world-new-size").selectOption(size===300?"450":"300");
      await page.locator(".world-recipe-options summary").click();
      const input=page.locator(".world-recipe-input"), name=page.locator(".world-recipe-name"), button=page.locator(".world-recipe-create");
      await name.fill("Rebuilt "+size);
      await input.fill(JSON.stringify({...recipe,version:91}));
      const before=await index();
      await button.click();
      await page.locator(".world-error").filter({hasText:language==="zh"?"版本不受支持":"unsupported map recipe"}).waitFor();
      assert.equal(id(),source);assert.deepEqual(await marker(),[13,9605]);assert.deepEqual(await index(),before);
      // Cancel during entry without relying on persistence to undo a write.
      await page.keyboard.press("Escape");await page.locator(".world-menu").waitFor({state:"detached"});
      assert.deepEqual(await index(),before);await open();await page.locator(".world-recipe-options summary").click();
      await name.fill("Rebuilt "+size);await input.fill(text);
      assert.ok(await page.locator(".world-menu").evaluate(el=>el.scrollWidth<=el.clientWidth+1));
      assert.ok(await button.evaluate(el=>el.getBoundingClientRect().width>0));
      // An actual IndexedDB transaction must abort if the second add throws; no partial world.
      await page.evaluate(()=>{
        const raw=IDBObjectStore.prototype.add;
        IDBObjectStore.prototype.add=function(...args){
          if(this.name==="snapshots")throw new DOMException("Injected snapshot write failure","QuotaExceededError");
          return raw.apply(this,args);
        };
        window.releaseRecipeFault=()=>{IDBObjectStore.prototype.add=raw;};
      });
      await button.click();
      await page.locator(".world-error").filter({hasText:"Injected snapshot write failure"}).waitFor();
      assert.equal(id(),source);assert.deepEqual(await index(),before);assert.deepEqual(await marker(),[13,9605]);
      await page.evaluate(()=>window.releaseRecipeFault());
      await button.click();await hasChange(source);await ready();await open();
      const newId=id(), rebuilt=await exportBackup();
      assert.notEqual(newId,source);assert.equal(rebuilt.name,"Rebuilt "+size);assert.equal((await index()).length,before.length+1);
      assert.deepEqual(rebuilt.terrain,pristine.terrain);
      for(const key of ["format","size","cells","heat","ticks","random","birth","weather","sharedBed"])
        assert.deepEqual(rebuilt.snapshot[key],pristine.snapshot[key],`new tick-zero ${key}`);
      assert.deepEqual(await marker(),initialMark);
      await page.locator(`.world-open[data-world-id="${source}"]`).click();await hasChange(newId);await ready();
      assert.equal(id(),source);assert.deepEqual(await marker(),[13,9605]);
      assert.deepEqual(errors,[],"browser errors");
      console.log("WORLD_RECIPE_BROWSER",JSON.stringify({language,size,width,height,environment:env,
        sameOpening:true,originalRetained:true,failureAtomic:true,manualCopy:true,
        gridSha256:hash(rebuilt.snapshot.cells),heatSha256:hash(rebuilt.snapshot.heat)}));
    } finally { await c.close(); }
  }
};
