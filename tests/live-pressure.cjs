// Run separately from CI against a published release. A fresh browser
// context for each arm keeps the player's worlds and preferences untouched.
const assert=require("node:assert/strict");
const fs=require("node:fs");
const {isDeepStrictEqual}=require("node:util");
const {execFileSync}=require("node:child_process");
const {chromium}=require("playwright");
const origin="https://sandspiel.yagu1.us.ci/";
const tracing=process.argv.includes("--trace");
// Use a complete, published dist tree per arm, never mix loaders and WASM.
function published(ref){
  const read=path=>execFileSync("git",["show",ref+":"+path],{maxBuffer:8*1024*1024});
  const sha=read("build-commit.txt").toString().trim();
  assert.match(sha,/^[a-f0-9]{40}$/);
  const files=new Set(execFileSync("git",["ls-tree","-r","--name-only",ref],{encoding:"utf8"}).trim().split(/\r?\n/));
  const types={html:"text/html; charset=utf-8",js:"text/javascript",css:"text/css",wasm:"application/wasm",
    json:"application/json",png:"image/png",svg:"image/svg+xml",woff2:"font/woff2",ico:"image/x-icon"};
  const cache=new Map();
  return {sha,serve:async route=>{
    const url=new URL(route.request().url());
    const file=url.pathname.slice(1)||"index.html";
    if(url.origin+"/"!==origin || !files.has(file))return route.abort();
    if(!cache.has(file))cache.set(file,read(file));
    await route.fulfill({body:cache.get(file),contentType:types[file.split(".").at(-1)]||"application/octet-stream"});
  }};
}
async function trial(browser,size,mode,sha,wall,speed,archive){
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
  try{
    if(archive)await page.route("**/*",archive.serve);
    if(tracing)await page.addInitScript(require("./live-wind-trace.cjs"));
    await page.addInitScript(rate=>{
      localStorage.setItem("sandspiel-simulation-speed",String(rate));
      localStorage.setItem("sandspiel-language","en");
    },speed);
    await page.goto(origin+"?size="+size+"&profile=60&wind="+mode+(wall?"&batch=wall":""));
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && UI.state.deviceProfile &&
      window.u.width()===n,size);
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),sha);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    await page.evaluate(()=>{
      window.stopboot=true;
      UI.pause();
      u.reset();
      u.restore_simulation_ticks(0);
      u.restore_simulation_random_state(16,0,0);
      u.push_undo();
      // The fixture pushes an engine checkpoint without a toolbar edit.
      const beforeUndo=u.undo_depth();
      const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
      document.dispatchEvent(undoKey);
      if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
    });
    const worker=page.workers()[0];
    // Detect fallback without adding GL calls inside the timed interval.
    await worker.evaluate(()=>{
      const p=WebGL2RenderingContext.prototype,original=p.useProgram;
      const upload=p.texSubImage2D,draw=p.drawElements,write=p.uniform1f;
      p.uniform1f=function(...args){
        if(vorticity)algorithms.vorticityWrites++;
        return write.apply(this,args);
      };
      p.drawElements=function(...args){
        if(args[1]===3)algorithms.triangle=true;
        return draw.apply(this,args);
      };
      p.texSubImage2D=function(...args){
        if(args[6]===this.RED)algorithms.single=true;
        return upload.apply(this,args);
      };
      const seen=new Set();
      const curl=new Set();
      let vorticity=false;
      self.algorithms={vorticityWrites:0,triangle:false,aligned:false,shifted:false,single:false};
      p.useProgram=function(program){
        if(program && !seen.has(program)){
          seen.add(program);
          if(this.getUniformLocation(program,"uSource")){
            algorithms.manual=this.getAttachedShaders(program).some(s=>this.getShaderSource(s).includes("bilerp"));
          }
          if(this.getUniformLocation(program,"uCurl"))curl.add(program);
          if(this.getUniformLocation(program,"uBlock"))algorithms.shifted=true;
          if(this.getUniformLocation(program,"uDivergence"))algorithms.aligned=true;
        }
        vorticity=curl.has(program);
        return original.call(this,program);
      };
      setTimeout(()=>{p.useProgram=original;p.texSubImage2D=upload;p.drawElements=draw;p.uniform1f=write;},10000);
    });
    const retries=[];
    page.on("console",msg=>{
      if(msg.text().startsWith("Retrying wind readback"))retries.push(msg.text());
    });
    await page.evaluate(track=>{
      const tick=u.tick.bind(u),n=u.width();
      window.checks=[];
      if(track)window.trace={wind:[],rng:[],input:[]};
      u.tick=()=>{
        const t=u.simulation_ticks();
        if(t%120===0){
          for(const x of [18,n-18]){
            u.paint(x,Math.floor(n*.65),6,species.Fire);
            u.paint(x,Math.floor(n*.65)+7,4,species.Gas);
          }
        }
        tick();
        if(track)trace.rng.push(String(u.simulation_random_state()));
        if((t+1)%3000===0)checks.push([t+1,...u.ecology_stats(),...u.simulation_random_state(),...u.weather_checkpoint()]);
      };
      UI.play();
      UI.state.deviceProfile.click();
    },tracing);
    const btn=page.locator('#device-profile[data-phase="ready"]');
    await btn.waitFor({timeout:115000});
    await page.evaluate(()=>UI.pause());
    const algorithms=await worker.evaluate(()=>self.algorithms);
    assert(algorithms.aligned);
    if(process.argv[3]==="filters")assert.equal(algorithms.manual,mode!=="worker-linear");
    if(process.argv[3]==="uniforms")assert.equal(algorithms.vorticityWrites>2,mode==="worker-repeat-uniforms");
    if(process.argv[3]==="triangle")assert.equal(algorithms.triangle,mode==="worker-triangle");
    if(archive || process.argv[3]==="cells")assert.equal(algorithms.single,mode!=="worker-wide-cells");
    assert.equal(algorithms.shifted,mode==="worker-staggered" || mode==="worker");
    const event=page.waitForEvent("download");
    await btn.click();
    const report=JSON.parse(fs.readFileSync(await (await event).path(),"utf8"));
    assert.equal(report.buildCommit,sha);
    assert.equal(report.speed,speed);
    assert(report.workerRoundTrip.count>0 && report.elapsedMs>=60000);
    const checks=await page.evaluate(()=>window.checks);
    assert(checks.length);
    const log=tracing && await page.evaluate(()=>window.trace);
    if(log){
      assert(log.wind.length>0 && log.wind.every((r,i)=>r.startsWith((i+1)+",")));
      assert.equal(log.input.length,log.rng.length);
      assert.equal(log.rng.length,await page.evaluate(()=>u.simulation_ticks()));
      assert(log.rng.length-log.wind.length<=2 && log.wind.length<=log.rng.length);
    }
    return {report,checks,log,retries};
  } finally {await page.close();}
}
async function main(){
  const sha=process.argv[2];
  const batch=process.argv[3]==="batch",burns=process.argv[3]==="burns";
  const speed=Number(process.argv[4]??10);
  assert([5,10].includes(speed));
  assert.match(sha,/^[a-f0-9]{40}$/);
  const archives=process.argv[3]==="spans"?["9f9816a","76c85d8","41efa2b"].map(published):null;
  if(archives)assert.equal(archives[2].sha,sha);
  const browser=await chromium.launch({channel:"msedge",headless:true});
  try{
    const probe=await browser.newPage();
    const gpu=await probe.evaluate(()=>{
      const gl=document.createElement("canvas").getContext("webgl2");
      return gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL);
    });
    console.log(JSON.stringify({sha,gpu,version:browser.version(),speed,tracing}));
    assert(!/swiftshader|llvmpipe|software|basic render/i.test(gpu));
    await probe.close();
    let failures=0;
    for(const size of (archives || ["uniforms","triangle"].includes(process.argv[3]))?[450]:[300,450]){
      const references=new Map();
      for(let round=1;round<=3;round++){
        const shifted=sha==="05c02633108cfb1f0e7e4a4dda66291686cf43ba"?"worker":"worker-staggered";
        const modes=process.argv[3]==="filters"?["worker-linear","worker-aligned"]:
          process.argv[3]==="uniforms"?["worker-repeat-uniforms","worker-aligned"]:
          process.argv[3]==="triangle"?["worker-aligned","worker-triangle"]:
          process.argv[3]==="cells"?["worker-wide-cells","worker-aligned"]:
          batch?["wall","wait"]:burns?["worker-wide-burns","worker-aligned"]:["worker-aligned",shifted];
        if(round%2===0)modes.reverse();
        const arms=archives?[0,1,2].map(i=>archives[(i+round-1)%3]):modes;
        for(const arm of arms){
          const mode=archives?"worker-aligned":arm;
          // Hardware and explicit interpolation are numerically different.
          // Check repeatability within each algorithm for this trial only.
          const group=process.argv[3]==="filters"?mode:"common";
          if(!references.has(group))references.set(group,{baseline:[],history:{wind:[],rng:[],input:[]}});
          const {baseline,history}=references.get(group);
          const version=archives?arm.sha:sha;
          const {report:r,checks,log,retries}=await trial(browser,size,batch?"worker-aligned":mode,version,mode==="wall",speed,archives && arm);
          const mismatch={};
          for(const [key,values,ref] of [["checks",checks,baseline],...(
            log ? Object.keys(history).map(key=>[key,log[key],history[key]]) : [])]){
            for(let i=0;i<Math.min(values.length,ref.length);i++){
              const actual=values[i],expected=ref[i];
              if(key==="checks" ? !isDeepStrictEqual(actual,expected) : actual!==expected){
                const field=key==="checks"?actual.findIndex((v,j)=>v!==expected[j]):null;
                mismatch[key]={tick:key==="checks"?actual[0]:i+1,field,
                  expected:field===null?expected:expected[field],actual:field===null?actual:actual[field]};
                break;
              }
            }
          }
          // Never extend the reference with results from a divergent run.
          if(Object.keys(mismatch).length)failures++;
          else {
            for(let i=baseline.length;i<checks.length;i++)baseline.push(checks[i]);
            if(log)for(const key of Object.keys(history))
              for(let i=history[key].length;i<log[key].length;i++)history[key].push(log[key][i]);
          }
          console.log(JSON.stringify({size,round,mode,checkedThrough:checks.at(-1)[0],ticks:r.ticks,
            version,mismatch,retries,tps:r.tps,fps:r.submittedFps,gaps:r.submissionGaps,callbacks:r.callbacks,
            wind:r.workerRoundTrip,peak:r.peak,lostMs:r.lostMs,dpr:r.scenes[1].dpr,scene:r.scenes.map(s=>[s.phase,s.ticks,s.counts[6]])}));
        }
      }
    }
    assert.equal(failures,0,"divergent timed trials");
  } finally {await browser.close();}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
