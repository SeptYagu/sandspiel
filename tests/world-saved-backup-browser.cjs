"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const {createHash}=require("node:crypto");
const sha=b=>createHash("sha256").update(b).digest("hex");
const marker=[39,45], sourceTick=14500, bankHost=[22,44];
function fixture(n,bank){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  const index=(x,y)=>x*n+y;
  function put(x,y,s,a,b,stamp=0){
    const i=index(x,y);cells.set([s,a,b,0],i*4);birth.writeUInt16LE(stamp,i*2);
  }
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,i*2);
  put(22,43,1,0,0);put(22,44,11,55,0x21,9);put(22,45,22,4,3);put(22,46,1,0,0);
  put(...marker,13,0,0);
  const snapshot={format:bank?6:5,size:n,ticks:sourceTick,cells:cells.toString("base64"),heat:heat.toString("base64"),
    birth:birth.toString("base64"),history:[[4800,1,0,0,0,1,9,6]],random:[13,37,42],grassSeedBirths:[4800,1,3,2,2,4,1],
    grassGerminations:[4800,1,1,1,2,2,0],animalBirths:[4800,1,0,0,2,1,0],animalDeaths:[sourceTick,2,...Array(10).fill(0)]};
  if(bank)snapshot.sharedBed=[index(...bankHost),19+(30<<8)+(0x11<<16),8*65536+20];
  return {kind:"sandspiel-world-backup",version:1,name:"Committed archive",snapshot,terrain:{
    version:1,environment:"wetland",seed:"Independent committed archive",simulationSeed:74
  }};
}
const files=(p)=>p.locator(".world-backup-file");
const open=p=>p.locator(".world-manager-button").click();
const close=p=>p.keyboard.press("Escape");
const changed=(p,old)=>p.waitForURL(u=>!!u.searchParams.get("world")&&u.searchParams.get("world")!==old);
const current=p=>p.evaluate(()=>UI.state.worldStorage.current.id);
const pointState=p=>p.evaluate(([x,y])=>({
  id:UI.state.worldStorage.current.id,tick:u.simulation_ticks(),s:u.species_at(x,y),heat:u.temperature_at(x,y),
  undo:u.undo_depth(),redo:u.redo_depth(),paused:UI.state.paused,rng:Array.from(u.simulation_random_state()),
  climate:Array.from(u.weather_checkpoint())
}),marker);
const ready=(p,id=null)=>p.waitForFunction(id=>window.UI?.state.worldStorage.ready&&window.u&&
  (!id||UI.state.worldStorage.current.id===id),id);
async function records(p,ids){
  return p.evaluate(async ids=>{
    const db=await new Promise((resolve,reject)=>{
      const op=indexedDB.open("sandspiel-worlds");op.onsuccess=()=>resolve(op.result);op.onerror=()=>reject(op.error);
    });
    try{
      const vs=await new Promise((resolve,reject)=>{
        const tx=db.transaction(["worlds","snapshots"],"readonly");
        const pairs=ids.map(id=>{
          const m=tx.objectStore("worlds").get(id);const v=tx.objectStore("snapshots").get(id);return [m,v];
        });
        tx.oncomplete=()=>resolve(pairs.map(([m,v])=>[m.result,v.result]));
        tx.onerror=tx.onabort=()=>reject(tx.error);
      });
      const digest=async buf=>buf===undefined?null:Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",buf)),i=>i.toString(16).padStart(2,"0")).join("");
      const contents=[];
      for(const [meta,x] of vs){
        assertPair(meta,x);
        const {bytes,heat,birth,...rest}=x;let normalizedLegacy=null;
        if(meta.format===4){
          const plain=bytes.slice();for(let i=3;i<plain.length;i+=4)plain[i]=0;
          normalizedLegacy=await digest(plain);
        }
        contents.push({meta,rest,bytes:await digest(bytes),heat:await digest(heat),birth:await digest(birth),normalizedLegacy});
      }
      function assertPair(a,b){if(!a||!b)throw Error("test archive pair missing");}
      return contents;
    }finally{db.close();}
  },ids);
}
async function prepareCompatibility(p,id,legacy){
  return p.evaluate(async ({id,legacy})=>{
    const db=await new Promise((resolve,reject)=>{
      const op=indexedDB.open("sandspiel-worlds");op.onsuccess=()=>resolve(op.result);op.onerror=()=>reject(op.error);
    });
    const bad="bad-committed-world";
    try{
      await new Promise((resolve,reject)=>{
        const tx=db.transaction(["worlds","snapshots"],"readwrite");
        const worlds=tx.objectStore("worlds"), snaps=tx.objectStore("snapshots");
        const m=worlds.get(id),s=snaps.get(id);
        s.onsuccess=()=>{
          const selected=m.result,selectedSnap=s.result;
          if(legacy){
            // Known format-4 fixture seeded from a valid actual committed
            // save. No runtime migration/rewrite may touch this record.
            const {random,birth,weather,sharedBed,grassSeedBirths,grassGerminations,animalBirths,animalDeaths,...legacySnap}=selectedSnap;
            worlds.put({...selected,format:4});
            const rawClock=legacySnap.bytes.slice();rawClock[3]=177;
            snaps.put({...legacySnap,bytes:rawClock,format:4});
          }
          worlds.add({...selected,id:bad,name:"Unreadable stored world"});
          snaps.add({...selectedSnap,id:bad,bytes:new Uint8Array(2)});
        };
        tx.oncomplete=resolve;
        tx.onerror=tx.onabort=()=>reject(tx.error);
      });
    }finally{db.close();}
    localStorage.setItem("sandspiel-cloud-link:"+id,JSON.stringify({cloudRevision:7,localRevision:4}));
    localStorage.setItem("sandspiel-recovery:"+id,JSON.stringify({test:"retain inactive recovery bytes"}));
    return bad;
  },{id,legacy});
}
module.exports=async function(browser,base){
  for(const p of [
    {label:"desktop",lang:"en",n:300,width:1280,height:800,bank:true,legacy:false},
    {label:"portrait",lang:"zh",n:450,width:320,height:568,bank:false,legacy:false},
    {label:"landscape",lang:"zh",n:300,width:667,height:375,bank:false,legacy:true},
  ]){
    const c=await browser.newContext({viewport:{width:p.width,height:p.height},locale:p.lang,
      hasTouch:p.label!=="desktop",serviceWorkers:"block"});
    const origin=new URL(base).origin;
    try{
      await c.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await c.addInitScript(()=>{window.stopboot=true;});
      const pg=await c.newPage(), errors=[];
      let cloudWrites=0,cloudCalls=0;
      await pg.route("**/save-api/**",route=>{
        const req=route.request();
        if(new URL(req.url()).origin!==origin)return route.abort();
        cloudCalls++;
        if(!["GET","HEAD"].includes(req.method()))cloudWrites++;
        return route.fulfill({status:403,json:{error:"fixture never touches real cloud"}});
      });
      pg.on("pageerror",e=>errors.push(e.message));
      const url=new URL(base);url.searchParams.set("size",p.n);url.searchParams.set("lang",p.lang);
      await pg.goto(url.href);await ready(pg);
      const initial=await current(pg);
      await open(pg);
      const box=pg.locator(".world-menu");
      assert.equal(await pg.locator(".world-other-backup").count(),0,"no inactive target at start");
      const imported=fixture(p.n,p.bank);
      await files(pg).setInputFiles({name:"valid-committed-archive.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(imported))});
      await changed(pg,initial);await ready(pg);
      const target=await current(pg);
      await open(pg);
      await pg.locator(`.world-open[data-world-id="${initial}"]`).click();
      await changed(pg,target);await ready(pg,initial);
      const bad=await prepareCompatibility(pg,target,p.legacy);
      await pg.reload();await ready(pg,initial);
      await pg.evaluate(([x,y])=>{
        if(!UI.state.paused)UI.pause();
        u.push_undo();u.paint(x,y,1,1);u.heat_brush(x,y,1,27);
        for(let step=0;step<9;step++)u.tick();
      },marker);
      const activeState=await pointState(pg);
      assert.equal(activeState.s,1);assert.ok(activeState.undo>0);
      const original=await records(pg,[initial,target,bad]);
      assert.notEqual(activeState.tick,original[0].rest.ticks);
      assert.equal(original[1].meta.format,p.legacy?4:p.bank?6:5);
      assert.equal(original[1].rest.ticks,sourceTick);
      const browserStorage=()=>pg.evaluate(ids=>ids.map(id=>[
        localStorage.getItem("sandspiel-cloud-link:"+id),localStorage.getItem("sandspiel-recovery:"+id)
      ]),[initial,target,bad]);
      const localBefore=await browserStorage();
      await open(pg);
      await pg.locator(".world-other-backup summary").click();
      const select=pg.locator("[data-other-saved-world]"), btn=pg.locator("[data-download-other-saved]");
      await select.waitFor();assert.equal(await select.locator("option").count(),3);
      assert.equal(await select.locator(`option[value="${initial}"]`).count(),0);
      assert.ok(await btn.isDisabled());
      await pg.evaluate(()=>{
        const t=IDBDatabase.prototype.transaction;
        let n=0;
        IDBDatabase.prototype.transaction=function(stores,mode,...args){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){n++;throw new DOMException("Commit forbidden during inactive backup","QuotaExceededError");}
          return t.call(this,stores,mode,...args);
        };
        window.restoreOtherBackupProof=()=>{IDBDatabase.prototype.transaction=t;return n;};
      });
      let file,buf,attempts,downloads=0;
      pg.on("download",()=>downloads++);
      try{
        await select.selectOption(target);
        assert.ok(await box.evaluate(x=>x.scrollWidth<=x.clientWidth+1));
        const pending=pg.waitForEvent("download");
        await btn.press("Enter");
        buf=await fs.readFile(await (await pending).path());file=JSON.parse(buf);
        assert.equal(file.name,imported.name);
        assert.equal(file.snapshot.format,p.bank?6:5);
        assert.equal(file.snapshot.ticks,sourceTick);
        assert.equal(sha(Buffer.from(file.snapshot.cells,"base64")),p.legacy?original[1].normalizedLegacy:original[1].bytes);
        if(p.legacy)assert.notEqual(original[1].normalizedLegacy,original[1].bytes,"legacy fixture exposes real clock migration");
        assert.equal(sha(Buffer.from(file.snapshot.heat,"base64")),original[1].heat);
        if(!p.legacy){
          assert.equal(sha(Buffer.from(file.snapshot.birth,"base64")),original[1].birth);
          for(const n of ["history","random","weather","sharedBed","grassSeedBirths","grassGerminations","animalBirths","animalDeaths"])
            assert.deepEqual(file.snapshot[n],original[1].rest[n],n);
        }else{
          assert.equal(file.snapshot.random,undefined);assert.equal(file.snapshot.grassSeedBirths,undefined);
        }
        assert.deepEqual(file.terrain,imported.terrain);
        assert.deepEqual(await pointState(pg),activeState);
        await select.selectOption(bad);await btn.click();
        const error=pg.locator(".world-error");
        await error.filter({hasText:p.lang==="zh"?"无法读取该世界的已保存备份。当前世界未切换。":
          "The saved backup could not be read. The current world was not switched."}).waitFor();
        assert.equal(downloads,1);assert.deepEqual(await pointState(pg),activeState);
        assert.deepEqual(await records(pg,[initial,target,bad]),original);
        assert.deepEqual(await browserStorage(),localBefore);
      }finally{attempts=await pg.evaluate(()=>window.restoreOtherBackupProof());}
      assert.equal(attempts,0);
      assert.equal(cloudWrites,0);
      // A real import of those exact downloaded bytes creates a different
      // world. It cannot silently adopt the committed source's cloud link.
      await files(pg).setInputFiles({name:"downloaded-committed-archive.json",mimeType:"application/json",buffer:buf});
      await changed(pg,initial);await ready(pg);
      const restored=await current(pg);assert.ok(![target,initial,bad].includes(restored));
      const [targetAfter,restoredRecord,badAfter]=await records(pg,[target,restored,bad]);
      assert.deepEqual(targetAfter,original[1]);assert.deepEqual(badAfter,original[2]);
      for(const k of ["cells","heat","birth"]){
        if(file.snapshot[k])assert.equal(restoredRecord[k==="cells"?"bytes":k],sha(Buffer.from(file.snapshot[k],"base64")));
      }
      assert.equal(restoredRecord.rest.ticks,sourceTick);assert.equal(restoredRecord.meta.format,p.bank?6:5);
      assert.equal(await pg.evaluate(id=>localStorage.getItem("sandspiel-cloud-link:"+id),restored),null);
      assert.deepEqual(errors,[]);
      console.log("OTHER_WORLD_BACKUP_BROWSER "+JSON.stringify({case:p.label,language:p.lang,size:p.n,
        sourceFormat:p.legacy?4:p.bank?6:5,restoredFormat:p.bank?6:5,backupTick:sourceTick,originalsRetained:true,
        activeUnswitched:true,noWrites:attempts===0,actualImported:true,corruptRejected:true,noCloudWrites:cloudWrites===0,
        cloudCalls,bytesSHA:p.legacy?original[1].normalizedLegacy:original[1].bytes}));
    }finally{await c.close();}
  }
};
