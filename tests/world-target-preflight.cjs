"use strict";
const assert=require("node:assert/strict");

module.exports=async function worldTargetPreflight(browser,url,{old=false}={}){
  for(const [lang,size,viewport] of [['en',300,{width:1280,height:800}],['zh',450,{width:390,height:844}]]){
    const c=await browser.newContext({viewport,serviceWorkers:"block"});
    try {
      await c.addInitScript(()=>{window.stopboot=true});
      const p=await c.newPage();
      await p.route(/^https?:/,r=>new URL(r.request().url()).origin===new URL(url).origin?r.continue():r.abort());
      const entry=new URL(url);entry.searchParams.set("lang",lang);entry.searchParams.set("size",size);
      const ready=()=>p.waitForFunction(()=>window.UI?.state.worldStorage.ready && window.u);
      const menu=()=>p.locator(".world-manager-button").click();
      const open=id=>p.locator('.world-open[data-world-id="'+id+'"]').click();
      await p.goto(entry.href);await ready();
      const healthy=new URL(p.url()).searchParams.get("world");assert.ok(healthy);
      await menu();await p.locator(".world-name").fill("target fixture");
      await p.locator(".world-new-size").selectOption(String(size));
      await p.locator(".world-create-button").click();
      await p.waitForURL(u=>u.searchParams.get("world")!==healthy);await ready();
      const target=new URL(p.url()).searchParams.get("world");assert.ok(target);
      await menu();await open(healthy);await p.waitForURL(u=>u.searchParams.get("world")===healthy);await ready();
      const stores=mode=>p.evaluate(async ({healthy,target,mode})=>{
        const req=indexedDB.open("sandspiel-worlds");
        const run=r=>new Promise((ok,fail)=>{r.onsuccess=()=>ok(r.result);r.onerror=()=>fail(r.error);});
        const db=await run(req);
        try{
          const tx=db.transaction(["worlds","snapshots"],mode==="damage"?"readwrite":"readonly");
          const finished=new Promise((ok,fail)=>{tx.oncomplete=ok;tx.onabort=()=>fail(tx.error);});
          const metas=tx.objectStore("worlds"),snapshots=tx.objectStore("snapshots");
          const keys=[metas.get(healthy),metas.get(target),snapshots.get(target)];
          const [a,b,x]=await Promise.all(keys.map(run));
          const key="sandspiel-recovery:"+target;
          if(mode==="damage"){
            const encode=data=>{let s="";for(let i=0;i<data.length;i+=16000)s+=String.fromCharCode(...data.subarray(i,i+16000));return btoa(s);};
            const record={format:5,ticks:321,revision:b.revision,writer:b.writer,at:b.updatedAt+1,
              cells:encode(x.bytes),heat:encode(new Uint8Array(x.heat.buffer,x.heat.byteOffset,x.heat.byteLength)),history:[]};
            window.readableJournal=JSON.stringify(record);
            localStorage.setItem(key,"present but unreadable");
            snapshots.put({...x,heat:new Int16Array([42])});
          }else if(mode==="journal"){
            localStorage.setItem(key,window.readableJournal);
          }
          await finished;
          return {activeRevision:a.revision,targetRevision:b.revision,
            length:mode==="damage"?1:x.heat.length,first:mode==="damage"?42:x.heat[0],
            journal:mode==="journal"?null:localStorage.getItem(key)};
        }finally{db.close();}
      },{healthy,target,mode});
      const damaged=await stores("damage");await menu();
      await p.evaluate(()=>{window.originalUniverse=window.u;});
      const base=p.url();await open(target);
      if(old){
        await p.waitForURL(u=>u.searchParams.get("world")===target);
        await p.waitForFunction(()=>window.UI?.state.worldStorage.status==="error");
        console.log(JSON.stringify({lang,size,old,leftHealthy:true}));continue;
      }
      const error=p.locator(".world-error");
      await error.waitFor();
      assert.match(await error.textContent(),lang==="zh"?/当前世界仍保持打开/:/current world is still open/);
      assert.equal(p.url(),base);
      assert.ok(await p.evaluate(()=>u===window.originalUniverse && UI.state.worldStorage.ready && UI.state.worldStorage.status==="saved"));
      assert.deepEqual(await stores("read"),damaged);
      await stores("journal");
      await open(target);await p.waitForURL(u=>u.searchParams.get("world")===target);await ready();
      assert.equal(await p.evaluate(()=>u.simulation_ticks()),321);
      const restored=await stores("read");
      assert.equal(restored.targetRevision,damaged.targetRevision+1);
      assert.equal(restored.length,size*size);
      assert.equal(restored.journal,null);
      await menu();await open(healthy);await p.waitForURL(u=>u.searchParams.get("world")===healthy);await ready();
      console.log(JSON.stringify({lang,size,old,keptHealthy:true,noWriteOnRejection:true,validJournalAndHealthySwitch:true}));
    }finally{await c.close();}
  }
};
