/* Isolated v264 production-path/fixture preflight. No game edits, timings,
 * power changes, alternate presentation, live site or CI build. Node >=18.
 *   node tests/v264-path-preflight.cjs self-test
 *   node tests/v264-path-preflight.cjs archive <extracted-exact-dist>
 *   node tests/v264-path-preflight.cjs plan <uhd|gtx> <300|450> <1|5|10>
 * AFTER hardware reservation clears (headed Edge, installed Playwright):
 *   node tests/v264-path-preflight.cjs preflight <dist-dir> uhd default 450 10 > A.json
 *   node tests/v264-path-preflight.cjs preflight <dist-dir> uhd legacy 450 10 > B.json
 *   node tests/v264-path-preflight.cjs preflight <dist-dir> uhd forced 450 10 > C.json
 *   node tests/v264-path-preflight.cjs compare A.json B.json C.json
 * GTX: default/legacy only; compare A.json B.json. Always fresh browser.
 *   node tests/v264-path-preflight.cjs audit-profile <raw-profile.json> <historical-driver.cjs>
 * Audit checks the supplied ORIGINAL historical driver hash + native report
 * invariants, not that this driver ran nor that a speed/pass is certified.
 * Take separate exact-state replay and uninstrumented performance samples;
 * never use this diagnostic browser to measure. See protocol at a2837081.
 */
"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs"),path=require("node:path");
const {createHash}=require("node:crypto");
const SOURCE="f37829912585c0b737ce0f62fd0c9e63bdd4b584",DIST="ed38f6b8999ea39a64497506be145d1908e4fc86";
const INVENTORY="d602b3c14d67fc52e14f9c7f0c7ada49c41f82f6b49fab0dc331a02a0c8d640c";
const HIST="5c649406608163663a36ae27aaff0f06f65b3f80aff6ec392b97caa95b27ae1e";
const ORIGIN="https://sandspiel.invalid"; // origin placeholder for pure URL tests; preflight uses loopback
// Exact original full fragment source (including GLSL prologue) from the
// pinned 381.b770... bundle. Compare it to the source of the actual draw.
const SHADERS={clamp:"5e6de28570006438b5ed4c1080e78e3739411ec00f0746845dfd6b323957aa47",
  legacy:"1e58a0e7c82d72c587387233e089e4c3c53e233da2fdf6e24197013bd1cb399d"};
const WORKER="774.c2a368aaa01ea58c326c.js";
const ARMS=Object.freeze({default:null,legacy:"worker",forced:"worker-packed-clamp"});
const LIMIT=241, RECIPE="v264-reconstructed-fire-488-9-v1";
const hex=b=>createHash("sha256").update(b).digest("hex");
function leg(adapter,arm,size,speed){
  assert(["uhd","gtx"].includes(adapter)&&Object.hasOwn(ARMS,arm),"unknown adapter/arm");
  assert(adapter==="uhd"||arm!=="forced","no forced GTX calibration in protocol");
  assert([300,450].includes(size)&&[1,5,10].includes(speed),"invalid size/speed");
  const u=new URL("/",ORIGIN);
  u.searchParams.set("size",String(size));
  if(ARMS[arm]!==null)u.searchParams.set("wind",ARMS[arm]);
  return {schema:1,source:SOURCE,dist:DIST,inventory:INVENTORY,recipe:RECIPE,adapter,arm,size,speed,
    query:u.search,expected:arm==="forced"||(arm==="default"&&adapter==="uhd")?"clamp":"legacy"};
}
function archive(dir){
  // Read once; refuse extra/missing files, symlinks and mixed archives.
  const files=new Map();
  function walk(rel){
    for(const ent of fs.readdirSync(path.join(dir,rel),{withFileTypes:true})){
      const p=rel?rel+"/"+ent.name:ent.name;
      if(ent.isDirectory())walk(p);
      else {assert(ent.isFile(),"non-regular entry: "+p); files.set(p,fs.readFileSync(path.join(dir,p)));}
    }
  }
  walk("");
  assert.equal(files.size,55,"expected only full v264 dist");
  assert.equal(files.get("build-commit.txt")?.toString().trim(),SOURCE);
  const h=createHash("sha256");
  for(const p of [...files.keys()].sort()){
    const body=files.get(p),blob=createHash("sha1").update("blob "+body.length+"\0").update(body).digest("hex");
    h.update(p+"\0"+blob+"\n");
  }
  assert.equal(h.digest("hex"),INVENTORY,"dist file bytes or names differ");
  return files;
}
function gpu(name,id){
  assert(typeof name==="string" && /^ANGLE \(/i.test(name) && /\bDirect3D11\b/i.test(name) &&
    !/swiftshader|llvmpipe|software|warp|basic render/i.test(name),"no supported ANGLE D3D11 evidence: "+name);
  assert(id==="uhd"?/^ANGLE \(Intel,/i.test(name)&&/\bUHD Graphics 630\b/i.test(name):
    /^ANGLE \(NVIDIA,/i.test(name)&&/\bGTX 1070 Ti\b/i.test(name),"wrong adapter: "+name);
}
// Serialized to the solver worker. Only observe AFTER actual native draws.
// No substitute programs, readPixels, flush, query objects, or algorithm changes.
function installDrawProbe(){
  const p=WebGL2RenderingContext.prototype,original=p.drawElements,known=new WeakMap(),contexts=new Set();
  const counts={},sources={},problems=[],errs=new Set();
  const out={counts,sources,problems,renderers:[],contexts:0};
  p.drawElements=function(...args){
    const result=original.apply(this,args);
    try{
      if(this.isContextLost())throw Error("worker context lost");
      if(!contexts.has(this)){
        contexts.add(this);out.contexts=contexts.size;
        const ext=this.getExtension("WEBGL_debug_renderer_info");
        out.renderers.push(ext?this.getParameter(ext.UNMASKED_RENDERER_WEBGL):null);
      }
      const prog=this.getParameter(this.CURRENT_PROGRAM);
      if(!prog)throw Error("draw without program");
      let tag=known.get(prog);
      if(tag===undefined){
        const shaders=this.getAttachedShaders(prog);
        if(!shaders)throw Error("no attached shaders");
        const fragments=shaders.filter(s=>this.getShaderParameter(s,this.SHADER_TYPE)===this.FRAGMENT_SHADER);
        if(fragments.length!==1)throw Error("fragment shader count");
        const src=this.getShaderSource(fragments[0]);
        if(!src)throw Error("missing fragment source");
        const s=src.replace(/\/\*[\s\S]*?\*\/|\/\/[^\n]*/g,"").replace(/\s+/g,"");
        if(s.includes("uniformsampler2DuPressure;")&&s.includes("uniformsampler2DuDivergence;")){
          const packed=["vec4q=texelFetch(uPressure,c,0);","vec4divergence=texelFetch(uDivergence,c,0);",
            "result=(L+R+B+T-divergence)*0.25;"].every(x=>s.includes(x));
          tag=packed&&s.includes("ivec2packedClampLo=max(c-1,ivec2(0));")&&s.includes("ivec2packedClampHi=min(c+1,last);")?"clamp":
            packed&&s.includes("vec2l=c.x==0?q.xz:texelFetch(")&&s.includes("vec2r=c.x==last.x?q.yw:texelFetch(")?"legacy":
            "other-pressure"; // scalar, unknown, or unrecognized partial fallback
        }else if(s.includes("uniformsampler2DuBlock;")&&s.includes("uniformsampler2DuDivergence;"))tag="shifted";
        else tag="other";
        if(tag!=="other"){(sources[tag]??=[]).push(src);}
        known.set(prog,tag);
      }
      counts[tag]=(counts[tag]||0)+1;
    }catch(e){if(!errs.has(e.message)){errs.add(e.message);problems.push(e.message);}}
    return result;
  };
  self.__v264draw=()=>{p.drawElements=original;return out;};
}
function checkPath(spec,pageRenderer,draw,warnings){
  gpu(pageRenderer,spec.adapter);
  assert.equal(draw.contexts,1); assert.equal(draw.renderers.length,1);
  gpu(draw.renderers[0],spec.adapter);
  assert.equal(draw.renderers[0],pageRenderer,"page/solver renderer or driver differs");
  assert.deepEqual(draw.problems,[]);assert.deepEqual(warnings,[],"fallback/retry/loss/error");
  const labels=Object.keys(draw.counts).filter(k=>k!=="other");
  assert.deepEqual(labels,[spec.expected],"wrong, fallback, mixed or never drawn pressure program");
  assert(Number.isSafeInteger(draw.counts[spec.expected])&&draw.counts[spec.expected]>0);
  const variants=[...new Set(draw.sources[spec.expected].map(hex))];
  assert.equal(variants.length,1,"inconsistent fragment program");
  return {renderer:draw.renderers[0],draws:draw.counts,fragmentSHA256:variants[0],warnings};
}
function fixture(){
  // Browser only. The brush coordinates come from tests/fast-forward.cjs and
  // tests/live-wind-replay.cjs; independently count actual WASM state.
  const U=window.u,S=window.species,n=U.width(),seen=[];
  window.stopboot=true;window.UI.pause();U.reset();U.restore_simulation_ticks(0);
  U.restore_simulation_random_state(16,0,0);U.flush_undos();U.push_undo();
  const before=U.undo_depth();const key=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
  document.dispatchEvent(key);
  if(before!==1||!key.defaultPrevented||U.undo_depth()!==0||U.redo_depth()!==1)throw Error("undo not applied");
  U.flush_undos();
  for(let x=10;x<100;x+=5)U.paint(x,90,6,S.Water);
  U.paint(140,80,3,S.Seed);U.paint(150,120,4,S.Sand);
  function snap(){const c=Array.from(U.ecology_stats());
    return {tick:U.simulation_ticks(),counts:c,rng:Array.from(U.simulation_random_state()),
      undo:U.undo_depth(),redo:U.redo_depth(),hidden:document.hidden};}
  const initial=snap(),orig=U.tick;
  U.tick=function(){
    const t=U.simulation_ticks();
    if(t%120===0){
      const zone=()=>[18,n-18].map(x=>{
        const cy=Math.floor(n*.65);
        const count=(y,d,id)=>{let k=0;for(let dx=-d;dx<=d;dx++)for(let dy=-d;dy<=d;dy++){
          if(dx*dx+dy*dy<=d*d&&U.species_at(x+dx,y+dy)===id)k++;
        }return k;};
        return [count(cy,3,S.Fire),count(cy+7,2,S.Gas)];
      });
      const before=snap(),sitesBefore=zone();
      for(const x of [18,n-18]){U.paint(x,Math.floor(n*.65),6,S.Fire);U.paint(x,Math.floor(n*.65)+7,4,S.Gas);}
      seen.push({t,before,after:snap(),sitesBefore,sitesAfter:zone()});
    }
    orig.call(U);
    if(U.simulation_ticks()===241){ // fixed real-tick stop; never entered by throughput driver
      U.tick=orig;window.UI.pause();window.__v264fixture={initial,pulses:seen,final:snap()};
    }
  };
  window.UI.play();
}
function checkFixture(e){
  const at=(s,t)=>{
    assert.equal(s.tick,t);assert.equal(s.hidden,false,"background sample");
    assert.equal(s.undo,0);assert.equal(s.redo,0);assert.equal(s.counts[25],488,"water");
    assert.equal(s.counts[26],9,"minerals");assert(Number.isInteger(s.counts[6])&&s.counts[6]>=0);
    assert(Array.isArray(s.rng)&&s.rng.length===3&&s.rng.every(Number.isSafeInteger),"missing RNG");
  };
  at(e.initial,0);assert.equal(e.initial.counts[6],0);
  assert.deepEqual(e.pulses.map(p=>p.t),[0,120,240],"missing/duplicate/off-tick fire input");
  for(const p of e.pulses){at(p.before,p.t);at(p.after,p.t);
    assert(p.after.counts[6]>0&&p.after.counts[6]>=p.before.counts[6],"fire not established");
    for(const [fire,gas] of p.sitesBefore)assert(Number.isInteger(fire)&&fire>=0&&fire<=29&&Number.isInteger(gas)&&gas>=0&&gas<=13);
    assert.equal(p.sitesBefore.length,2);assert.equal(p.sitesAfter.length,2);
    assert(p.after.counts[6]>=p.sitesAfter[0][0]+p.sitesAfter[1][0],"impossible local fire census");
    for(const [fire,gas] of p.sitesAfter)assert(Number.isInteger(fire)&&fire>0&&fire<=29&&Number.isInteger(gas)&&gas>0&&gas<=13,"local fire/gas absent");
    if(p.t===0){assert.deepEqual(p.sitesBefore,[[0,0],[0,0]]);assert.deepEqual(p.sitesAfter,[[29,13],[29,13]]);}
  }
  at(e.final,LIMIT);assert(e.final.counts[6]>0,"no final fire");
}
function auditProfile(r,driver){
  assert.equal(hex(driver),HIST,"historical driver bytes unavailable or differ");
  return checkProfile(r);
}
function checkProfile(r){
  assert.equal(r.buildCommit,SOURCE);assert.equal(r.wind,"worker");
  assert([1,5,10].includes(r.speed)&&[300,450].includes(r.size)&&[60,900].includes(r.seconds));
  assert.deepEqual(r.scenes.map(s=>s.phase),["warmup","start","middle","end"]);
  const [w,a,b,z]=r.scenes;
  for(const s of r.scenes){
    assert.equal(s.counts[25],488);assert.equal(s.counts[26],9);assert.equal(s.memory.undoDepth,0);
    assert(Number.isSafeInteger(s.ticks)&&Number.isFinite(s.now));
  }
  for(const s of [a,b,z])assert(Number.isSafeInteger(s.counts[6])&&s.counts[6]>0,"sampled scene has no active fire");
  assert(a.now-w.now>=14990&&b.now>a.now&&z.now>b.now&&a.ticks>w.ticks&&b.ticks>a.ticks&&z.ticks>b.ticks);
  assert(r.elapsedMs>=r.seconds*1000&&Math.abs(z.now-a.now-r.elapsedMs)<50);
  assert.equal(r.ticks,z.ticks-a.ticks);
  assert(Math.abs(r.tps-r.ticks*1000/r.elapsedMs)<0.00001);
  assert(r.workerRoundTrip.count>0&&r.submissionGaps.count>0&&r.submittedFps>0);
  assert.equal(r.minutes.length,r.seconds/60);
  assert.equal(r.minutes.reduce((v,m)=>v+m.ticks,0),r.ticks);
  assert(r.minutes.every(m=>Number.isSafeInteger(m.ticks)&&m.ticks>0&&m.elapsedMs>0&&
    Math.abs(m.tps-m.ticks*1000/m.elapsedMs)<0.00001));
  return {scope:"native profile invariants only; NOT a hardware, parity, or throughput certificate",minutes:r.minutes.length};
}

async function preflight(dir,spec){
  const files=archive(dir),http=require("node:http");
  const types={html:"text/html",js:"text/javascript",wasm:"application/wasm",json:"application/json",
    css:"text/css",txt:"text/plain",png:"image/png",svg:"image/svg+xml",ttf:"font/ttf",otf:"font/otf",ico:"image/x-icon"};
  // An ephemeral loopback server also serves dedicated-worker imports, which
  // aren't reliably intercepted by a top-level page.route on every browser.
  const server=http.createServer((req,res)=>{
    try {
      const u=new URL(req.url,"http://localhost");
      const key=decodeURIComponent(u.pathname).slice(1)||"index.html";
      if(req.method!=="GET"||!files.has(key)){res.writeHead(404).end();return;}
      res.writeHead(200,{"Content-Type":types[key.split(".").at(-1)]||"application/octet-stream",
        "Cache-Control":"no-store"});res.end(files.get(key));
    }catch{res.writeHead(400).end();}
  });
  await new Promise((ok,no)=>{server.once("error",no);server.listen(0,"127.0.0.1",ok);});
  const origin="http://127.0.0.1:"+server.address().port;
  let browser;
  try{
    const {chromium}=require("playwright"); // not needed for archive/plan/self-test/audit
    browser=await chromium.launch({channel:"msedge",headless:false,
      args:["--proxy-server=127.0.0.1:9","--proxy-bypass-list=127.0.0.1"]});
    const context=await browser.newContext({serviceWorkers:"block",viewport:{width:1280,height:800},locale:"en-US"});
    await context.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
    const warnings=[];
    context.on("console",m=>{if(/retrying wind readback|falling back to main-thread wind|using (?:original packed pressure|scalar pressure|pressure quads|aligned pressure tiles|full-grid wind solver|separate wind passes)|packing pressure inputs separately|context lost/i.test(m.text()))warnings.push(m.text());});
    const page=await context.newPage();
    page.on("pageerror",e=>warnings.push("pageerror: "+e.message));
    page.on("crash",()=>warnings.push("page crash"));
    await page.addInitScript(rate=>{
      window.stopboot=true;localStorage.setItem("sandspiel-simulation-speed",String(rate));
      localStorage.setItem("sandspiel-language","en");
    },spec.speed);
    await page.goto(origin+"/"+spec.query,{waitUntil:"domcontentloaded"});
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u?.width()===n,spec.size);
    assert.equal(new URL(page.url()).search,spec.query);
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),SOURCE);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    const [pageRenderer,rate,visible]=await page.evaluate(()=>{
      window.stopboot=true;window.UI.pause();
      const canvas=document.querySelector("#sand-canvas");
      const gl=canvas.getContext("webgl")||canvas.getContext("webgl2")||canvas.getContext("experimental-webgl");
      const ext=gl?.getExtension("WEBGL_debug_renderer_info");
      return [ext&&gl.getParameter(ext.UNMASKED_RENDERER_WEBGL),UI.state.simulationSpeed,!document.hidden];
    });
    assert.equal(rate,spec.speed);assert(visible);gpu(pageRenderer,spec.adapter);
    const ws=page.workers().filter(w=>w.url()===origin+"/"+WORKER);
    assert.equal(ws.length,1,"v264 solver worker missing or ambiguous");
    const worker=ws[0];
    await worker.evaluate(installDrawProbe);
    await page.evaluate(fixture);
    await page.waitForFunction(()=>!!window.__v264fixture,undefined,{timeout:120000});
    const evidence=await page.evaluate(()=>window.__v264fixture);
    const draw=await worker.evaluate(()=>self.__v264draw());
    const pathEvidence=checkPath(spec,pageRenderer,draw,warnings);
    assert.equal(pathEvidence.fragmentSHA256,SHADERS[spec.expected],"unexpected full source on materialized draw");
    checkFixture(evidence);
    return {kind:"diagnostic-only",spec,browser:browser.version(),playwright:require("playwright/package.json").version,pageRenderer,pathEvidence,fixture:evidence,
      fixtureSHA256:hex(JSON.stringify(evidence)),historicalDriverMatched:false};
  }finally{try{if(browser)await browser.close();}finally{await new Promise(resolve=>server.close(resolve));}}
}
function compare(rows){
  assert(rows.length>0);
  const {size,speed,adapter}=rows[0].spec;
  const expected=adapter==="uhd"?["default","legacy","forced"]:["default","legacy"];
  assert.deepEqual(rows.map(r=>r.spec.arm).sort(),expected.sort(),"one preflight per required arm");
  for(const r of rows){
    const s=leg(adapter,r.spec.arm,size,speed);
    assert.deepEqual(r.spec,s);assert.equal(r.kind,"diagnostic-only");
    assert(r.browser&&r.playwright);assert.equal(r.browser,rows[0].browser);assert.equal(r.playwright,rows[0].playwright);
    assert.equal(r.pageRenderer,rows[0].pageRenderer);assert.equal(r.pathEvidence.renderer,r.pageRenderer);
    gpu(r.pageRenderer,adapter);assert.deepEqual(r.pathEvidence.warnings,[]);
    const draws=r.pathEvidence.draws;assert.deepEqual(Object.keys(draws).filter(k=>k!=="other"),[s.expected]);
    assert(Number.isSafeInteger(draws[s.expected])&&draws[s.expected]>0);
    assert.equal(r.pathEvidence.fragmentSHA256,SHADERS[s.expected],"unexpected full fragment source");
    checkFixture(r.fixture);assert.equal(hex(JSON.stringify(r.fixture)),r.fixtureSHA256);
    assert.deepEqual(r.fixture,rows[0].fixture,"different reset/RNG/brush/census trajectory");
  }
  const hashes=Object.fromEntries(rows.map(r=>[r.spec.arm,r.pathEvidence.fragmentSHA256]));
  if(adapter==="uhd"){assert.equal(hashes.default,hashes.forced);assert.notEqual(hashes.default,hashes.legacy);}
  else assert.equal(hashes.default,hashes.legacy);
  return {fixtureSHA256:rows[0].fixtureSHA256,scope:"preflight only; not complete parity or speed acceptance"};
}
function selfTest(){
  const u=(a,arm)=>leg(a,arm,450,10);
  for(const a of ["uhd","gtx"]){assert.equal(new URL(u(a,"default").query,ORIGIN).searchParams.has("wind"),false);}
  assert.equal(new URL(u("uhd","legacy").query,ORIGIN).searchParams.get("wind"),"worker");
  assert.equal(new URL(u("uhd","forced").query,ORIGIN).searchParams.get("wind"),"worker-packed-clamp");
  assert.throws(()=>u("gtx","forced"));assert.throws(()=>u("uhd",""));
  const intel="ANGLE (Intel, Intel(R) UHD Graphics 630 Direct3D11 vs_5_0 ps_5_0, D3D11)";
  const nvidia="ANGLE (NVIDIA, NVIDIA GeForce GTX 1070 Ti Direct3D11 vs_5_0 ps_5_0, D3D11)";
  const sensors={},common="uniform sampler2D uPressure; uniform sampler2D uDivergence; vec4 q=texelFetch(uPressure,c,0); vec4 divergence=texelFetch(uDivergence,c,0); result=(L+R+B+T-divergence)*0.25;";
  const clamp=common+"ivec2 packedClampLo=max(c-1,ivec2(0)); ivec2 packedClampHi=min(c+1,last);";
  const legacy=common+"vec2 l=c.x==0 ? q.xz : texelFetch(uPressure,c,0).yw; vec2 r=c.x==last.x ? q.yw : texelFetch(uPressure,c,0).xz;";
  class GL{
    constructor(){this.FRAGMENT_SHADER=1;this.draws=0;}
    drawElements(){this.draws++;return 57;}
    isContextLost(){return false;}getExtension(){return {UNMASKED_RENDERER_WEBGL:2};}
    getParameter(k){return k===2?intel:this.program;}
    getAttachedShaders(p){return [p];}getShaderParameter(){return 1;}getShaderSource(p){return p.s;}
  }
  global.WebGL2RenderingContext=GL;global.self=sensors;
  const orig=GL.prototype.drawElements;
  try{
    const probe=(list)=>{
      const gl=new GL();gl.program={s:clamp};installDrawProbe();
      // Merely linked/bound/cached program is not evidence of a draw.
      for(const s of list){gl.program={s};assert.equal(gl.drawElements(),57);}
      const report=sensors.__v264draw();assert.equal(GL.prototype.drawElements,orig);assert.equal(gl.draws,list.length);
      return report;
    };
    const c=probe([clamp]),l=probe([legacy+"// packedClampLo packedClampHi"]);
    checkPath(u("uhd","default"),intel,c,[]);checkPath(u("uhd","forced"),intel,c,[]);
    checkPath(u("uhd","legacy"),intel,l,[]);
    assert.throws(()=>checkPath(u("uhd","default"),intel,probe([]),[]));
    assert.throws(()=>checkPath(u("uhd","default"),intel,l,[]));
    assert.throws(()=>checkPath(u("uhd","default"),intel,probe([clamp,legacy]),[]));
    assert.throws(()=>checkPath(u("uhd","legacy"),intel,probe(["uniform sampler2D uPressure; uniform sampler2D uDivergence;"]),[]));
    assert.throws(()=>checkPath(u("uhd","default"),intel,c,["Retrying wind readback"]));
    assert.throws(()=>checkPath(u("uhd","default"),nvidia,c,[]));
    assert.throws(()=>checkPath(u("uhd","default"),intel,{...c,renderers:[nvidia]},[]));
    assert.throws(()=>gpu("ANGLE (SwiftShader Direct3D11)", "uhd"));
    const grid=new Set();
    for(let x=10;x<100;x+=5)for(let dx=-3;dx<=3;dx++)for(let dy=-3;dy<=3;dy++)
      if(dx*dx+dy*dy<=9)grid.add([x+dx,90+dy].join());
    assert.equal(grid.size,488); // geometric independent check, NOT engine evidence
    const snap=(tick,fire)=>{const counts=Array(31).fill(0);counts[6]=fire;counts[25]=488;counts[26]=9;
      return {tick,counts,rng:[16,0,0],undo:0,redo:0,hidden:false};};
    const e={initial:snap(0,0),pulses:[0,120,240].map(t=>({t,before:snap(t,0),after:snap(t,58),sitesBefore:[[0,0],[0,0]],sitesAfter:[[29,13],[29,13]]})),final:snap(241,1)};
    checkFixture(e);assert.throws(()=>checkFixture({...e,pulses:e.pulses.slice(1)}));
    assert.throws(()=>checkFixture({...e,final:snap(241,0)}));
    assert.throws(()=>checkFixture({...e,initial:{...e.initial,hidden:true}}));
    const rows=["default","legacy","forced"].map(arm=>({kind:"diagnostic-only",spec:u("uhd",arm),browser:"mock",playwright:"mock",
      pageRenderer:intel,pathEvidence:{...checkPath(u("uhd",arm),intel,arm==="legacy"?l:c,[]),
        fragmentSHA256:SHADERS[u("uhd",arm).expected]},fixture:e,fixtureSHA256:hex(JSON.stringify(e))}));
    compare(rows);assert.throws(()=>compare(rows.slice(0,2)));
    assert.throws(()=>compare([{...rows[0],pathEvidence:{...rows[0].pathEvidence,fragmentSHA256:"0".repeat(64)}},...rows.slice(1)]));
    assert.throws(()=>compare([rows[0],rows[1],{...rows[2],fixtureSHA256:"0".repeat(64)}]));
    const scene=(phase,tick,now)=>({...snap(tick,1),phase,ticks:tick,now,memory:{undoDepth:0}});
    const raw={buildCommit:SOURCE,wind:"worker",size:450,speed:10,seconds:60,elapsedMs:60000,ticks:600,tps:10,
      scenes:[scene("warmup",0,0),scene("start",150,15000),scene("middle",450,45000),scene("end",750,75000)],
      workerRoundTrip:{count:3},submissionGaps:{count:1},submittedFps:1,minutes:[{ticks:600,elapsedMs:60000,tps:10}]};
    checkProfile(raw);
    const emptyFire=structuredClone(raw);emptyFire.scenes[2].counts[6]=0;assert.throws(()=>checkProfile(emptyFire));
    const wrongWater=structuredClone(raw);wrongWater.scenes[0].counts[25]=489;assert.throws(()=>checkProfile(wrongWater));
    const outOfStep=structuredClone(raw);outOfStep.ticks++;assert.throws(()=>checkProfile(outOfStep));
    assert.throws(()=>auditProfile(raw,Buffer.from("unrelated driver")));
  }finally{GL.prototype.drawElements=orig;delete global.WebGL2RenderingContext;delete global.self;}
  return {result:"pass",scope:"pure/mock only; no browser, game, or performance sampled"};
}
async function main(args){
  const [cmd,...v]=args;
  if(cmd==="self-test"&&!v.length)return selfTest();
  if(cmd==="archive"&&v.length===1)return {source:SOURCE,dist:DIST,files:archive(v[0]).size,inventory:INVENTORY};
  if(cmd==="plan"&&v.length===3){const [a,n,s]=v;return (a==="uhd"?["default","legacy","forced"]:["default","legacy"]).map(arm=>leg(a,arm,+n,+s));}
  if(cmd==="preflight"&&v.length===5)return preflight(v[0],leg(v[1],v[2],+v[3],+v[4]));
  if(cmd==="compare"&&[2,3].includes(v.length))return compare(v.map(p=>JSON.parse(fs.readFileSync(p,"utf8"))));
  if(cmd==="audit-profile"&&v.length===2)return auditProfile(JSON.parse(fs.readFileSync(v[0],"utf8")),fs.readFileSync(v[1]));
  throw Error("See file header for exact allowed commands. No implicit hardware run.");
}
if(require.main===module)main(process.argv.slice(2)).then(x=>console.log(JSON.stringify(x,null,2))).catch(e=>{console.error(e.message);process.exitCode=1;});
module.exports={leg,archive,installDrawProbe,checkPath,fixture,checkFixture,auditProfile,compare,selfTest,main};
