'use strict';
const assert=require('node:assert/strict'),path=require('node:path');
const {chromium}=require('/opt/codex/runtimes/codex-primary-runtime/dependencies/node/node_modules/playwright-core');
const origin='https://sandspiel.yagu1.us.ci/';
const SHA='46af4acbc57b4aa86c6b70a82e15fb527edc22e5';
const artefact=require('../sandspiel-pressure-convergence-1634/artifact.cjs')('../sandspiel-observation-undo-1919/validated-public',SHA);
(async()=>{
 const b=await chromium.launch({executablePath:path.resolve('../round1214-1739/browser/tmp/chromium'),args:['--no-sandbox','--disable-dev-shm-usage','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
 async function one(size){
  const c=await b.newContext({locale:'en-US',viewport:{width:1280,height:800},hasTouch:true,serviceWorkers:'block'});
  try {
   const out=[],errors=[];
   await c.route('**/*',r=>{
     const req=r.request();
     if(req.method()!=='GET')out.push([req.method(),new URL(req.url()).pathname]);
     return artefact.serve(r);
   });
   await c.addInitScript(()=>{localStorage.setItem('sandspiel-language','en');window.stopboot=true;});
   const p=await c.newPage();p.on('pageerror',e=>errors.push(String(e)));
   await p.goto(origin+'?size='+size);
   const ready=()=>p.waitForFunction(n=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===n,size);
   await ready();await p.evaluate(()=>UI.pause());
   const revision=()=>p.evaluate(()=>UI.state.worldStorage.current.revision);
   async function save(){
    await p.locator('.world-manager-button').click();
    const rev=await revision();
    await p.locator('.world-save').click();
    await p.waitForFunction(r=>UI.state.worldStorage.current.revision>r,rev);
    await p.locator('.world-menu-heading button').click();
   }
   await save();
   await p.evaluate(()=>{
    window.ui04Counts={};
    for(const name of ['paint','push_undo','heat_brush']){
     const original=u[name].bind(u);
     window.ui04Counts[name]=0;
     u[name]=(...a)=>{window.ui04Counts[name]++;return original(...a)};
    }
   });
   const measure=()=>p.evaluate(async()=>{
    const meta=UI.state.worldStorage.current;
    async function snap(id){
     return new Promise((resolve,reject)=>{
      const open=indexedDB.open('sandspiel-worlds');
      open.onerror=()=>reject(open.error);
      open.onsuccess=()=>{const db=open.result,tx=db.transaction('snapshots'),req=tx.objectStore('snapshots').get(id);
       req.onsuccess=()=>resolve(req.result);req.onerror=()=>reject(req.error);
       tx.oncomplete=()=>db.close();};
     });
    }
    const s=await snap(meta.id);
    const h=await crypto.subtle.digest('SHA-256',s.bytes);
    const state={ticks:u.simulation_ticks(),savedTicks:s.ticks,revision:meta.revision,counts:window.ui04Counts,
       history:s.history,random:s.random,bytes:[...new Uint8Array(h)],world:meta.id};
    return state;
   });
   const before=await measure();
   await p.locator('.pan-button').click();
   for(let i=0;i<30;i++){
    await p.locator('.home-view').click();
    await p.locator('[aria-label="Zoom in"],[aria-label="放大"]').click();
    const r=await p.locator('#world-view').boundingBox();
    const x=r.x+r.width*.5,y=r.y+r.height*.46;
    await p.mouse.move(x,y);await p.mouse.down();await p.mouse.move(x+r.width*.14,y+r.height*.04,{steps:3});await p.mouse.up();
    if(i%5===0){await p.locator('[data-layer="temperature"]').click();await p.locator('[data-layer=""]').click();}
    if(i%3===0)await p.locator('.language-toggle').click();
   }
   await p.locator('.home-view').click();
   await p.waitForTimeout(10400);
   assert.deepEqual(await measure(),before,'view navigation changed persisted or live game state');
   assert.deepEqual(out,[],'view navigation attempted a write request');
   const saved=await revision();
   await p.locator('#ecology-dock .ecology-step').click();
   await p.waitForFunction(t=>u.simulation_ticks()===t+1,before.ticks);
   await save();assert((await revision())>saved);
   await p.reload();await ready();
   assert.equal(await p.evaluate(()=>u.simulation_ticks()),before.ticks+1);
   assert.deepEqual(errors,[]);
   console.log(JSON.stringify({size,sha:SHA,cycles:30,languages:2,waitMs:10400,paint:before.counts,writeRequests:out.length,
      beforeTicks:before.ticks,reloadTicks:before.ticks+1,viewOnly:'passed'}));
  }finally{await c.close();}
 }
 try {await one(300);await one(450);}finally{await b.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
