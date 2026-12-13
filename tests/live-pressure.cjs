// Run separately from CI against a published release. A fresh browser
// context for each arm keeps the player's worlds and preferences untouched.
const assert=require("node:assert/strict");
const fs=require("node:fs");
const {chromium}=require("playwright");
const origin="https://sandspiel.yagu1.us.ci/";
async function trial(browser,size,mode,sha,wall,speed){
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
  try{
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
      document.querySelector('[aria-label="Undo"]').click();
    });
    const worker=page.workers()[0];
    // Detect fallback without adding GL calls inside the timed interval.
    await worker.evaluate(()=>{
      const p=WebGL2RenderingContext.prototype,original=p.useProgram;
      const upload=p.texSubImage2D;
      p.texSubImage2D=function(...args){
        if(args[6]===this.RED)algorithms.single=true;
        return upload.apply(this,args);
      };
      const seen=new Set();
      self.algorithms={aligned:false,shifted:false,single:false};
      p.useProgram=function(program){
        if(program && !seen.has(program)){
          seen.add(program);
          if(this.getUniformLocation(program,"uBlock"))algorithms.shifted=true;
          if(this.getUniformLocation(program,"uDivergence"))algorithms.aligned=true;
        }
        return original.call(this,program);
      };
      setTimeout(()=>{p.useProgram=original;p.texSubImage2D=upload;},10000);
    });
    await page.evaluate(()=>{
      const tick=u.tick.bind(u),n=u.width();
      window.checks=[];
      u.tick=()=>{
        const t=u.simulation_ticks();
        if(t%120===0){
          for(const x of [18,n-18]){
            u.paint(x,Math.floor(n*.65),6,species.Fire);
            u.paint(x,Math.floor(n*.65)+7,4,species.Gas);
          }
        }
        tick();
        if((t+1)%3000===0)checks.push([t+1,...u.ecology_stats(),...u.simulation_random_state(),...u.weather_checkpoint()]);
      };
      UI.play();
      UI.state.deviceProfile.click();
    });
    const btn=page.locator('#device-profile[data-phase="ready"]');
    await btn.waitFor({timeout:115000});
    await page.evaluate(()=>UI.pause());
    const algorithms=await worker.evaluate(()=>self.algorithms);
    assert(algorithms.aligned);
    if(process.argv[3]==="cells")assert.equal(algorithms.single,mode!=="worker-wide-cells");
    assert.equal(algorithms.shifted,mode==="worker-staggered" || mode==="worker");
    const event=page.waitForEvent("download");
    await btn.click();
    const report=JSON.parse(fs.readFileSync(await (await event).path(),"utf8"));
    assert.equal(report.buildCommit,sha);
    assert.equal(report.speed,speed);
    assert(report.workerRoundTrip.count>0 && report.elapsedMs>=60000);
    const checks=await page.evaluate(()=>window.checks);
    assert(checks.length);
    return {report,checks};
  } finally {await page.close();}
}
async function main(){
  const sha=process.argv[2];
  const batch=process.argv[3]==="batch",burns=process.argv[3]==="burns";
  const speed=Number(process.argv[4]??10);
  assert([5,10].includes(speed));
  assert.match(sha,/^[a-f0-9]{40}$/);
  const browser=await chromium.launch({channel:"msedge",headless:true});
  try{
    const probe=await browser.newPage();
    const gpu=await probe.evaluate(()=>{
      const gl=document.createElement("canvas").getContext("webgl2");
      return gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL);
    });
    console.log(JSON.stringify({sha,gpu,version:browser.version(),speed}));
    assert(!/swiftshader|llvmpipe|software|basic render/i.test(gpu));
    await probe.close();
    for(const size of [300,450]){
      const baseline=[];
      for(let round=1;round<=3;round++){
        const shifted=sha==="05c02633108cfb1f0e7e4a4dda66291686cf43ba"?"worker":"worker-staggered";
        const modes=process.argv[3]==="cells"?["worker-wide-cells","worker-aligned"]:
          batch?["wall","wait"]:burns?["worker-wide-burns","worker-aligned"]:["worker-aligned",shifted];
        if(round%2===0)modes.reverse();
        for(const mode of modes){
          const {report:r,checks}=await trial(browser,size,batch?"worker-aligned":mode,sha,mode==="wall",speed);
          checks.forEach((check,i)=>{
            if(baseline[i])assert.deepEqual(check,baseline[i]);
            else baseline.push(check);
          });
          console.log(JSON.stringify({size,round,mode,checkedThrough:checks.at(-1)[0],ticks:r.ticks,
            tps:r.tps,fps:r.submittedFps,gaps:r.submissionGaps,callbacks:r.callbacks,
            wind:r.workerRoundTrip,peak:r.peak,lostMs:r.lostMs,dpr:r.scenes[1].dpr,scene:r.scenes.map(s=>[s.phase,s.ticks,s.counts[6]])}));
        }
      }
    }
  } finally {await browser.close();}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
