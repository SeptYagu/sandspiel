"use strict";
const assert=require("node:assert/strict");
async function exercise(browser,url,{size,damage,expectOld,attach}){
  const context=await browser.newContext({serviceWorkers:"block"});
  try{
    if(attach)await context.route("**/*",attach);
    await context.addInitScript(({size})=>{
      window.stopboot=true;
      const draftKey="yagu-sand-canvas-v1-"+size+"x"+size;
      window.fixtureDraftKey=draftKey;
      window.fixtureDraft=JSON.stringify({format:5,ticks:123,cols:size,rows:size,cells:btoa("\x01"+"\0".repeat(size*size*4-1))});
      if(!sessionStorage.getItem("fixture-seeded")){
        sessionStorage.setItem("fixture-seeded","1");
        sessionStorage.setItem(draftKey,window.fixtureDraft);
      }
    },{size});
    const page=await context.newPage(),target=new URL(url);
    target.searchParams.set("size",size);
    const open=async()=>{
      await page.goto(target.href);
      await page.waitForFunction(()=>window.u&&(window.UI?.state.worldStorage.ready||window.UI?.state.worldStorage.status==="error"));
      await page.evaluate(()=>UI.pause());
    };
    await open();
    const first=await page.evaluate(()=>[u.simulation_ticks(),u.species_at(0,0),sessionStorage.getItem(fixtureDraftKey)]);
    assert.deepEqual(first,[123,1,null]);
    const originalID="legacy-"+size;
    const reopen=(action)=>page.evaluate(async ({originalID,action})=>{
      const db=await new Promise((resolve,reject)=>{
        const r=indexedDB.open("sandspiel-worlds");r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);
      });
      try{
        const tx=db.transaction(["snapshots"],"readwrite"),snapshot=tx.objectStore("snapshots");
        const done=new Promise((resolve,reject)=>{tx.oncomplete=resolve;tx.onabort=()=>reject(tx.error)});
        const old=await new Promise((resolve,reject)=>{const r=snapshot.get(originalID);r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error)});
        if(action==="truncated")snapshot.put({...old,heat:new Int16Array(1)});
        if(action==="changed-valid")snapshot.put({...old,heat:new Int16Array(old.heat.length).fill(1370)});
        await done;
        if(action==="read"){
          const tx=db.transaction(["snapshots"],"readonly");
          const rows=await new Promise((resolve,reject)=>{const r=tx.objectStore("snapshots").getAll();r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error)});
          return {rows:rows.map(s=>({id:s.id,ticks:s.ticks,heatLength:s.heat?.length,heat0:s.heat?.[0],wall:s.bytes?.[0]})),
            remaining:sessionStorage.getItem(fixtureDraftKey),active:window.UI?.state.worldStorage.current?.id};
        }
        sessionStorage.setItem(fixtureDraftKey,fixtureDraft);
      }finally{db.close()}
    },{originalID,action});
    await reopen(damage);
    await open();
    const out=await reopen("read");
    assert.equal(out.remaining,null);
    const base=out.rows.find(r=>r.id===originalID);
    if(damage==="truncated")assert.equal(base.heatLength,1);
    if(damage==="changed-valid")assert.equal(base.heat0,1370);
    const copies=out.rows.filter(r=>r.id.startsWith(originalID+"-"));
    if(damage==="intact"||expectOld)assert.equal(copies.length,0);
    else {
      assert.equal(copies.length,1);
      assert.equal(copies[0].heatLength,size*size);
      assert.equal(copies[0].ticks,123);
      assert.equal(copies[0].wall,1);
      assert.notEqual(copies[0].heat0,1370);
    }
    if(damage!=="intact"&&!expectOld){
      // A second retry must reuse the verified good copy, even when the
      // preceding candidate still contains damaged/altered temperature.
      await reopen("intact");
      await open();
      const retry=await reopen("read");
      assert.equal(retry.remaining,null);
      assert.deepEqual(retry.rows.filter(r=>r.id.startsWith(originalID+"-")),copies);
      const copyUrl=new URL(target);
      copyUrl.searchParams.set("world",copies[0].id);
      await page.goto(copyUrl.href);
      await page.waitForFunction(()=>window.u&&window.UI?.state.worldStorage.ready);
      assert.deepEqual(await page.evaluate(()=>[u.simulation_ticks(),u.species_at(0,0)]),[123,1]);
    }
    console.log(JSON.stringify({size,damage,expectOld,out}));
  }finally{await context.close()}
}
module.exports=async function suite(browser,url,{expectOld=false,attach}={}){
  for(const size of [300,450]) for(const damage of ["intact","truncated","changed-valid"]) {
    await exercise(browser,url,{size,damage,expectOld,attach});
  }
};
