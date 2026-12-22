"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const os=require("node:os");
const http=require("node:http");
const path=require("node:path");
const {chromium}=require("playwright");
const ORIGIN="http://127.0.0.1:17895";
const SHA="3cae74d1886f17a5aa2c2f352f0f632be2ef39f4";
const names=["size","format","ticks","cells","heat","random","birth","weather","sharedBed",
  "grassGerminations","grassSeedBirths","animalBirths","animalDeaths"];
function equalWorld(got,want){
  assert.equal(got.kind,"sandspiel-world-backup");
  for(const k of names)assert.deepEqual(got.snapshot[k],want.snapshot[k],k);
}

async function run(){
  // Rejected outer requests remain rejected, never supplied by Playwright.
  // The app and all assets are genuinely served by the bundled Python process.
  for(const [name,code,method] of [
    ["/build-commit.txt",200,"GET"],["/offline-manifest.json",404,"GET"],
    ["/cloud/api/saves",404,"GET"],["/cloud/api/saves",405,"POST"]
  ]) {
    const r=await fetch(ORIGIN+name,{method,redirect:"error"});
    assert.equal(r.status,code,name);
    if(name==="/build-commit.txt")assert.equal((await r.text()).trim(),SHA);
  }
  const denied=await new Promise((yes,no)=>{
    const req=http.request(ORIGIN+"/",{headers:{Host:"invalid.test:17895"}},r=>{
      r.resume();r.on("end",()=>yes(r.statusCode));
    });
    req.on("error",no);req.end();
  });
  assert.equal(denied,400);
  const scratch=await fs.mkdtemp(path.join(os.tmpdir(),"sand-offline-browser-"));
  const args=["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader",
    "--disable-background-networking","--proxy-server=http://127.0.0.1:9","--proxy-bypass-list=127.0.0.1"];
  const gates={localResponses:0,blockedExternal:0,realRemoteResponses:0,closedSockets:0,wasm:0};
  async function withPage(dir,lang,view,work){
    const c=await chromium.launchPersistentContext(dir,{args,viewport:view,locale:lang,acceptDownloads:true,serviceWorkers:"block"});
    const errors=[];
    try {
      await c.route("**/*",route=>{
        if(new URL(route.request().url()).origin!==ORIGIN){gates.blockedExternal++;return route.abort();}
        return route.continue();
      });
      await c.routeWebSocket("**/*",ws=>{gates.closedSockets++;ws.close();});
      c.on("response",r=>{
        const u=new URL(r.url());
        if(u.protocol!=="http:"&&u.protocol!=="https:")return;
        if(u.origin!==ORIGIN){gates.realRemoteResponses++;return;}
        if(r.ok())gates.localResponses++;
        if(r.ok()&&u.pathname.endsWith(".wasm"))gates.wasm++;
      });
      // Preserve the exact network boundary; add only first-failure evidence.
      // Stock bootstrap can catch loader errors without raising pageerror.
      await c.addInitScript(()=>{
        window.stopboot=true;window.paused=true;
        window.offlinePolicyTrace=[];
        document.addEventListener("securitypolicyviolation", event=>{
          const key=event.effectiveDirective;
          const u=event.blockedURI;
          if(window.offlinePolicyTrace.length<30)window.offlinePolicyTrace.push({
            directive:key,blocked:u.split("?")[0].slice(0,220)
          });
        });
      });
      const p=c.pages()[0]||await c.newPage();
      const diagnostics={console:[],requests:[],badRequests:[]};
      const short=uri=>{const u=new URL(uri);return u.origin===ORIGIN?u.pathname:u.protocol+"/"+u.hostname;};
      const add=(key,value)=>{if(diagnostics[key].length<90)diagnostics[key].push(value);};
      p.on("pageerror",e=>errors.push(e.message));
      p.on("console",m=>{if(["warning","error"].includes(m.type()))add("console",[m.type(),m.text().slice(0,500)]);});
      p.on("requestfailed",r=>add("badRequests",[short(r.url()),r.failure()?.errorText??"",r.resourceType()]));
      p.on("response",r=>add("requests",[short(r.url()),r.status(),r.request().resourceType()]));
      try {
        const result=await work(p);
        assert.deepEqual(errors,[]);
        return result;
      } catch(e) {
        const boot=await p.evaluate(()=>{
          const ui=window.UI, u=window.u;
          return {loaded:document.readyState,commit:document.querySelector("#ui")?.dataset.buildCommit??null,
            acts:!!ui, wasm:!!u, width:u?.width?.()??null,
            storeReady:ui?.state.worldStorage.ready??null,
            storageStatus:ui?.state.worldStorage.status??null,
            worker:document.querySelector("#fluid-canvas")?.getAttribute("data-wind")??null,
            policy:window.offlinePolicyTrace};
        }).catch(()=>null);
        console.error("OFFLINE_BROWSER_DIAGNOSTICS",JSON.stringify({boot,...diagnostics,pageErrors:errors.slice(0,20)}));
        throw e;
      }
    } finally {await c.close();}
  }
  const entry=(size,lang)=>ORIGIN+"/?size="+size+"&lang="+lang;
  const ready=(p,size)=>p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size,{timeout:45000});
  const world=p=>p.evaluate(()=>window.UI.state.worldStorage.current.id);
  const mark=p=>p.evaluate(()=>[u.species_at(90,87),u.simulation_ticks()]);
  const open=p=>p.locator(".world-manager-button").click();
  async function getBackup(p){
    const d=p.waitForEvent("download");
    await p.locator(".world-backup-export").click();
    const file=await (await d).path();
    const v=JSON.parse(await fs.readFile(file,"utf8"));
    await p.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
    return v;
  }
  async function save(p){
    await p.locator(".world-save").click();
    await p.waitForFunction(()=>UI.state.worldStorage.status==="saved"&&
      !document.querySelector(".world-save")?.disabled);
  }
  try{
    const profile=path.join(scratch,"primary");
    let initial=await withPage(profile,"en",{width:1280,height:800},async p=>{
      const nav=await p.goto(entry(300,"en"));
      assert.equal(nav.status(),200);
      const policy=await nav.headerValue("content-security-policy");
      assert.match(policy,/connect-src 'self'/);
      assert.equal(policy.split(";").map(t=>t.trim()).find(t=>t.startsWith("script-src ")),
        "script-src 'self' 'unsafe-eval'");
      await ready(p,300);
      assert.equal(await p.locator("#ui").getAttribute("data-build-commit"),SHA);
      // No newly added inline script can execute, even though the verified
      // published renderer can build its own local draw commands.
      await p.evaluate(()=>{
        window.offlineInlineOnlyProbe=false;
        const probe=document.createElement("script");
        probe.textContent="window.offlineInlineOnlyProbe=true;";
        document.head.append(probe);probe.remove();
      });
      await p.waitForFunction(()=>window.offlinePolicyTrace.some(q=>q.blocked==="inline"&&
        (q.directive==="script-src-elem"||q.directive==="script-src")));
      assert.equal(await p.evaluate(()=>window.offlineInlineOnlyProbe),false);
      assert.equal(await p.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
      await p.evaluate(()=>UI.pause());
      const id=await world(p);
      assert.equal((await mark(p))[0],0);
      // Use the existing palette and actual screen coordinates, not mock cells.
      await p.locator('[data-species="Stone"]').click();
      const box=await p.locator("#sand-canvas").boundingBox();
      await p.mouse.click(box.x+box.width*90.5/300,box.y+box.height*87.5/300);
      await p.waitForFunction(()=>u.species_at(90,87)===species.Stone);
      if(!await p.locator(".ecology-step").isVisible())await p.locator('[data-species="Data"]').click();
      const before=(await mark(p))[1];
      await p.locator(".ecology-step").click();
      await p.waitForFunction(t=>u.simulation_ticks()===t,before+1);
      await open(p);await save(p);
      const saved=await getBackup(p);
      assert(saved.snapshot.ticks===before+1&&saved.snapshot.cells&&saved.snapshot.heat&&saved.snapshot.random);
      return {id,saved,ticks:before+1,url:p.url()};
    });
    // Close the real browser, then independently start it with the same
    // disk profile. No injected storage or fake response supplies the world.
    await withPage(profile,"en",{width:1280,height:800},async p=>{
      await p.goto(initial.url);await ready(p,300);
      assert.equal(await world(p),initial.id);
      assert.deepEqual(await mark(p),[13,initial.ticks]);
      await open(p);equalWorld(await getBackup(p),initial.saved);
    });
    // Verify portable import into another empty browser profile at the same
    // offline origin, leaving its own original default world in the list.
    await withPage(path.join(scratch,"separate"),"zh-CN",{width:667,height:375},async p=>{
      await p.goto(entry(450,"zh"));await ready(p,450);
      const old=await world(p);assert.equal((await mark(p))[0],0);
      await open(p);
      const moved=p.waitForURL(x=>x.searchParams.has("world")&&x.searchParams.get("world")!==old);
      await p.locator(".world-backup-file").setInputFiles({
        name:"portable-offline-test.json",mimeType:"application/json",
        buffer:Buffer.from(JSON.stringify(initial.saved))
      });
      await moved;await ready(p,300);
      assert.notEqual(await world(p),old);
      assert.deepEqual(await mark(p),[13,initial.ticks]);
      assert(await p.evaluate(id=>UI.state.worldStorage.list.some(w=>w.id===id),old));
      await open(p);equalWorld(await getBackup(p),initial.saved);
      assert.equal(await p.locator(".world-manager-button").count(),1);
    });
    assert.equal(gates.realRemoteResponses,0);
    assert(gates.localResponses>=18&&gates.wasm>=3);
    console.log("OFFLINE_BROWSER",JSON.stringify({...gates,source:SHA,actualPaint:true,actualNativeStep:true,
      exactSameProfileReopen:true,preservedOtherWorld:true,exactPortableImport:true,loopbackOnly:true,
      sourceGrid:300,freshImportGrid:450,physicalDeviceTested:false,worldPrivateTraffic:false,inlineScriptBlocked:true}));
  } finally {await fs.rm(scratch,{recursive:true,force:true});}
}
run().catch(e=>{console.error(e);process.exitCode=1;});
