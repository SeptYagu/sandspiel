"use strict";
const assert = require("node:assert/strict");
const fs = require("node:fs/promises");
const crypto = require("node:crypto");
const hash = text => crypto.createHash("sha256").update(text).digest("hex");
module.exports = async function(browser,url) {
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
      await page.locator(".world-create-button").click();
      await hasChange(blank);await ready();await open();
      const source=id(), pristine=await exportBackup(), initialMark=await marker();
      assert.equal(initialMark[0],0);
      assert.equal(pristine.snapshot.ticks,0);
      assert.ok(pristine.snapshot.random,"real WASM initialized RNG captured");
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
