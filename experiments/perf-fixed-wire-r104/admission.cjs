"use strict";
const assert=require("node:assert/strict"), fs=require("node:fs"), path=require("node:path");
const {createHash}=require("node:crypto"), {once}=require("node:events"), {finished}=require("node:stream/promises");
const {createGunzip,createGzip}=require("node:zlib");
const {createInterface}=require("node:readline"),{createServer}=require("node:http");
const lock=require("./lock.json"), browserHooks=require("./browser.cjs");
const stages=["issue","reply","state","apply"], full=1200, smoke=24;
const archiveArm=key=>{assert(["stock","candidate"].includes(key),"explicit archive arm required");return lock.arms[key];};
const hex=b=>createHash("sha256").update(b).digest("hex");
const canonical=b=>JSON.stringify(b);
const alpha=(a,b)=>a<b?-1:a>b?1:0;
const runFile=(d,k)=>path.join(d,k+".jsonl.gz");
function archive(dir,key){
  const a=archiveArm(key);
  const found=new Map();
  assert(fs.lstatSync(dir).isDirectory(),"dist root is not a real directory");
  const walk=(rel="")=>{
    for(const e of fs.readdirSync(path.join(dir,rel),{withFileTypes:true})){
      const p=rel?rel+"/"+e.name:e.name;
      if(e.isDirectory()){walk(p);continue;}
      assert(e.isFile(),"unexpected archive entry: "+p);
      const b=fs.readFileSync(path.join(dir,p)), v=a.files[p];
      assert(v && b.length===v.size && hex(b)===v.sha256,"unexpected dist bytes: "+p);
      const blob=createHash("sha1").update("blob "+b.length+"\0").update(b).digest("hex");
      if(key==="stock")assert.equal(blob,v.blob);
      found.set(p,b);
    }
  };
  walk();
  assert.equal(found.size,55);
  assert.equal(found.get("build-commit.txt").toString(),a.marker+"\n");
  const inventory=hex([...found.keys()].sort(alpha).map(p=>p+"\0"+a.files[p].sha256+"\n").join(""));
  assert.equal(inventory,a.inventory);
  return found;
}
function leg(family,arm,size,rate){
  assert(["uhd","gtx","cloud"].includes(family) && ["default","legacy","forced"].includes(arm));
  assert(family==="uhd" || arm!=="forced","forced is only a UHD contrast");
  assert([300,450].includes(size)&&[1,5,10].includes(rate));
  if(family==="cloud")assert(size===300&&rate===5,"smoke only; not a workload benchmark");
  const q=new URLSearchParams({size:String(size)});
  if(arm!=="default")q.set("wind",arm==="legacy"?"worker":"worker-packed-clamp");
  return {family,arm,size,rate,query:"?"+q.toString(),limit:family==="cloud"?smoke:full,
    pressure:family==="uhd"&&arm!=="legacy"?"clamp":"legacy"};
}
function checkRoute(spec,origin,navigation,settled){
  const loopback=new URL(origin);
  assert(loopback.protocol==="http:" && loopback.hostname==="127.0.0.1" && loopback.port &&
    loopback.origin===origin,"not the exact ephemeral loopback origin");
  const requested=origin+"/"+spec.query;
  assert.equal(navigation,requested,"initial archive navigation must match exactly");
  const current=new URL(settled);
  assert.equal(current.origin,origin,"world storage changed origin");
  assert.equal(current.pathname,"/","world storage changed path");
  assert.equal(current.hash,"","unexpected world URL fragment");
  const worlds=current.searchParams.getAll("world");
  assert(worlds.length===1&&/^[0-9a-f]{8}-[0-9a-f]{4}-4[0-9a-f]{3}-[89ab][0-9a-f]{3}-[0-9a-f]{12}$/.test(worlds[0]),
    "world storage did not append one valid randomUUID v4");
  // Exact string retains size, omitted/explicit wind, ordering and spelling.
  // Never rewrite the test page or accept an unknown/duplicate parameter.
  assert.equal(settled,requested+"&world="+worlds[0],"unexpected change besides the stored world ID");
  return {origin,navigation,settled};
}
function checkRenderer(family,renderer){
  assert(typeof renderer==="string"&&renderer.length>0,"missing unmasked renderer");
  const software=/swiftshader|llvmpipe|software|warp|basic render/i.test(renderer);
  if(family==="cloud"){
    assert(software,"cloud smoke must be explicitly software/nonqualifying");
    return;
  }
  assert(!software && /\bDirect3D11\b/i.test(renderer),"not target hardware/backend");
  if(family==="uhd")assert(/^ANGLE \(Intel,/i.test(renderer)&&/\bUHD Graphics 630\b/i.test(renderer),"wrong Intel adapter");
  else assert(/^ANGLE \(NVIDIA,/i.test(renderer)&&/\bGTX 1070 Ti\b/i.test(renderer),"wrong NVIDIA adapter");
}
function checkGpu(spec,gpu,main,reply){
  checkRenderer(spec.family,main);
  assert.deepEqual(gpu.renderers,[main],"page/worker adapter disjoint");
  assert.deepEqual(gpu.errors,[]);
  assert.deepEqual(Object.keys(gpu.counts).filter(k=>k!=="other"),[spec.pressure],"fallback/mixed/inactive pressure draw");
  assert(gpu.counts[spec.pressure] > 0);
  assert.deepEqual([...new Set(gpu.source[spec.pressure].map(hex))],[lock.pressure[spec.pressure]],"different active fragment bytes");
  if(gpu.integer!==null){
    assert(Array.isArray(gpu.integer)&&gpu.integer.length<=32);
    for(const v of gpu.integer){
      assert.equal(v.format,"R32UI/RED_INTEGER/UNSIGNED_INT");
      assert(v.rect.length===4&&v.rect.every(Number.isSafeInteger));
      const [x,y,w,h]=v.rect;assert(x>=0&&y>=0&&w>0&&h>0&&x+w<=spec.size&&y+h<=spec.size);
      assert(Number.isSafeInteger(v.offset)&&v.offset>=0&&Number.isSafeInteger(v.rgbaReadsBefore)&&v.rgbaReadsBefore>=0&&v.rgbaReadsBefore<=spec.limit);
      bytes(v.raw,w*h*4);
    }
  }
  assert.equal(gpu.calls.length,spec.limit);
  assert.deepEqual(gpu.calls,reply.map(({rect:[x,y,w,h],wire})=>[x,y,w,h,wire==="rows"?4*y*spec.size:0]),
    "readback/packet geometry mismatch (do not compare padding)");
}
function checkFixture(spec, f){
  assert.equal(f.initial.tick,0);
  assert.deepEqual(f.initial.totals,[648,289]);
  assert.deepEqual(f.initial.animals,[16,4]);
  assert(f.final.animals.every(x=>Number.isSafeInteger(x)&&x>0),"real mites/predators not alive at completion");
  assert.equal(f.final.tick,spec.limit);
  const wanted=Array.from({length:Math.ceil(spec.limit/120)},(_,i)=>i*120);
  assert.deepEqual(f.pulses.map(x=>x.t),wanted,"missing or off-tick native paint");
  for(const s of [f.initial,f.final,...f.pulses.map(p=>p.material)]){
    assert.equal(s.undo,0); assert.equal(s.redo,0);
    assert.deepEqual(s.totals,[648,289],"water/minerals in the closed authored fixture");
  }
  for(const p of f.pulses){
    assert.equal(p.material.tick,p.t);
    assert.equal(p.sites.length,2);
    assert(p.sites.every(([fire,gas])=>Number.isSafeInteger(fire)&&fire>0&&fire<=29&&
      Number.isSafeInteger(gas)&&gas>0&&gas<=13),"actual fire/gas present at both sites");
    if(p.t===0)assert.deepEqual(p.sites,[[29,13],[29,13]],"exact opening brush footprint");
  }
}
function bytes(s,n){
  assert(typeof s==="string", "not raw base64");
  const b=Buffer.from(s,"base64");
  assert(b.length===n && b.toString("base64")===s,"wrong raw byte count/encoding");
  return b;
}
const fields={
  issue:(spec,r)=>({species:spec.size**2,burns:r.source ? 4*(r.source[2]-r.source[0])*(r.source[3]-r.source[1]):0}),
  reply:(spec,r)=>({raw:4*r.rect[2]*r.rect[3]}),
  state:spec=>({cells:4*spec.size**2,heat:2*spec.size**2,births:2*spec.size**2,burns:4*spec.size**2}),
  apply:spec=>({field:4*spec.size**2}),
};
function checkRow(spec,k,r,i,phase){
  assert.equal(r.step,k==="state"?i:i+1,"nonconsecutive "+k);
  if(k!=="state"){
    assert(Number.isSafeInteger(r.generation));
    if(phase.epoch===null)phase.epoch=r.generation;
    assert.equal(r.generation,phase.epoch,"mixed worker generations");
  }
  const bounds=b=>b===null || (Array.isArray(b)&&b.length===4&&b.every(Number.isSafeInteger)&&
    b[0]>=0&&b[1]>=0&&b[0]<b[2]&&b[1]<b[3]&&b[2]<=spec.size&&b[3]<=spec.size);
  if(k==="issue")assert(bounds(r.source)&&bounds(r.cellBox),"bad issued bounds");
  if(k==="reply"||k==="apply"){
    assert(Array.isArray(r.rect)&&r.rect.length===4&&r.rect.every(Number.isSafeInteger));
    const [x,y,w,h]=r.rect;
    assert(x>=0&&y>=0&&w>0&&h>0&&x+w<=spec.size&&y+h<=spec.size);
    if(k==="reply"){
      assert(r.wire==="crop"&&w<spec.size || r.wire==="rows"&&x===0&&w===spec.size);
      for(const alpha of bytes(r.raw,4*w*h).filter((_,p)=>p%4===3))assert(alpha===0||alpha===255,"invalid canonical alpha");
    } else assert.equal(r.at,r.step+1);
  }
  if(k==="state"){
    assert.equal(r.wind,Math.max(0,r.step-2),"different effective lag before the CPU step");
    assert(Array.isArray(r.rng)&&r.rng.length===3&&r.rng.every(Number.isSafeInteger));
    for(const key of ["weather","bank","stats","miteBirth","animalDeath","grassBirth","germination"])assert(Array.isArray(r[key])&&r[key].every(Number.isSafeInteger));
    assert(r.weather.length>0 && r.stats.length>26 && Number.isInteger(r.stats[6]),"incomplete state receipt");
  }
  const raw={};for(const [name,count] of Object.entries(fields[k](spec,r)))raw[name]=bytes(r[name],count);
  return raw;
}
function sink(dir){
  fs.mkdirSync(dir,{recursive:false});
  const streams={};
  for(const k of stages) {
    const gz=createGzip({level:3}), out=fs.createWriteStream(runFile(dir,k),{flags:"wx"});
    gz.pipe(out);
    const done=finished(out);done.catch(()=>{});
    streams[k]={gz,done,out};
  }
  return {
    put(k,r){assert(streams[k],"unknown receipt channel");const s=streams[k];
      return new Promise((resolve,reject)=>s.gz.write(canonical(r)+"\n",e=>e?reject(e):resolve()));},
    async close(){for(const s of Object.values(streams))s.gz.end();await Promise.all(Object.values(streams).map(s=>s.done));},
  };
}
function source(dir,k){
  const input=fs.createReadStream(runFile(dir,k)), unzip=createGunzip();
  input.on("error",error=>unzip.destroy(error));input.pipe(unzip);
  const reader=createInterface({input:unzip,crlfDelay:Infinity});
  return {reader,input,unzip,finish(){reader.close();unzip.destroy();input.destroy();}};
}
function records(spec,k){return spec.limit+(k==="state"?1:k==="apply"?-1:0);}
function metadata(row,raw){return Object.fromEntries(Object.entries(row).filter(([k])=>!Object.hasOwn(raw,k)));}
function order(k,r){
  // Logical dependency, not CDP callback wall-clock order. A solve is issued
  // after the CPU state at k; its byte reply is later used by CPU k+2.
  return k==="state"?[r.step,0]:k==="apply"?[r.at,1]:k==="issue"?[r.step,2]:[r.step,3];
}
function atDiff(a,b) {
  let i=0;while(i<Math.min(a.length,b.length)&&a[i]===b[i])i++;
  const start=Math.max(0,i-8);
  return {offset:i,start,before:a.subarray(start,i+9).toString("hex"),after:b.subarray(start,i+9).toString("hex")};
}
function checkApply(spec, reply, apply, last) {
  assert.equal(apply.step,reply.step);assert.equal(apply.generation,reply.generation);
  assert.deepEqual(apply.rect,reply.rect,"applied rectangle differs from received");
  const [x,y,w,h]=apply.rect, stride=spec.size*4;
  const field=bytes(apply.field,stride*spec.size), delivered=bytes(reply.raw,w*h*4);
  const back=last?Buffer.from(last):null;
  for(let j=0;j<h;j++){
    const i=(y+j)*stride+x*4,b=delivered.subarray(j*w*4,(j+1)*w*4);
    assert(field.subarray(i,i+w*4).equals(b),"worker receipt bytes differ from actual applied rectangle");
    if(back)b.copy(back,i);
  }
  if(back)assert(field.equals(back),"inactive region changed without an application; do not accept padding");
  return field;
}
async function validateOrCompare(dir,other,spec,kind="probe-aa",armA="stock",armB=armA) {
  assert((kind==="cross-build") === (armA!==armB));
  const load=d=>JSON.parse(fs.readFileSync(path.join(d,"manifest.json"),"utf8"));
  const ma=load(dir), mb=other?load(other):null;
  function check(m,key){
    const a=archiveArm(key);
    assert.equal(m.schema,2);assert.equal(m.arm,key);assert.equal(m.source,a.source);
    assert.equal(m.archiveId,a.archiveId);assert.equal(m.inventory,a.inventory);
    assert.deepEqual(m.spec,leg(m.spec.family,m.spec.arm,m.spec.size,m.spec.rate));
    assert.deepEqual(m.warnings,[]);checkRenderer(m.spec.family,m.renderer);checkFixture(m.spec,m.fixture);
    const {origin,navigation,settled}=m.route;assert.deepEqual(m.route,checkRoute(m.spec,origin,navigation,settled));
    assert.deepEqual(m.wire,{issue:spec.limit,reply:spec.limit,state:spec.limit+1,apply:spec.limit-1});
    assert(m.browser&&m.playwright&&m.adapterLabel&&!m.timing,"not a diagnostic admission manifest");
  }
  check(ma,armA);assert.deepEqual(ma.spec,spec);
  const allowDifferentArm=kind==="cross-arm";
  if(mb){
    check(mb,armB);
    for(const k of ["browser","playwright","renderer","adapterLabel"])assert.equal(ma[k],mb[k]);
    for(const key of ["family","size","rate","limit"])assert.equal(ma.spec[key],mb.spec[key]);
    if(!allowDifferentArm)assert.deepEqual(ma.spec,mb.spec);
    assert(ma.gpu||mb.gpu,"active-source/read-format witness absent");
    if(kind==="probe-aa"){
      assert(Boolean(ma.gpu)!==Boolean(mb.gpu),"required GPU probe OFF/ON pair");
      assert(!ma.gpu?.integer&&!mb.gpu?.integer,"separate integer diagnostic required");
    } else {
      assert(ma.gpu&&mb.gpu,"both original solver witnesses required");
      if(kind==="integer-aa")
        assert(ma.spec.family!=="cloud" && ma.gpu.integer===null && Array.isArray(mb.gpu.integer),
          "integer diagnostic requires target device and ordered ordinary-probe / additional-integer-probe pair");
      else assert(ma.gpu.integer===null && mb.gpu.integer===null,"cross-arm requires ordinary RGBA8-only receipts");
    }
  }
  const logsA=[],logsB=[], counters={}, integrity={};
  const phases=[{epoch:null},{epoch:null}];
  let first=null;
  const note=(event,k,row)=>{
    const rank=order(k,row), verdict={...event,channel:k,step:row.step,rank};
    if(!first||rank[0]<first.rank[0]||rank[0]===first.rank[0]&&rank[1]<first.rank[1])first=verdict;
  };
  for(const k of stages){
    const a=source(dir,k), b=other&&source(other,k); let i=0;
    const it=b&&b.reader[Symbol.asyncIterator]();
    const da=createHash("sha256"),db=createHash("sha256");
    const replyA=k==="apply"&&source(dir,"reply"), replyB=k==="apply"&&other&&source(other,"reply");
    const nextA=replyA&&replyA.reader[Symbol.asyncIterator](), nextB=replyB&&replyB.reader[Symbol.asyncIterator]();
    let lastA=null,lastB=null;
    try{
      for await (const la of a.reader){
        da.update(la).update("\n");
        const ra=JSON.parse(la), rawa=checkRow(spec,k,ra,i,phases[0]);
        if(k==="reply")logsA.push({rect:ra.rect,wire:ra.wire});
        if(nextA){const ar=await nextA.next();assert(!ar.done);lastA=checkApply(spec,JSON.parse(ar.value),ra,lastA);}
        if(it){
          const next=await it.next();
          assert(!next.done,"other trace ends prematurely: "+k);db.update(next.value).update("\n");
          const rb=JSON.parse(next.value), rawb=checkRow(spec,k,rb,i,phases[1]);
          if(k==="reply")logsB.push({rect:rb.rect,wire:rb.wire});
          if(nextB){const br=await nextB.next();assert(!br.done);lastB=checkApply(spec,JSON.parse(br.value),rb,lastB);}
          const ta=metadata(ra,rawa),tb=metadata(rb,rawb);
          if(canonical(ta)!==canonical(tb))note({field:"metadata",left:ta,right:tb},k,ra);
          for(const name of Object.keys(rawa))if(!rawa[name].equals(rawb[name]))
            note({field:name,detail:atDiff(rawa[name],rawb[name])},k,ra);
        }
        i++;
      }
      if(it)assert((await it.next()).done,"extra other trace rows: "+k);
      assert.equal(i,records(spec,k),"incomplete "+k);
      integrity[k]={a:da.digest("hex"),b:it?db.digest("hex"):null};
      counters[k]=i;
    }finally{a.finish();b?.finish();if(replyA)replyA.finish();if(replyB)replyB.finish();}
  }
  if(ma.gpu)checkGpu(ma.spec,ma.gpu,ma.renderer,logsA);
  if(mb?.gpu)checkGpu(mb.spec,mb.gpu,mb.renderer,logsB);
  if(kind==="cross-build")assert(ma.gpu&&mb?.gpu,"paired draw-source receipts required");
  return {kind: spec.family==="cloud"?"CLOUD_SOFTWARE_NONQUALIFYING":"PHYSICAL_FIXED_STEPS_NOT_TIMED",
    mode:!mb?"single":kind, equal:mb ? !first : null,
    integer:kind==="integer-aa"?{
      samples:mb.gpu.integer.length, comparable:!first&&mb.gpu.integer.length>0,
      status:first?"CANONICAL_PATH_PERTURBED":mb.gpu.integer.length?"OBSERVED_ONLY_NOT_EQUIVALENT_TO_WIND":"NO_NATIVE_R32UI_READS_NOT_REPRODUCED"
    }:null,
    sources:[ma.source,mb?.source??null],archives:[ma.archiveId,mb?.archiveId??null],counters,integrity,firstDifference:first,timing:false,qualifiesTPS:false};
}
async function capture(dist,out,spec,probe,key,adapterLabel) {
  const a=archiveArm(key);
  assert(adapterLabel && /^[A-Za-z0-9_.:-]{1,140}$/.test(adapterLabel),"use a non-identifying machine/driver label");
  assert(["off","on","integer"].includes(probe));
  assert(probe!=="integer"||spec.family!=="cloud","no integer diagnostic on cloud smoke");
  const archiveFiles=archive(dist,key);
  const mime={html:"text/html",js:"text/javascript",wasm:"application/wasm",json:"application/json",css:"text/css",txt:"text/plain",
    svg:"image/svg+xml",png:"image/png",ico:"image/x-icon",ttf:"font/ttf",otf:"font/otf"};
  const server=createServer((req,res)=>{
    try{
      const name=decodeURIComponent(new URL(req.url,"http://localhost").pathname).slice(1)||"index.html";
      if(req.method!=="GET"||!archiveFiles.has(name)){res.writeHead(404).end();return;}
      const type=mime[name.split(".").at(-1)]??"application/octet-stream";
      res.writeHead(200,{"Content-Type":type,"Cache-Control":"no-store"});res.end(archiveFiles.get(name));
    }catch{res.writeHead(400).end();}
  });
  server.listen(0,"127.0.0.1");await once(server,"listening");
  const origin="http://127.0.0.1:"+server.address().port, cloud=spec.family==="cloud";
  let browser, receipt, closed=false;
  try{
    const {chromium}=require("playwright");
    const guardProxy=["--proxy-server=127.0.0.1:9","--proxy-bypass-list=127.0.0.1"];
    browser=await chromium.launch(cloud ? {headless:true,args:[...guardProxy,"--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]}:
      {headless:false,channel:"msedge",args:guardProxy});
    const context=await browser.newContext({serviceWorkers:"block",viewport:{width:1280,height:800},locale:"en-US"});
    await context.route("**/*",r=>new URL(r.request().url()).origin===origin&&["GET","HEAD"].includes(r.request().method())?r.continue():r.abort());
    const page=await context.newPage(), warnings=[], wire={issue:0,reply:0,state:0,apply:0};
    page.on("console",m=>{if(/retrying wind readback|falling back to main-thread wind|using (?:original packed pressure|scalar pressure|pressure quads|aligned pressure tiles|full-grid wind solver|separate wind passes)|packing pressure inputs separately|context lost|game initialization failed/i.test(m.text()))warnings.push(m.text());});
    page.on("pageerror",e=>warnings.push("pageerror: "+e.message));
    page.on("crash",()=>warnings.push("page crash"));
    receipt=sink(out);
    await page.exposeFunction("__admissionShip",(k,data)=>{
      assert(Object.hasOwn(wire,k));wire[k]++;return receipt.put(k,data);
    });
    await page.addInitScript(browserHooks.init,{speed:spec.rate,workerURL:origin+"/"+lock.worker});
    const navigation=await page.goto(origin+"/"+spec.query,{waitUntil:"domcontentloaded"});
    assert(navigation?.ok()&&!navigation.request().redirectedFrom(),"exact archived page navigation failed or redirected");
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u?.width()===n,spec.size,{timeout:45000});
    const route=checkRoute(spec,origin,navigation.request().url(),page.url());
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),a.source);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    const info=await page.evaluate(()=>{
      UI.pause();
      const c=document.querySelector("#sand-canvas"), gl=c.getContext("webgl")||c.getContext("webgl2")||c.getContext("experimental-webgl");
      const ext=gl?.getExtension("WEBGL_debug_renderer_info");
      return {renderer:ext?gl.getParameter(ext.UNMASKED_RENDERER_WEBGL):null,
        rate:UI.state.simulationSpeed,visible:!document.hidden,memory:Boolean(window.__admission.memory)};
    });
    checkRenderer(spec.family,info.renderer);assert.equal(info.rate,spec.rate);assert(info.visible && info.memory);
    const ws=page.workers().filter(w=>w.url()===origin+"/"+lock.worker);
    assert.equal(ws.length,1,"exact original worker missing");
    if(probe!=="off")await ws[0].evaluate(browserHooks.installGpu,{r32:probe==="integer"});
    await page.evaluate(n=>window.__admission.consume(window.u,n),spec.limit);
    await page.waitForFunction(n=>{
      const t=window.__admission;
      return t.errors.length || (t.final && t.replied===n && t.pending===0);
    },spec.limit,{timeout:cloud?90000:720000});
    const done=await page.evaluate(()=>{
      const t=window.__admission;
      return {fixture:{initial:t.initial,pulses:t.pulses,final:t.final},errors:t.errors,
        ticks:u.simulation_ticks(),hidden:document.hidden,paused:Boolean(window.paused)};
    });
    assert.deepEqual(done.errors,[]);assert.deepEqual(warnings,[]);
    assert.equal(done.ticks,spec.limit);assert(!done.hidden && done.paused);
    const gpu=probe!=="off"?await ws[0].evaluate(()=>self.__admissionGPU()):null;
    await receipt.close();closed=true;
    const manifest={schema:2,spec,arm:key,source:a.source,archiveId:a.archiveId,inventory:a.inventory,
      adapterLabel,renderer:info.renderer,
      browser:browser.version(),playwright:require("playwright/package.json").version,fixture:done.fixture,route,warnings,wire,gpu,timing:false};
    fs.writeFileSync(path.join(out,"manifest.json"),JSON.stringify(manifest,null,2)+"\n",{flag:"wx"});
    return await validateOrCompare(out,null,spec,"probe-aa",key);
  }finally{
    try{if(browser)await browser.close();}finally{
      try{if(receipt&&!closed)await receipt.close();}finally{await new Promise(resolve=>server.close(resolve));}
    }
  }
}
async function selfTest(){
  const u=leg("uhd","default",450,10), g=leg("gtx","default",450,10), c=leg("cloud","default",300,5);
  const q=x=>new URL(x.query,"http://unused.invalid").searchParams;
  for(const s of [u,g,c])assert(!q(s).has("wind"));
  assert.equal(q(leg("uhd","legacy",450,10)).get("wind"),"worker");
  assert.equal(q(leg("uhd","forced",450,10)).get("wind"),"worker-packed-clamp");
  assert.notEqual(new URL("?size=450&wind=","http://unused.invalid").search,u.query);
  assert.throws(()=>leg("gtx","forced",450,10));
  const origin="http://127.0.0.1:31337", id="2d43dfab-e61b-4b9d-a8fa-00a4314ace0a";
  const navigation=origin+"/"+c.query, settled=navigation+"&world="+id;
  assert.deepEqual(checkRoute(c,origin,navigation,settled),{origin,navigation,settled});
  for(const bad of [navigation,settled+"&world="+id,settled+"&size=300",settled+"&wind=",settled+"&wind=worker",
    settled+"&anything=1",settled+"#bad",settled.replace("/?","/other?"),settled.replace(":31337",":31338"),
    settled.replace("size=300","size=450"),settled.replace("world="+id,"world="),
    settled.replace("-4b9d","-1b9d"),settled.replace("-a8fa","-f8fa"),settled.replace("w"+"orld=","%77orld=")])
    assert.throws(()=>checkRoute(c,origin,navigation,bad));
  assert.throws(()=>checkRoute(c,origin,navigation+"&wind=",settled));
  for(const arm of ["legacy","forced"]){
    const spec=leg("uhd",arm,450,10), url=origin+"/"+spec.query;
    checkRoute(spec,origin,url,url+"&world="+id);
    assert.throws(()=>checkRoute(spec,origin,url,url.replace(/&wind=[^&]+/,"")+"&world="+id));
    assert.throws(()=>checkRoute(spec,origin,url,url+"&world="+id+"&wind=worker"));
  }
  const software="ANGLE (Google, Vulkan SwiftShader Device (Subzero), SwiftShader driver)";
  assert.throws(()=>checkRenderer("uhd",software));
  const intel="ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)";
  checkRenderer("uhd",intel);assert.throws(()=>checkRenderer("cloud",intel));
  for(const a of Object.values(lock.arms)){
    assert.equal(a.files[lock.worker].sha256,"f17aa948590fac127a9517d51dbeba54c23a91ffd528463bc9cbd31aa3af5f41");
    assert.equal(a.files[lock.shader].sha256,"8ad2631fccd8a4f3fbc66ec6f05ad4b10ab2179636cbc98069268bba88cca637");
    assert.equal(Object.keys(a.files).length,55);
  }
  assert.throws(()=>archiveArm("any"));
  assert.throws(()=>bytes("AAAAAAAA",7));
  assert.deepEqual(atDiff(Buffer.from("abc"),Buffer.from("axc")),{offset:1,start:0,before:"616263",after:"617863"});
  const f=(tick)=>({tick,totals:[648,289],animals:[16,4],undo:0,redo:0});
  checkFixture(c,{initial:f(0),pulses:[{t:0,sites:[[29,13],[29,13]],material:f(0)}],final:f(c.limit)});
  assert.throws(()=>checkFixture(c,{initial:f(0),pulses:[],final:f(c.limit)}));
  const synthetic={...c,limit:3}, phase={epoch:null}, generation=2, blob=n=>Buffer.alloc(n).toString("base64");
  const issue={step:1,generation,source:[2,3,4,6],cellBox:[0,0,300,300],species:blob(90000),burns:blob(24)};
  const reply={step:1,generation,rect:[2,3,2,3],wire:"crop",raw:blob(24)};
  const state={step:0,wind:0,cells:blob(360000),heat:blob(180000),births:blob(180000),burns:blob(360000),rng:[16,0,0],weather:[0],bank:[],stats:Array(31).fill(0),miteBirth:[],animalDeath:[],grassBirth:[],germination:[]};
  const apply={step:1,generation,at:2,rect:reply.rect,field:blob(360000)};
  for(const [i,k,row] of [[0,"issue",issue],[0,"reply",reply],[0,"state",state],[0,"apply",apply]])checkRow(synthetic,k,row,i,phase);
  assert.throws(()=>checkRow(synthetic,"reply",{...reply,step:2},0,phase));
  assert.throws(()=>checkRow(synthetic,"reply",{...reply,generation:3},0,phase));
  assert.throws(()=>checkRow(synthetic,"apply",{...apply,at:1},0,phase));
  assert.throws(()=>checkRow(synthetic,"state",{...state,wind:1},0,phase));
  assert.throws(()=>checkRow(synthetic,"issue",{...issue,source:[0,0,301,2]},0,phase));
  const invalid=Buffer.from(reply.raw,"base64");invalid[3]=127;
  assert.throws(()=>checkRow(synthetic,"reply",{...reply,raw:invalid.toString("base64")},0,phase));
  const prior=checkApply(synthetic,reply,apply,null);
  checkApply(synthetic,reply,apply,prior);
  const wrongApply=Buffer.from(prior);wrongApply[0]=1;
  assert.throws(()=>checkApply(synthetic,reply,{...apply,field:wrongApply.toString("base64")},prior));
  const wrongDelivered=Buffer.from(reply.raw,"base64");wrongDelivered[0]=1;
  assert.throws(()=>checkApply(synthetic,{...reply,raw:wrongDelivered.toString("base64")},apply,prior));
  assert.deepEqual(order("reply",reply),[1,3]);
  assert.deepEqual(order("apply",apply),[2,1]);
  return {scope:"PURE_SYNTHETIC_PARSER_ONLY",passed:true,timing:false,qualifiesTPS:false};
}
async function main([cmd,...args]){
  if(cmd==="self-test"&&!args.length)return await selfTest();
  if(cmd==="archive"&&args.length===2){
    const [root,key]=args,a=archiveArm(key);
    return {files:archive(path.join(root,a.folder),key).size,key,archiveId:a.archiveId,source:a.source,inventory:a.inventory};
  }
  if(cmd==="plan"&&args.length===3){
    const [a,n,s]=args;return (a==="uhd"?["default","legacy","forced"]:["default","legacy"]).map(arm=>leg(a,arm,+n,+s));
  }
  if(["capture","capture-probe","capture-r32-observe"].includes(cmd)&&args.length===9&&args[8]==="fixed-steps-not-timing"){
    const [root,key,dir,family,arm,size,rate,adapterLabel]=args;
    return capture(path.join(root,archiveArm(key).folder),dir,leg(family,arm,+size,+rate),
      cmd==="capture"?"off":cmd==="capture-probe"?"on":"integer",key,adapterLabel);
  }
  if(["compare-aa","compare-arms","compare-r32-aa"].includes(cmd)&&args.length===3){
    const [key,a,b]=args;
    const spec=JSON.parse(fs.readFileSync(path.join(a,"manifest.json"),"utf8")).spec;
    const r=await validateOrCompare(a,b,spec,cmd==="compare-arms"?"cross-arm":cmd==="compare-r32-aa"?"integer-aa":"probe-aa",key);
    if(!r.equal)process.exitCode=3;
    return r;
  }
  if(cmd==="compare-builds"&&args.length===4){
    const [so,sp,co,cp]=args;
    const spec=JSON.parse(fs.readFileSync(path.join(so,"manifest.json"),"utf8")).spec;
    const s=await validateOrCompare(so,sp,spec,"probe-aa","stock");
    const c=await validateOrCompare(co,cp,spec,"probe-aa","candidate");
    if(!s.equal||!c.equal){process.exitCode=3;return {stage:"probe non-perturbation gate",stock:s,candidate:c};}
    const cross=await validateOrCompare(sp,cp,spec,"cross-build","stock","candidate");
    if(!cross.equal)process.exitCode=3;
    return {stage:"exact fixed-step not timing",stock:s,candidate:c,cross};
  }
  throw Error("See README: no implicit browser or physical run.");
}
if(require.main===module)main(process.argv.slice(2)).then(r=>console.log(JSON.stringify(r,null,2)))
  .catch(e=>{console.error(e.stack||e);process.exitCode=1;});
module.exports={archive,leg,checkRow,checkRenderer,checkGpu,checkFixture,validateOrCompare};
