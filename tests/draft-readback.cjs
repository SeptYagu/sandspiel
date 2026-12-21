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

async function animalDraft(browser,url,{size,kind,expectOld,attach}){
  const context=await browser.newContext({serviceWorkers:"block"});
  try{
    if(attach) await context.route("**/*",attach);
    await context.addInitScript(({size,kind})=>{
      window.stopboot=true;
      const key="yagu-sand-canvas-v1-"+size+"x"+size;
      const row={format:5,ticks:123,cols:size,rows:size,cells:btoa("\x01"+"\0".repeat(size*size*4-1))};
      const first={...row,animalBirths:[0,0,1,2],animalDeaths:[0,0,1,0,1,0,0,0,1,0,0,0]};
      if(kind==="absent-to-observed"){
        delete first.animalBirths;
        delete first.animalDeaths;
      }
      const second={...first};
      if(kind==="birth"){
        second.animalBirths=[0,0,3,2];
      }else if(kind==="death"){
        second.animalDeaths=[0,0,1,0,1,0,0,0,3,0,0,0];
      }else{
        second.animalBirths=[0,0,0,0];
        second.animalDeaths=Array(12).fill(0);
      }
      window.qaDraftKey=key;
      window.qaDraftFirst=JSON.stringify(first);
      window.qaDraftSecond=JSON.stringify(second);
      if(!sessionStorage.getItem("qa-animal-draft-seeded")){
        sessionStorage.setItem("qa-animal-draft-seeded","1");
        sessionStorage.setItem(key,window.qaDraftFirst);
      }
    },{size,kind});
    const page=await context.newPage(),target=new URL(url);
    target.searchParams.set("size",size);
    const open=async id=>{
      const destination=new URL(target);
      if(id)destination.searchParams.set("world",id);
      await page.goto(destination.href);
      await page.waitForFunction(()=>window.u&&window.UI?.state.worldStorage.ready);
      await page.evaluate(()=>UI.pause());
    };
    const baseId="legacy-"+size;
    const read=()=>page.evaluate(async baseId=>{
      const db=await new Promise((resolve,reject)=>{
        const r=indexedDB.open("sandspiel-worlds");r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);
      });
      try{
        const tx=db.transaction(["worlds","snapshots"],"readonly");
        const all=name=>new Promise((resolve,reject)=>{
          const r=tx.objectStore(name).getAll();r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);
        });
        const [worlds,rows]=await Promise.all([all("worlds"),all("snapshots")]);
        const ids=worlds.map(w=>w.id).filter(id=>id===baseId||id.startsWith(baseId+"-")).sort();
        const base=rows.find(s=>s.id===baseId);
        const projected=ids.map(id=>{
          const s=rows.find(s=>s.id===id),w=worlds.find(w=>w.id===id);
          return {id,revision:w.revision,updatedAt:w.updatedAt,format:s.format,ticks:s.ticks,
            birth:s.animalBirths??null,death:s.animalDeaths??null,wall:s.bytes[0],
            cellsEqual:s.bytes.length===base.bytes.length&&s.bytes.every((b,i)=>b===base.bytes[i]),
            heatEqual:s.heat.length===base.heat.length&&s.heat.every((h,i)=>h===base.heat[i])};
        });
        const payload=raw=>{
          const parsed=JSON.parse(raw);
          return {birth:parsed.animalBirths??null,death:parsed.animalDeaths??null};
        };
        return {rows:projected,remaining:sessionStorage.getItem(qaDraftKey),
          first:payload(qaDraftFirst),second:payload(qaDraftSecond),
          active:UI.state.worldStorage.current.id};
      }finally{db.close();}
    },baseId);
    const stage=(first=false)=>page.evaluate(first=>sessionStorage.setItem(qaDraftKey,first?qaDraftFirst:qaDraftSecond),first);
    await open();
    const before=await read();
    assert.equal(before.rows.length,1);
    assert.equal(before.remaining,null);
    assert.equal(before.active,baseId);
    assert.deepEqual([before.rows[0].birth,before.rows[0].death],[before.first.birth,before.first.death]);
    assert.notDeepEqual(before.first,before.second);
    await stage();
    await open(baseId);
    const after=await read();
    assert.equal(after.remaining,null);
    assert.equal(after.active,baseId);
    assert.deepEqual(after.rows[0],before.rows[0],"original migration must not change at all");
    if(expectOld){
      assert.equal(after.rows.length,1,"stock loses distinct observation-only draft");
    }else{
      assert.equal(after.rows.length,2,"a distinct draft with the same cells needs a separate recovery copy");
      const copy=after.rows[1];
      assert.deepEqual([copy.format,copy.ticks,copy.wall,copy.cellsEqual,copy.heatEqual],[5,123,1,true,true]);
      assert.deepEqual([copy.birth,copy.death],[after.second.birth,after.second.death]);
      for(const exactOriginal of [false,true]){
        await stage(exactOriginal);
        await open(baseId);
        const retry=await read();
        assert.equal(retry.remaining,null);
        assert.deepEqual(retry.rows,after.rows,"a previously saved byte/observation-identical draft must not fork again");
      }
      await open(copy.id);
      const restored=await page.evaluate(()=>[u.simulation_ticks(),u.species_at(0,0),
        Array.from(u.animal_birth_observation()),Array.from(u.animal_death_observation())]);
      assert.deepEqual(restored,[123,1,copy.birth,copy.death],"WASM restores both preserved observations");
    }
    console.log("DRAFT_ANIMAL_DEDUP "+JSON.stringify({size,kind,stock:expectOld,before:before.rows,after:after.rows}));
  }finally{await context.close();}
}

module.exports=async function suite(browser,url,{expectOld=false,attach,onlyAnimalDedup=false,expectAnimalDedupOld=false}={}){
  if(!onlyAnimalDedup){
  for(const size of [300,450]) for(const damage of ["intact","truncated","changed-valid"]) {
    await exercise(browser,url,{size,damage,expectOld,attach});
  }
  }
  // Historical thermal-only comparison mode predates animal observations.
  if(!expectOld)for(const size of [300,450])for(const kind of ["birth","death","absent-to-observed"]){
    await animalDraft(browser,url,{size,kind,expectOld:expectAnimalDedupOld,attach});
  }
};
