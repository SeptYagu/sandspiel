const assert=require("node:assert/strict");
module.exports=async(browser,url)=>{
 for(const size of [300,450]){
  const ctx=await browser.newContext({locale:"en-US",viewport:{width:1280,height:800},serviceWorkers:"block"});
  try{
   await ctx.addInitScript(()=>{localStorage.setItem("sandspiel-language","en");window.stopboot=true;});
   const page=await ctx.newPage(),entry=new URL(url);entry.searchParams.set("size",size);
   const ready=p=>p.waitForFunction(n=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===n,size);
   await page.goto(entry.href);await ready(page);await page.evaluate(()=>UI.pause());
   const id=await page.evaluate(async()=>{
    const id=UI.state.worldStorage.current.id;
    await new Promise((resolve,reject)=>{
      const open=indexedDB.open("sandspiel-worlds");
      open.onerror=()=>reject(open.error);
      open.onsuccess=()=>{
       const db=open.result,tx=db.transaction("snapshots","readwrite"),store=tx.objectStore("snapshots"),req=store.get(id);
       req.onsuccess=()=>{
        const snap=req.result;
        snap.ticks=9719;
        snap.history=[0,120,9600].map((t,i)=>[t,i+1,0,0,0,0,0,0]);
        store.put(snap);
       };
       tx.oncomplete=()=>{db.close();resolve()};
       tx.onabort=()=>{db.close();reject(tx.error)};
      };
    });
    return id;
   });
   const child=await ctx.newPage();await child.goto(page.url());await ready(child);
   await child.evaluate(()=>UI.pause());
   const journal=()=>child.evaluate(id=>{
    const key="sandspiel-recovery:"+id,prev=window.paused;window.paused=false;
    try{window.dispatchEvent(new Event("pagehide"));return JSON.parse(localStorage.getItem(key));}
    finally{window.paused=prev;localStorage.removeItem(key);}
   },id);
   assert.equal(await child.evaluate(()=>u.simulation_ticks()),9719);
   const before=await journal();
   assert.deepEqual(before.history.slice(0,3).map(r=>r[0]),[0,120,9719]);
   const box=await child.locator("#sand-canvas").boundingBox();
   await child.mouse.click(box.x+(120.5/size)*box.width,box.y+(80.5/size)*box.height);
   assert.notEqual(await child.evaluate(()=>u.species_at(120,80)),0);
   await child.locator("#ecology-dock .ecology-step").click();
   await child.waitForFunction(()=>u.simulation_ticks()===9720);
   const after=await journal();
   assert.equal(after.ticks,9720);
   assert(!after.history.some(r=>r[0]===0),"fixture did not reach compaction boundary");
   await child.getByRole("button",{name:"Undo",exact:true}).click();
   assert.deepEqual(await child.evaluate(()=>[u.simulation_ticks(),u.species_at(120,80)]),[9719,0]);
   const undo=await journal();
   if(process.env.SAND_BASELINE==="1"){
    assert(!undo.history.some(r=>r[0]===0),"expected original build to lose earlier sample");
   }else{
    assert.deepEqual(undo.history,before.history,"undo must restore compacted samples from the actual pre-edit state");
   }
   await child.getByRole("button",{name:"Redo",exact:true}).click();
   assert.equal(await child.evaluate(()=>u.simulation_ticks()),9720);
   assert.deepEqual((await journal()).history,after.history);
   console.log("Observation stroke undo across daily history compaction",size,process.env.SAND_BASELINE==="1"?"BASELINE reproduced":"PASS");
  }finally{await ctx.close();}
 }
};
