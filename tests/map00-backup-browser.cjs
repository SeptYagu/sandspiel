"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs/promises");
module.exports=async function(browser,url){
  for(const [size,lang,width,height,withBank] of [[300,"en",1280,800,false],[450,"zh",390,844,true],[300,"zh",844,390,true]]){
    const c=await browser.newContext({viewport:{width,height},locale:lang,serviceWorkers:"block"});
    try{
      await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(url).origin?r.continue():r.abort());
      await c.addInitScript(()=>{window.stopboot=true;});
      const page=await c.newPage(),entry=new URL(url);
      entry.searchParams.set("lang",lang);entry.searchParams.set("size",size);
      const ready=()=>page.waitForFunction(size=>window.UI?.state.worldStorage.ready&&window.u?.width()===size,size);
      const open=()=>page.locator(".world-manager-button").click();
      const id=()=>new URL(page.url()).searchParams.get("world");
      const exp=async()=>{
        const download=page.waitForEvent("download");await page.locator(".world-backup-export").click();
        return JSON.parse(await fs.readFile(await (await download).path(),"utf8"));
      };
      const upload=obj=>page.locator(".world-backup-file").setInputFiles({name:"map00.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(obj))});
      const load=async(item)=>{const old=id();await upload(item);await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==old);await ready();};
      await page.goto(entry.href);await ready();await open();
      const blank=await exp();assert.equal(blank.terrain,undefined);assert.equal(blank.snapshot.format,5);
      const initial=id(),seed="旧地图 MAP00-"+size;
      await page.locator(".world-name").fill("MAP-00 replay");
      await page.locator(".world-new-size").selectOption(String(size));
      await page.locator(".world-terrain-options summary").click();
      await page.locator(".world-environment").selectOption("grassland");
      await page.locator(".world-terrain-seed").fill(seed);
      await page.locator(".world-create-button").click();await page.waitForURL(u=>u.searchParams.get("world")!==initial);await ready();
      const bank=withBank?[22*size+44,19+(87<<8)+(0xa3<<16),65536+200]:[];
      const mark=await page.evaluate(words=>{
        UI.pause();u.paint(19,16,1,species.Stone);u.restore_simulation_ticks(9605);
        if(!u.restore_shared_bed_checkpoint(Uint32Array.from(words)))throw Error("bad fixture bank");
        return u.species_at(19,16);
      },bank);assert.equal(mark,13);
      await open();const item=await exp();
      assert.equal(item.terrain.seed,seed);assert.equal(item.terrain.version,1);assert.equal(item.snapshot.ticks,9605);
      assert.equal(item.snapshot.format,withBank?6:5);assert.deepEqual(item.snapshot.sharedBed,withBank?bank:undefined);
      const earlier=[120,7,2,1,3,6,100,101];
      item.snapshot.history=[earlier,...item.snapshot.history.filter(r=>r[0]>=240)];
      await load(item);
      assert.deepEqual(await page.evaluate(()=>[u.species_at(19,16),u.simulation_ticks(),Array.from(u.shared_bed_checkpoint())]),[13,9605,bank]);
      await open();const again=await exp();
      for(const name of ["format","size","cells","heat","ticks","sharedBed"])assert.deepEqual(again.snapshot[name],item.snapshot[name],name);
      assert.deepEqual(again.terrain,item.terrain);assert.ok(again.snapshot.history.some(row=>row.every((v,i)=>v===earlier[i])));
      // Current transitional behavior: read the valid snapshot, do NOT
      // reinterpret an unknown generator or invent terrain for legacy worlds.
      await load({...item,terrain:{...item.terrain,version:88}});
      assert.equal(await page.evaluate(()=>u.species_at(19,16)),13);await open();
      assert.equal((await exp()).terrain,undefined);
      const before=id();await upload({...item,snapshot:{...item.snapshot,cells:"broken!"}});
      await page.locator(".world-error").waitFor();assert.equal(id(),before);
      assert.equal(await page.evaluate(()=>u.species_at(19,16)),13);
      await load(blank);assert.equal(await page.evaluate(()=>u.species_at(19,16)),0);
      // A native browser-local record at formats 1–4 is not a portable .json
      // payload. Seed a disposable DB and open it through the real boot path.
      if(lang==="en")for(const format of [1,2,3,4]){
        const key="old-map-"+format;
        await page.evaluate(async({size,key,format})=>{
          const db=await new Promise((resolve,reject)=>{const r=indexedDB.open("sandspiel-worlds");r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);});
          try{
            const tx=db.transaction(["worlds","snapshots"],"readwrite");
            const done=new Promise((resolve,reject)=>{tx.oncomplete=resolve;tx.onabort=()=>reject(tx.error);});
            const bytes=new Uint8Array(size*size*4);bytes[(19*size+16)*4]=13;
            tx.objectStore("worlds").put({id:key,name:key,size,format,revision:1,createdAt:1,updatedAt:1,writer:"fixture"});
            tx.objectStore("snapshots").put({id:key,format,bytes,...(format>=2?{heat:new Int16Array(size*size).fill(20)}:{})});
            await done;
          }finally{db.close();}
        },{size,key,format});
        const dest=new URL(entry);dest.searchParams.set("world",key);await page.goto(dest.href);await ready();
        assert.equal(id(),key);assert.equal(await page.evaluate(()=>u.species_at(19,16)),13);
        await open();const migrated=await exp();assert.equal(migrated.terrain,undefined);assert.equal(migrated.snapshot.format,5);
        assert.equal(Buffer.from(migrated.snapshot.cells,"base64")[(19*size+16)*4],13);
      }
      console.log("MAP00 UI",lang,size,width+"x"+height,"generated/edited/reimported format",item.snapshot.format,"unknown/damaged/metadata-free cases passed");
    }finally{await c.close();}
  }
};
