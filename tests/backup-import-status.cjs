"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs/promises");
const {chromium}=require("playwright");
(async()=>{
 const browser=await chromium.launch({args:["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
 try{
 for(const [mode,port] of [["v264",8130],["candidate",8131]])for(const [lang,size,width,height,touch] of [["en",300,1280,800,false],["zh",450,390,844,true],["en",300,844,390,true]]){
  const c=await browser.newContext({viewport:{width,height},locale:lang==="zh"?"zh-CN":"en-US",hasTouch:touch,isMobile:touch,serviceWorkers:"block"});
  try{
   const origin="http://127.0.0.1:"+port;
   await c.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
   await c.addInitScript(()=>{window.stopboot=true});
   const p=await c.newPage();
   const ready=()=>p.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u);
   const menu=()=>p.locator(".world-manager-button").click();
   const save=async()=>{const n=await p.evaluate(()=>UI.state.worldStorage.current.revision);await p.locator(".world-save").click();await p.waitForFunction(n=>UI.state.worldStorage.current.revision>n,n)};
   const file=p.locator(".world-backup-file"),error=p.locator(".world-error"),close=p.locator(".world-menu-heading button");
   const snapshot=()=>p.evaluate(async()=>{
    const s=UI.state.worldStorage, req=indexedDB.open("sandspiel-worlds");
    const db=await new Promise((ok,fail)=>{req.onsuccess=()=>ok(req.result);req.onerror=()=>fail(req.error)});
    try{
     const tx=db.transaction(["worlds","snapshots"]),a=tx.objectStore("snapshots").get(s.current.id),b=tx.objectStore("worlds").getAllKeys();
     const read=r=>new Promise((ok,no)=>{r.onsuccess=()=>ok(r.result);r.onerror=()=>no(r.error)});
     const [snap,keys]=await Promise.all([read(a),read(b)]);
     const digest=async bytes=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes))).join(".");
     return {id:s.current.id,keys,revision:s.current.revision,tick:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),marker:u.species_at(120,80),cells:await digest(snap.bytes),heat:await digest(snap.heat)};
    }finally{db.close()}
   });
   await p.goto(origin+"/?size="+size+"&lang="+lang);await ready();
   await p.locator('[data-species="Wall"]').click();const box=await p.locator("#sand-canvas").boundingBox();
   await p.mouse.click(box.x+120.5*box.width/size,box.y+80.5*box.height/size);await menu();await save();
   const download=p.waitForEvent("download");await p.locator(".world-backup-export").click();
   const data=await fs.readFile(await (await download).path());
   await p.waitForFunction(()=>!document.querySelector(".world-save").disabled);
   const before=await snapshot();assert.ok(before.marker);
   for(const [name,buffer,pattern] of [["empty",Buffer.alloc(0),/3 MiB/],["json",Buffer.from("not a backup"),lang==="zh"?/当前世界没有被替换/:/current world was not replaced/],["oversize",Buffer.alloc(3*1024*1024+1),/3 MiB/]]){
    await file.setInputFiles({name:name+".json",mimeType:"application/json",buffer});
    await p.waitForFunction(()=>document.querySelector(".world-error")&&!document.querySelector(".world-save").disabled);
    assert.match(await error.textContent(),pattern);
    assert.deepEqual(await snapshot(),before);
    const status=await p.evaluate(()=>UI.state.worldStorage.status);
    assert.equal(status,mode==="v264"?"error":"saved");
    await close.click();assert.equal((await p.locator(".world-manager-button").textContent()).includes("!"),mode==="v264");
    await menu();
    if(mode==="candidate")assert.equal(await error.count(),0);
   }
   if(mode==="candidate"){
    // A real IndexedDB transaction abort is a persistence failure, not an input warning.
    await p.evaluate(()=>{const transaction=IDBDatabase.prototype.transaction;IDBDatabase.prototype.transaction=function(names,mode,...args){
      const tx=transaction.call(this,names,mode,...args);
      if(mode==="readwrite"&&Array.from(names).includes("snapshots")){IDBDatabase.prototype.transaction=transaction;queueMicrotask(()=>tx.abort())}return tx;};});
    await p.locator(".world-save").click();await p.waitForFunction(()=>UI.state.worldStorage.status==="error");
    const oldErr=await p.evaluate(()=>UI.state.worldStorage.error);assert.ok(oldErr);
    await file.setInputFiles({name:"invalid.json",mimeType:"application/json",buffer:Buffer.from("?")});
    await p.waitForFunction(()=>document.querySelector(".world-error")&&!document.querySelector(".world-save").disabled);
    assert.deepEqual(await p.evaluate(()=>[UI.state.worldStorage.status,UI.state.worldStorage.error]),["error",oldErr]);
    await save();
    await file.setInputFiles({name:"valid.json",mimeType:"application/json",buffer:data});
    await p.waitForURL(url=>url.searchParams.get("world")!==before.id);await ready();
    const after=await snapshot();assert.equal(after.marker,before.marker);assert.equal(after.cells,before.cells);assert.equal(after.heat,before.heat);
    assert.equal(after.keys.length,before.keys.length+1);assert.equal(after.tick,before.tick);
   }
   console.log(JSON.stringify({mode,lang,size,width,height,touch,checks:"empty/malformed/oversize, status, marker, undo/redo, revision, IndexedDB and navigation"+(mode==="candidate"?", real transaction abort and valid backup recovery":"")}));
  }finally{await c.close()}
 }
 }finally{await browser.close()}
})().catch(e=>{console.error(e);process.exitCode=1;});
