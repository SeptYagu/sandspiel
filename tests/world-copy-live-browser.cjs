const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const start=14500, bankHost=[22,44], marker=[39,45];
const history=[4800,1,3,2,2,4,1], censusAt4800=[4800,1,0,0,0,1,9,6];
function fixture(n,bank){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  const index=(x,y)=>x*n+y;
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,i*2);
  function set(x,y,s,a,b,stamp=0){
    const i=index(x,y);
    cells.set([s,a,b,0],i*4);
    birth.writeUInt16LE(stamp,i*2);
  }
  set(22,43,1,0,0); // stable cap: preserve an actual occupied shared seed bed
  set(22,44,11,55,0x21,9);
  set(22,45,22,4,3);
  set(22,46,1,0,0);
  set(31,35,3,0,0);
  const snapshot={format:bank?6:5,size:n,ticks:start,cells:cells.toString("base64"),heat:heat.toString("base64"),
    birth:birth.toString("base64"),history:[censusAt4800],random:[13,37,42],
    grassSeedBirths:history,grassGerminations:[4800,1,1,1,2,2,0],
    animalBirths:[4800,1,0,0,2,1,0],animalDeaths:[start,2,...Array(10).fill(0)]};
  if(bank)snapshot.sharedBed=[index(...bankHost),19+(30<<8)+(0x11<<16),8*65536+20];
  return {kind:"sandspiel-world-backup",version:1,name:"Paired ecology source",snapshot,terrain:{
    version:1,environment:"wetland",seed:"Live test source recipe",simulationSeed:57,
  }};
}
async function record(page,id){
  return page.evaluate(async worldId=>{
    const d=await new Promise((res,rej)=>{
      const req=indexedDB.open("sandspiel-worlds",1);
      req.onsuccess=()=>res(req.result);req.onerror=()=>rej(req.error);
    });
    try{
      const data=await new Promise((res,rej)=>{
        const tx=d.transaction(["worlds","snapshots"],"readonly");
        const world=tx.objectStore("worlds").get(worldId);
        const snap=tx.objectStore("snapshots").get(worldId);
        tx.oncomplete=()=>res({meta:world.result,snapshot:snap.result});
        tx.onerror=()=>rej(tx.error);
      });
      if(!data.meta||!data.snapshot)return null;
      const s=data.snapshot;
      const sha=async b=>Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b))).map(x=>x.toString(16).padStart(2,"0")).join("");
      const i=(39*data.meta.size+45)*4;
      return {meta:data.meta,
        checkpoint:{format:s.format,ticks:s.ticks,bytes:await sha(s.bytes),heat:await sha(s.heat),birth:await sha(s.birth),
          history:s.history,random:s.random,weather:s.weather,sharedBed:s.sharedBed,
          grassSeedBirths:s.grassSeedBirths,grassGerminations:s.grassGerminations,animalBirths:s.animalBirths,animalDeaths:s.animalDeaths,
          marker:s.bytes[i],markerTemp:s.heat[i/4]}};
    } finally{d.close();}
  },id);
}
module.exports=async function worldCopyLive(browser,base) {
  for(const [tag,lang,n,viewport,bank] of [
    ["desktop","en",300,{width:1320,height:850},true],
    ["portrait","zh",450,{width:320,height:568},true],
    ["landscape","en",300,{width:667,height:375},false],
  ]){
    const c=await browser.newContext({viewport,hasTouch:tag!=="desktop",locale:lang==="zh"?"zh-CN":"en-US",serviceWorkers:"block"});
    try{
      await c.addInitScript(()=>{window.stopboot=true;});
      let cloudWrites=0,cloudSessions=0;
      const origin=new URL(base).origin;
      await c.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      const fakeCloud=page=>page.route("**/save-api/**",r=>{
        const req=r.request(),u=new URL(req.url());
        if(u.origin!==origin)return r.abort();
        if(!["GET","HEAD"].includes(req.method()))cloudWrites++;
        if(req.method()==="GET"&&u.pathname==="/save-api/session"){
          cloudSessions++;
          return r.fulfill({json:{authenticated:false,checkpoint:2}});
        }
        return r.fulfill({status:403,json:{error:"test-only cloud disabled"}});
      });
      const p=await c.newPage(),errors=[];
      await fakeCloud(p);
      p.on("pageerror",e=>errors.push(e.message));
      const url=id=>base+"?size="+n+"&lang="+lang+(id?"&world="+encodeURIComponent(id):"");
      const ready=async(page,id=null)=>{
        await page.waitForFunction(w=>window.UI?.state?.worldStorage?.ready&&window.u&&(!w||UI.state.worldStorage.current.id===w),id);
        await page.evaluate(()=>{if(!UI.state.paused)UI.pause();});
      };
      const saveMeta=page=>page.evaluate(()=>UI.state.worldStorage.current);
      const open=page=>page.locator(".world-manager-button").click();
      const counts=page=>page.evaluate(async()=>{
        const d=await new Promise((res,rej)=>{const r=indexedDB.open("sandspiel-worlds",1);r.onerror=()=>rej(r.error);r.onsuccess=()=>res(r.result);});
        try{
          return await new Promise((res,rej)=>{
            const t=d.transaction(["worlds","snapshots"],"readonly"),a=t.objectStore("worlds").count(),b=t.objectStore("snapshots").count();
            t.onerror=()=>rej(t.error);t.oncomplete=()=>res([a.result,b.result]);
          });
        }finally{d.close();}
      });
      await p.goto(url());await ready(p);
      const initial=(await saveMeta(p)).id;
      await open(p);
      const files=p.locator(".world-backup-file");
      await files.setInputFiles({name:"fork-source.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(n,bank)))});
      await p.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==initial);
      await ready(p);
      const source=(await saveMeta(p)).id;
      const sourceBefore=await record(p,source);
      assert.equal(sourceBefore.checkpoint.ticks,start);
      assert.equal(sourceBefore.checkpoint.marker,0);
      const live=await p.evaluate(({point,source})=>{
        localStorage.setItem("sandspiel-cloud-link:"+source,JSON.stringify({cloudRevision:8,localRevision:UI.state.worldStorage.current.revision}));
        // This known independent local value is outside the snapshot's copy
        // boundary. It must not be adopted, removed, or rewritten by a fork.
        localStorage.setItem("sandspiel-recovery:"+source,JSON.stringify({test:"untouched pending peer"}));
        u.push_undo();u.paint(...point,1,1); // Wall
        u.heat_brush(...point,1,29);
        for(let i=0;i<9;i++)u.tick();
        return {tick:u.simulation_ticks(),temp:u.temperature_at(...point),marker:u.species_at(...point),
          undo:u.undo_depth(),redo:u.redo_depth(),random:Array.from(u.simulation_random_state()),
          weather:Array.from(u.weather_checkpoint()),seeds:Array.from(u.grass_seed_birth_observation()),
          germ:Array.from(u.grass_germination_observation()),animal:Array.from(u.animal_birth_observation()),
          deaths:Array.from(u.animal_death_observation()),bank:Array.from(u.shared_bed_checkpoint())};
      },{point:marker,source});
      assert.equal(live.tick,start+9);assert.equal(live.marker,1);assert.equal(Boolean(live.bank.length),bank);
      assert.ok(live.undo>0);assert.deepEqual(live.seeds,history);
      assert.deepEqual(await record(p,source),sourceBefore);
      const priorTotal=await counts(p);
      await open(p);
      const button=p.locator("[data-world-copy-progress]");
      assert.equal(await button.textContent(),lang==="zh"?"复制当前进度":"Copy current progress");
      const status=p.locator(".world-copy-status [data-copy-id]");
      await button.press("Enter");await status.waitFor();
      const firstId=await status.getAttribute("data-copy-id");
      const first=await record(p,firstId);
      await Promise.all([button.press("Enter"),p.waitForFunction(id=>{
        const s=document.querySelector(".world-copy-status [data-copy-id]");
        return s&&s.getAttribute("data-copy-id")!==id;
      },firstId)]);
      const secondId=await status.getAttribute("data-copy-id");
      assert.notEqual(secondId,firstId);
      const second=await record(p,secondId);
      assert.notEqual(first.meta.name,second.meta.name);
      assert.equal(first.meta.revision,1);
      assert.deepEqual(first.checkpoint,second.checkpoint);
      assert.deepEqual(first.meta.terrain,sourceBefore.meta.terrain);
      assert.equal(first.checkpoint.ticks,live.tick);
      assert.equal(first.checkpoint.marker,live.marker);
      assert.equal(first.checkpoint.markerTemp,live.temp);
      assert.deepEqual(first.checkpoint.random,live.random);
      assert.deepEqual(first.checkpoint.weather,live.weather);
      assert.deepEqual(first.checkpoint.grassSeedBirths,live.seeds);
      assert.deepEqual(first.checkpoint.history[0],censusAt4800);
      assert.deepEqual(first.checkpoint.grassGerminations,live.germ);
      assert.deepEqual(first.checkpoint.animalBirths,live.animal);
      assert.deepEqual(first.checkpoint.animalDeaths,live.deaths);
      assert.deepEqual(first.checkpoint.sharedBed??[],live.bank);
      assert.equal(first.checkpoint.format,bank?6:5);
      assert.deepEqual(await counts(p),priorTotal.map(x=>x+2));
      assert.deepEqual(await record(p,source),sourceBefore);
      assert.equal((await saveMeta(p)).id,source);
      assert.equal(new URL(p.url()).searchParams.get("world"),source);
      assert.equal(await p.evaluate(()=>localStorage.getItem("sandspiel-active-world")),source);
      assert.deepEqual(await p.evaluate(({source,firstId,secondId})=>({
        sourceLink:JSON.parse(localStorage.getItem("sandspiel-cloud-link:"+source)).cloudRevision,
        priorRecovery:JSON.parse(localStorage.getItem("sandspiel-recovery:"+source)).test,
        copiedLinks:[firstId,secondId].map(id=>localStorage.getItem("sandspiel-cloud-link:"+id)),
        live:[u.simulation_ticks(),u.undo_depth(),u.redo_depth()]
      }),{source,firstId,secondId}),{sourceLink:8,priorRecovery:"untouched pending peer",copiedLinks:[null,null],
        live:[live.tick,live.undo,live.redo]});
      assert(await p.locator(".world-progress-copy").evaluate(e=>e.scrollWidth<=e.clientWidth+1));
      if(tag==="desktop"){
        await p.evaluate(()=>{
          const orig=IDBObjectStore.prototype.add;
          IDBObjectStore.prototype.add=function(...args){
            if(this.name==="snapshots")throw new DOMException("Intentional test-only quota failure","QuotaExceededError");
            return orig.apply(this,args);
          };
          window.releaseCopyFailure=()=>{IDBObjectStore.prototype.add=orig;};
        });
        try{
          await button.press("Enter");
          await p.getByText("The copy could not be saved. The original world was not changed.",{exact:true}).waitFor();
          assert.deepEqual(await counts(p),priorTotal.map(x=>x+2));
          assert.deepEqual(await record(p,source),sourceBefore);
          assert.equal((await saveMeta(p)).id,source);
        }finally{await p.evaluate(()=>window.releaseCopyFailure());}
      }
      // A real downloaded file must represent the current in-memory state
      // even with unchanged committed bytes and forbidden IndexedDB writes.
      // The web APIs are guarded only during the specific export operation.
      await p.evaluate(()=>{
        const original=IDBDatabase.prototype.transaction;
        let attempts=0;
        IDBDatabase.prototype.transaction=function(stores,mode,...rest){
          if(this.name==="sandspiel-worlds"&&mode==="readwrite"){
            attempts++;
            throw new DOMException("Intentional test-only checkpoint write failure","QuotaExceededError");
          }
          return original.call(this,stores,mode,...rest);
        };
        window.finishBackupGuard=()=>{
          IDBDatabase.prototype.transaction=original;
          return attempts;
        };
      });
      let fileBuffer,attempts;
      try{
        const backup=p.locator(".world-backup-export");
        assert((await backup.getAttribute("title")).length>0);
        const [download]=await Promise.all([p.waitForEvent("download"),backup.press("Enter")]);
        assert.match(download.suggestedFilename(),/\.sandspiel\.json$/);
        fileBuffer=await fs.readFile(await download.path());
        const snapshot=JSON.parse(fileBuffer.toString("utf8"));
        assert.equal(snapshot.kind,"sandspiel-world-backup");
        assert.equal(snapshot.version,1);
        assert.equal(snapshot.name,sourceBefore.meta.name);
        assert.deepEqual(snapshot.terrain,sourceBefore.meta.terrain);
        const q=snapshot.snapshot;
        assert.equal(q.format,bank?6:5);
        assert.equal(q.size,n);
        assert.equal(q.ticks,live.tick);
        const cell=marker[0]*n+marker[1];
        assert.equal(Buffer.from(q.cells,"base64")[cell*4],live.marker);
        assert.equal(Buffer.from(q.heat,"base64").readInt16LE(cell*2),live.temp);
        assert.deepEqual(q.random,live.random);
        assert.deepEqual(q.weather,live.weather);
        assert.deepEqual(q.sharedBed??[],live.bank);
        assert.deepEqual(q.grassSeedBirths,live.seeds);
        assert.deepEqual(q.grassGerminations,live.germ);
        assert.deepEqual(q.animalBirths,live.animal);
        assert.deepEqual(q.animalDeaths,live.deaths);
        assert.deepEqual(q.history,first.checkpoint.history);
        assert.deepEqual(await record(p,source),sourceBefore);
        assert.deepEqual(await counts(p),priorTotal.map(x=>x+2));
        assert.deepEqual(await p.evaluate(id=>({
          cloud:JSON.parse(localStorage.getItem("sandspiel-cloud-link:"+id)).cloudRevision,
          peer:JSON.parse(localStorage.getItem("sandspiel-recovery:"+id)).test,
          live:[u.simulation_ticks(),u.undo_depth(),u.redo_depth()]
        }),source),{cloud:8,peer:"untouched pending peer",live:[live.tick,live.undo,live.redo]});
      }finally{attempts=await p.evaluate(()=>window.finishBackupGuard());}
      assert.equal(attempts,0);
      await p.evaluate(id=>{localStorage.removeItem("sandspiel-recovery:"+id);},source);
      // Import the exact downloaded bytes into an independent world from
      // another page; the original page and both earlier copies stay put.
      const importer=await c.newPage();
      importer.on("pageerror",e=>errors.push(e.message));
      await fakeCloud(importer);
      await importer.goto(url(initial));await ready(importer,initial);
      await open(importer);
      await importer.locator(".world-backup-file").setInputFiles({
        name:"reopened-live-backup.sandspiel.json",mimeType:"application/json",buffer:fileBuffer
      });
      await importer.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==initial);
      await ready(importer);
      const backupId=(await saveMeta(importer)).id;
      assert(![initial,source,firstId,secondId].includes(backupId));
      const reopened=await record(importer,backupId);
      assert.deepEqual(reopened.checkpoint,first.checkpoint);
      assert.deepEqual(reopened.meta.terrain,sourceBefore.meta.terrain);
      assert.equal(await importer.evaluate(id=>localStorage.getItem("sandspiel-cloud-link:"+id),backupId),null);
      await importer.close();
      const targetIds=[firstId,secondId,backupId];
      const tabs=[await c.newPage(),await c.newPage(),await c.newPage()];
      for(let i=0;i<tabs.length;i++){
        const page=tabs[i],id=targetIds[i];
        page.on("pageerror",e=>errors.push(e.message));
        await fakeCloud(page);
        await page.goto(url(id));await ready(page,id);
        assert.deepEqual(await page.evaluate(()=>[u.simulation_ticks(),u.undo_depth(),u.redo_depth()]),[live.tick,0,0]);
        await page.evaluate(()=>{for(let k=0;k<64;k++)u.tick();});
        await open(page);
        await page.locator(".world-save").click();
        await page.waitForFunction(()=>UI.state.worldStorage.current.revision>1);
      }
      const a=await record(p,firstId),b=await record(p,secondId),fromFile=await record(p,backupId);
      assert.equal(a.checkpoint.ticks,live.tick+64);
      assert.deepEqual(a.checkpoint,b.checkpoint);
      assert.deepEqual(a.checkpoint,fromFile.checkpoint);
      assert.deepEqual(await counts(p),priorTotal.map(x=>x+3));
      assert.deepEqual(await record(p,source),sourceBefore);
      assert.equal((await saveMeta(p)).id,source);
      assert.deepEqual(errors,[]);
      assert.ok(cloudSessions>0);
      assert.equal(cloudWrites,0);
      console.log("WORLD_BACKUP_READ_ONLY_BROWSER "+JSON.stringify({tag,lang,n,format:reopened.checkpoint.format,
        liveTick:live.tick,previousSavedTick:sourceBefore.checkpoint.ticks,importedSameBytes:true,replayed64:true,
        downloadedWithWritesRejected:true,attempts,originalUntouched:true,observationsPreserved:true,cloudWrites}));
      console.log("WORLD_COPY_LIVE_BROWSER "+JSON.stringify({tag,lang,n,format:first.checkpoint.format,tick:live.tick,
        sameSavedStateAfter64:true,sourceUnwritten:true,materialState:true,separateUndoAndCloud:true,independentCopies:2,cloudSessions,cloudWrites,
        transactionalFailure:tag==="desktop",savedBirths:first.checkpoint.grassSeedBirths}));
    }finally{await c.close();}
  }
};