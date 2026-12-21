"use strict";
const assert=require("node:assert/strict");
const fields=["grassSeedBirths","grassGerminations","animalBirths","animalDeaths"];
const originalTick=12000;
const candidateError={
  en:"Local ecology records kept. Save the cloud version as a copy.",
  zh:"已保留本机生态记录，请把云端版本另存为副本。",
};
const existingError={
  en:"Local grass seed records kept. Save the cloud version as a copy.",
  zh:"已保留本机草本结籽记录，请把云端版本另存为副本。",
};

function fixture(size,kind){
  const bytes=Buffer.alloc(size*size*4);
  bytes[0]=1;
  const heat=Buffer.alloc(size*size*2);
  for(let i=0;i<size*size;i++)heat.writeInt16LE(20,i*2);
  const data={format:5,size,ticks:originalTick,cells:bytes.toString("base64"),heat:heat.toString("base64"),history:[],random:[73,1,0]};
  switch(kind){
    case "germ":data.grassGerminations=[9600,1,3,2];break;
    case "birth":data.animalBirths=[9600,1,2,1];break;
    case "death":data.animalDeaths=[9600,1,0,0,0,1,0,0,0,0,0,2];break;
    case "closed-zero":data.grassGerminations=[0,0,0,0,1,0,0];break;
    case "existing-guard":data.grassSeedBirths=[9600,1,2,0];break;
    case "empty-partial":
      for(const k of fields)data[k]=[originalTick,1,...Array(k==="animalDeaths"?10:2).fill(0)];
      break;
    case "old-no-records":break;
    default:assert.fail("unknown scenario "+kind);
  }
  return {kind:"sandspiel-world-backup",version:1,name:"Local ecology fixture",snapshot:data};
}

async function verify(browser,base,{size,lang,kind,stock}){
  const zh=lang==="zh", origin=new URL(base).origin;
  const context=await browser.newContext({
    locale:zh?"zh-CN":"en-US",
    viewport:zh?{width:390,height:844}:{width:1300,height:850},
    serviceWorkers:"block",
  });
  let allowed=0,blocked=0;
  await context.addInitScript(()=>{window.stopboot=true;});
  await context.route("**/*",route=>{
    if(new URL(route.request().url()).origin===origin){allowed++;return route.continue();}
    blocked++;return route.abort("blockedbyclient");
  });
  const page=await context.newPage(),errors=[];
  page.on("pageerror",e=>errors.push(e.message));
  const label=(en,cn)=>zh?cn:en;
  const source=fixture(size,kind);
  let target=null,remote=null,received=0,written=0,rejectedStale=0;
  try{
    await page.route("**/save-api/**",async route=>{
      const request=route.request(),url=new URL(request.url());
      if(url.origin!==origin){blocked++;return route.abort("blockedbyclient");}
      const path=url.pathname,method=request.method();
      if(path==="/save-api/session"&&method==="GET")
        return route.fulfill({json:{authenticated:true,checkpoint:2}});
      if(path==="/save-api/worlds"&&method==="GET")
        return route.fulfill({json:{worlds:remote?[{id:target,name:remote.name,revision:remote.revision,size}]:[]}});
      if(path==="/save-api/worlds/"+target&&method==="PUT"){
        const sent=request.postDataJSON();
        if(sent.expectedRevision===1&&remote?.revision===2){
          // Opening an independent copy keeps the old world's standard
          // save-before-switch behavior. Its linked background attempt is
          // stale and cannot overwrite the now-newer fake cloud revision.
          assert.equal(written,1);
          assert.equal(sent.snapshot.ticks,originalTick);
          assert.equal(Buffer.from(sent.snapshot.cells,"base64")[(3*size+4)*4],0);
          for(const f of fields)assert.equal(sent.snapshot[f],undefined);
          rejectedStale++;
          return route.fulfill({status:409,json:{error:"revision_conflict"}});
        }
        assert.equal(sent.expectedRevision,0);
        assert.equal(sent.snapshot.ticks,originalTick);
        for(const f of fields)assert.equal(sent.snapshot[f],undefined);
        assert.equal(++written,1);
        // Remote revisions contain real physical bytes but no local-only fields.
        const contents=Buffer.from(sent.snapshot.cells,"base64");
        assert.equal(contents[0],1);
        contents[(3*size+4)*4]=1;
        remote={revision:1,name:"Different cloud physical fixture",snapshot:{...sent.snapshot,cells:contents.toString("base64"),ticks:originalTick+1}};
        return route.fulfill({json:{revision:1}});
      }
      if(path==="/save-api/worlds/"+target&&method==="GET"&&remote){
        received++;
        return route.fulfill({json:remote});
      }
      return route.fulfill({status:404,json:{error:"fixture_only"}});
    });
    const ready=async()=>{
      await page.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
      await page.evaluate(()=>{if(!UI.state.paused)UI.pause();});
    };
    const now=()=>page.evaluate(()=>UI.state.worldStorage.current.id);
    const menu=async()=>{
      const input=page.locator(".world-backup-file");
      if(!(await input.count()))await page.locator(".world-manager-button").click();
      return input;
    };
    const facts=id=>page.evaluate(async ({id,fields})=>{
      const result=request=>new Promise((yes,no)=>{request.onsuccess=()=>yes(request.result);request.onerror=()=>no(request.error)});
      const db=await result(indexedDB.open("sandspiel-worlds"));
      try{
        const tx=db.transaction(["worlds","snapshots"],"readonly");
        const [meta,snapshot]=await Promise.all([result(tx.objectStore("worlds").get(id)),result(tx.objectStore("snapshots").get(id))]);
        const digest=async bytes=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),b=>b.toString(16).padStart(2,"0")).join("");
        return {meta,tick:snapshot.ticks,pixel:snapshot.bytes[(3*meta.size+4)*4],dataHash:await digest(snapshot.bytes),
          heatHash:await digest(snapshot.heat),extra:Object.fromEntries(fields.map(k=>[k,snapshot[k]??null])),
          link:JSON.parse(localStorage.getItem("sandspiel-cloud-link:"+id))};
      }finally{db.close();}
    },{id,fields});
    await page.goto(base+"?size="+size+"&lang="+lang);await ready();
    const prior=await now();
    const input=await menu();
    await input.setInputFiles({name:"local-ecology.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(source))});
    await page.waitForURL(url=>url.searchParams.get("world")&&url.searchParams.get("world")!==prior);
    await ready();target=await now();
    await menu();
    const cloud=page.locator(".world-cloud");
    await cloud.getByRole("button",{name:label("Upload current world","上传当前世界"),exact:true}).click();
    await cloud.getByText(label("Current world synced.","当前世界已同步。"),{exact:true}).waitFor();
    const before=await facts(target);
    assert.equal(before.tick,originalTick);assert.equal(before.pixel,0);
    assert.deepEqual(before.extra,Object.fromEntries(fields.map(f=>[f,source.snapshot[f]??null])));
    assert.deepEqual(before.link,{cloudRevision:1,localRevision:before.meta.revision});
    remote.revision=2;
    await cloud.getByRole("button",{name:label("Refresh list","刷新云端列表"),exact:true}).click();
    const ordinary=kind==="empty-partial"||kind==="old-no-records";
    const protects=kind==="existing-guard"||(!stock&&!ordinary);
    const open=cloud.getByRole("button",{name:label("Open","继续"),exact:true});
    if(protects){
      await open.click();
      await cloud.getByText((kind==="existing-guard"?existingError:candidateError)[lang],{exact:true}).waitFor();
      assert.equal(await now(),target);
      assert.deepEqual(await facts(target),before);
      const opened=page.waitForURL(url=>url.searchParams.get("world")&&url.searchParams.get("world")!==target);
      await cloud.getByRole("button",{name:label("Save a copy","另存副本"),exact:true}).click();
      await opened;await ready();
      const copy=await facts(await now());
      assert.notEqual(copy.meta.id,target);assert.equal(copy.meta.revision,1);
      assert.equal(copy.pixel,1);assert.equal(copy.tick,originalTick+1);
      assert.equal(copy.heatHash,before.heatHash);assert.notEqual(copy.dataHash,before.dataHash);
      assert.equal(copy.link,null);assert.ok(Object.values(copy.extra).every(v=>v===null));
      const committed=await facts(target);
      assert.equal(committed.meta.revision,before.meta.revision+1);
      for(const key of ["id","name","size","format","createdAt"])assert.deepEqual(committed.meta[key],before.meta[key]);
      for(const key of ["tick","pixel","dataHash","heatHash","link"])assert.deepEqual(committed[key],before[key]);
      for(const f of fields){
        // The normal save adds a freshly empty observation for any missing
        // counter; it must preserve all previously recorded rows untouched.
        const empty=[originalTick,1,...Array(f==="animalDeaths"?10:2).fill(0)];
        assert.deepEqual(committed.extra[f],before.extra[f]??empty);
      }
      assert.equal(received,2);
    }else{
      const loaded=page.waitForEvent("framenavigated",f=>f===page.mainFrame());
      await open.click();await loaded;await ready();
      assert.equal(await now(),target);
      const after=await facts(target);
      assert.equal(after.meta.revision,before.meta.revision+1);
      assert.deepEqual(after.link,{cloudRevision:2,localRevision:after.meta.revision});
      assert.equal(after.pixel,1);assert.equal(after.tick,originalTick+1);
      assert.equal(after.heatHash,before.heatHash);assert.notEqual(after.dataHash,before.dataHash);
      assert.ok(Object.values(after.extra).every(v=>v===null));
      assert.equal(received,1);
    }
    assert.deepEqual(errors,[]);
    assert.equal(written,1);assert(allowed>=5);
    console.log("CLOUD_ECOLOGY_BROWSER "+JSON.stringify({size,lang,kind,stock,protected:protects,
      originalsByteVerified:true,physicalCopyOrRestore:true,reloads:1,apiReads:received,acceptedApiWritesToMock:written,rejectedStaleApiWritesToMock:rejectedStale,allowed,blocked}));
  }finally{await context.close();}
}

module.exports=async function runCloudEcology(browser,base,{stock=false}={}){
  for(const [size,lang] of [[300,"en"],[450,"zh"]]){
    for(const kind of ["germ","birth","death","closed-zero","existing-guard","empty-partial","old-no-records"]){
      await verify(browser,base,{size,lang,kind,stock});
    }
  }
};
