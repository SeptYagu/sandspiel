"use strict";
const assert=require("node:assert/strict");
const host=[22,44],marker=[32,40],starting=14501;
function snapshot(size,bankFixture){
  const cells=Buffer.alloc(size*size*4),heat=Buffer.alloc(size*size*2),birth=Buffer.alloc(size*size*2);
  for(let i=0;i<size*size;i++)heat.writeInt16LE(20,2*i);
  const put=(x,y,s,e,n,b=0)=>{const i=x*size+y;cells.set([s,e,n,0],i*4);birth.writeUInt16LE(b,i*2);};
  if(bankFixture){
    put(host[0],host[1]-1,19,30,0x11,8);
    put(...host,11,55,0x21,9);
    put(host[0],host[1]+1,22,0,3); // can park but cannot then germinate in this actual seed bed
    put(host[0],host[1]+2,1,0,0);
  }else put(...marker,1,0,0);
  return {format:5,size,ticks:bankFixture?starting:starting+97,cells:cells.toString("base64"),
    heat:heat.toString("base64"),birth:birth.toString("base64"),history:[],random:[13,37,42]};
}
async function exercise(browser,base,{size,lang,active,stock}){
  const zh=lang==="zh",origin=new URL(base).origin;
  const tr=(a,b)=>zh?b:a, sharedError=tr("Cloud sync cannot preserve seeds sharing a bed. Export a local backup instead.","云同步暂不支持共床草籽，请导出本机备份。");
  const fakeError=tr("Sync is unavailable. Your local save is safe.","同步暂不可用，本机存档不会丢。");
  const c=await browser.newContext({locale:zh?"zh-CN":"en-US",viewport:zh?{width:420,height:850}:{width:1280,height:820},serviceWorkers:"block"});
  try{
    let assets=0,blocked=0,remoteReads=0,put=0,localBankId=null,invalid=false;
    await c.addInitScript(()=>{window.stopboot=true;});
    await c.route("**/*",route=>{
      if(new URL(route.request().url()).origin===origin){assets++;return route.continue();}
      blocked++;return route.abort("blockedbyclient");
    });
    const page=await c.newPage(),errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    const remote=snapshot(size,false);
    await page.route("**/save-api/**",route=>{
      const q=route.request(),u=new URL(q.url());
      if(u.origin!==origin)return route.abort();
      if(q.method()!=="GET"){put++;return route.fulfill({status:409,json:{error:"fixture_disallows_writes"}});}
      if(u.pathname==="/save-api/session")return route.fulfill({json:{authenticated:true,checkpoint:2}});
      if(u.pathname==="/save-api/worlds")return route.fulfill({json:{worlds:localBankId?
        [{id:localBankId,name:"Remote exact fixture",revision:7,size}]:[]}});
      if(localBankId&&u.pathname==="/save-api/worlds/"+localBankId){
        remoteReads++;
        return route.fulfill({json:{revision:7,snapshot:invalid?{...remote,heat:"bad"}:remote}});
      }
      return route.fulfill({status:404,json:{}});
    });
    const ready=()=>page.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
    const now=()=>page.evaluate(()=>UI.state.worldStorage.current.id);
    const open=()=>page.locator(".world-manager-button").click();
    const close=()=>page.locator(".world-menu-heading button").click();
    const idChanged=from=>page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==from);
    const worldInfo=id=>page.evaluate(async id=>{
      const req=q=>new Promise((res,rej)=>{q.onsuccess=()=>res(q.result);q.onerror=()=>rej(q.error);});
      const db=await req(indexedDB.open("sandspiel-worlds"));
      try{
        const tx=db.transaction(["worlds","snapshots"],"readonly");
        const [meta,s]=await Promise.all([req(tx.objectStore("worlds").get(id)),req(tx.objectStore("snapshots").get(id))]);
        const hash=async b=>b===undefined?null:Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b)),v=>v.toString(16).padStart(2,"0")).join("");
        const {bytes,heat,birth,...rest}=s;
        return {meta,state:{rest,bytes:await hash(bytes),heat:await hash(heat),birth:await hash(birth)},link:JSON.parse(localStorage.getItem("sandspiel-cloud-link:"+id))};
      }finally{db.close();}
    },id);
    await page.goto(base+"?size="+size+"&lang="+lang);await ready();
    const blank=await now();
    await open();
    const backup={kind:"sandspiel-world-backup",version:1,name:"Genuine bank test",snapshot:snapshot(size,true)};
    await page.locator(".world-backup-file").setInputFiles({name:"source-before-native-park.sandspiel.json",
      mimeType:"application/json",buffer:Buffer.from(JSON.stringify(backup))});
    await idChanged(blank);await ready();
    localBankId=await now();
    const observed=await page.evaluate(({host})=>{
      if(!UI.state.paused)UI.pause();
      const ledger=()=>Array.from(u.ecology_stats()).slice(25,27);
      const start={tick:u.simulation_ticks(),seed:u.species_at(host[0],host[1]-1),
        plant:u.species_at(...host),slot:Array.from(u.shared_bed_checkpoint()),ledger:ledger()};
      let slot=[];
      for(let j=0;j<32&&!slot.length;j++){u.tick();slot=Array.from(u.shared_bed_checkpoint());}
      return {start,end:{tick:u.simulation_ticks(),slot,ledger:ledger(),seedCells:u.ecology_stats()[19],
        host:u.species_at(...host),oldSeed:u.species_at(host[0],host[1]-1)}};
    },{host});
    assert.equal(observed.start.seed,19);assert.equal(observed.start.plant,11);assert.deepEqual(observed.start.slot,[]);
    assert.ok(observed.end.tick>observed.start.tick&&observed.end.tick<=observed.start.tick+32);
    assert.equal(observed.end.slot.length,3);
    assert.equal(observed.end.slot[0],host[0]*size+host[1]);
    assert.equal(observed.end.slot[1]&255,19);
    assert.equal(observed.end.seedCells,1);assert.equal(observed.end.oldSeed,0);assert.equal(observed.end.host,11);
    assert.deepEqual(observed.end.ledger,observed.start.ledger);
    await open();
    const initial=await worldInfo(localBankId);
    await page.locator(".world-save").click();
    await page.waitForFunction(r=>UI.state.worldStorage.current.revision>r,initial.meta.revision);
    assert.equal((await worldInfo(localBankId)).meta.format,6);
    if(!active){
      await page.locator('.world-open[data-world-id="'+blank+'"]').click();
      await idChanged(localBankId);await ready();assert.equal(await now(),blank);
    }else await close();
    const saved=await worldInfo(localBankId);
    assert.deepEqual(saved.state.rest.sharedBed,observed.end.slot);
    const link={localRevision:saved.meta.revision,cloudRevision:6};
    await page.evaluate(({id,link})=>localStorage.setItem("sandspiel-cloud-link:"+id,JSON.stringify(link)),{id:localBankId,link});
    const old=await worldInfo(localBankId),visible=await now();
    const box=page.locator(".world-cloud");
    const err=()=>box.getByText(sharedError,{exact:true}).waitFor();
    const userOpen=()=>box.getByRole("button",{name:tr("Open","继续"),exact:true}).click();
    const copy=()=>box.getByRole("button",{name:tr("Save a copy","另存副本"),exact:true}).click();
    await open();await userOpen();await err();
    assert.equal(remoteReads,0);assert.equal(await now(),visible);assert.deepEqual(await worldInfo(localBankId),old);
    if(active){
      await close();await open();
      await box.getByRole("button",{name:tr("Upload current world","上传当前世界"),exact:true}).click();
      await err();assert.equal(remoteReads,0);assert.equal(put,0);
      assert.deepEqual(await worldInfo(localBankId),old);
    }
    if(stock){
      await close();await open();await copy();await err();
      assert.equal(remoteReads,0);assert.equal(await now(),visible);assert.deepEqual(await worldInfo(localBankId),old);
    }else{
      invalid=true;
      await copy();await box.getByText(fakeError,{exact:true}).waitFor();
      assert.equal(remoteReads,1);assert.equal(await now(),visible);assert.deepEqual(await worldInfo(localBankId),old);
      invalid=false;
      const moved=idChanged(visible);await copy();await moved;await ready();
      const copyId=await now();assert.notEqual(copyId,localBankId);assert.notEqual(copyId,blank);
      const b=await worldInfo(copyId),source=await worldInfo(localBankId);
      assert.equal(b.meta.format,5);assert.equal(b.meta.revision,1);assert.equal(b.link,null);
      assert.equal(b.state.rest.ticks,remote.ticks);assert.equal(b.state.rest.sharedBed,undefined);
      assert.deepEqual(await page.evaluate(([x,y])=>[u.species_at(x,y),Array.from(u.shared_bed_checkpoint())],marker),[1,[]]);
      assert.equal(source.meta.revision,old.meta.revision+(active?1:0));assert.deepEqual(source.link,link);
      assert.deepEqual(source.state,old.state);
      assert.deepEqual(await page.evaluate(id=>UI.state.worldStorage.list.filter(x=>x.id===id).length,localBankId),1);
      assert.equal(remoteReads,2);
    }
    assert.equal(put,0);assert.deepEqual(errors,[]);assert(assets>=5);
    console.log("CLOUD_BANK_COPY_BROWSER "+JSON.stringify({size,lang,active,stock,nativeParked:1,
      nativeWnClosed:true,hiddenSavedFormat:6,existingReplaceAndUploadGuard:true,invalidRejected:!stock,
      createdIndependent:!stock,sourceStateVerified:true,remoteReads,mockWrites:put,assets,blocked}));
  }finally{await c.close();}
}
module.exports=async function cloudBankedCopy(browser,base,{stock=false}={}){
  for(const [size,lang]of [[300,"en"],[450,"zh"]])
    for(const active of [false,true])await exercise(browser,base,{size,lang,active,stock});
};
