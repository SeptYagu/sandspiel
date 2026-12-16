const assert=require("node:assert/strict");
const fs=require("node:fs");
const {chromium}=require(process.env.DOT_PLAYWRIGHT || "playwright");
const artifact=require("./artifact.cjs");
const origin="https://sandspiel.yagu1.us.ci/";
async function trial(browser,size,sha,speed,archive,duration,active, mode){
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US",serviceWorkers:"block"});
  try{
    await page.route("**/*",archive.serve);
    await page.addInitScript(rate=>{
      localStorage.setItem("sandspiel-simulation-speed",String(rate));
      localStorage.setItem("sandspiel-language","en");
    },speed);
    await page.goto(origin+"?size="+size+"&profile="+duration+"&wind="+mode);
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && UI.state.deviceProfile &&
      window.u.width()===n,size);
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),sha);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    const worker=page.workers()[0] ?? await page.waitForEvent("worker",{timeout:6000});
    const renderer=await worker.evaluate(()=>{
      const gl=new OffscreenCanvas(16,16).getContext("webgl2");
      const debug=gl?.getExtension("WEBGL_debug_renderer_info");
      const name=debug&&gl.getParameter(debug.UNMASKED_RENDERER_WEBGL);
      gl?.getExtension("WEBGL_lose_context")?.loseContext();
      return name;
    });
    assert.match(renderer,/Intel.*UHD Graphics 630/i);
    await worker.evaluate(()=>{
      const proto=WebGL2RenderingContext.prototype,original=proto.useProgram;
      const seen=new WeakSet();
      self.dotInterior={packed:false,candidate:false,removed:false};
      proto.useProgram=function(program){
        if(program&&!seen.has(program)){
          seen.add(program);
          const shader=(this.getAttachedShaders(program)||[]).map(x=>this.getShaderSource(x)).join("");
          if(shader.includes("gatherFour") || shader.includes("vec4 L=vec4(l.x,q.x,l.y,q.z)"))dotInterior.packed=true;
          if(shader.includes("packedPressureInteriorPreview"))dotInterior.candidate=true;
        }
        return original.call(this,program);
      };
      self.stopInteriorProbe=()=>{proto.useProgram=original;dotInterior.removed=true;};
    });
    await page.evaluate(()=>{
      window.stopboot=true;
      UI.pause();
      u.reset();
      u.restore_simulation_ticks(0);
      u.restore_simulation_random_state(16,0,0);
      u.push_undo();
      document.querySelector('[aria-label="Undo"]').click();
      // Exact terrain and brush order from the recorded v208 challenge.
      for(let x=10;x<100;x+=5)u.paint(x,90,6,species.Water);
      u.paint(140,80,3,species.Seed);
      u.paint(150,120,4,species.Sand);
    });
    const retries=[];
    page.on("console",msg=>{
      if(msg.text().startsWith("Retrying wind readback"))retries.push(msg.text());
    });
    await page.evaluate(active=>{
      const tick=u.tick.bind(u),n=u.width();
      window.checks=[];
      const ignite=()=>{
        for(const x of [18,n-18]){
          u.paint(x,Math.floor(n*.65),6,species.Fire);
          u.paint(x,Math.floor(n*.65)+7,4,species.Gas);
        }
      };
      if(active)ignite();
      u.tick=()=>{
        const t=u.simulation_ticks();
        if(active&&t%120===0)ignite();
        tick();
        if((t+1)%3000===0)checks.push([t+1,...u.ecology_stats(),...u.simulation_random_state(),...u.weather_checkpoint()]);
      };
      UI.play();
      UI.state.deviceProfile.click();
    },active);
    await page.waitForFunction(()=>u.simulation_ticks()>=3,{},{timeout:6000});
    const selected=await worker.evaluate(()=>{self.stopInteriorProbe();return self.dotInterior;});
    assert.deepEqual(selected,{packed:true,candidate:mode==="worker-interior",removed:true},"pressure shader path check");
    const btn=page.locator('#device-profile[data-phase="ready"]');
    await btn.waitFor({timeout:(duration+65)*1000});
    await page.evaluate(()=>UI.pause());
    const event=page.waitForEvent("download");
    await btn.click();
    const report=JSON.parse(fs.readFileSync(await (await event).path(),"utf8"));
    assert.equal(report.buildCommit,sha);
    assert.equal(report.speed,speed);
    assert(report.elapsedMs>=duration*1000);
    if(active)assert(report.workerRoundTrip.count>0);
    const checks=await page.evaluate(()=>window.checks);
    assert(checks.length);
    return {report,checks,retries,renderer,selected};
  } finally {await page.close();}
}

async function main(){
 const [sha,dir,luid,set="screen"]=process.argv.slice(2);
 assert.match(luid,/^-?\d+,\d+$/);
 assert.match(sha,/^[a-f0-9]{40}$/);
 assert(["screen","controls"].includes(set));
 const archive=artifact(dir,sha);
 const arms=set==="screen"?[[450,10,60],[450,10,60]]:[[450,5,60],[300,10,60],[450,1,60]];
 for(const [i,[size,rate,seconds]] of arms.entries()){
  const order=i%2?["worker-interior","worker-aligned"]:["worker-aligned","worker-interior"];
  let oracle;
  for(const mode of order){
   const b=await chromium.launch({channel:"msedge",headless:true,args:["--use-angle=d3d11","--use-adapter-luid="+luid]});
   try{
    const screen=await b.newPage();
    const gpu=await screen.evaluate(()=>{
      const gl=document.createElement("canvas").getContext("webgl2");
      return gl?.getParameter(gl.getExtension("WEBGL_debug_renderer_info")?.UNMASKED_RENDERER_WEBGL);
    });
    assert.match(gpu,/Intel.*UHD Graphics 630/i);
    const version=b.version();
    await screen.close();
    const {report,checks,retries,renderer,selected}=await trial(b,size,sha,rate,archive,seconds,true,mode);
    const measured=report.scenes.filter(x=>x.phase!=="warmup");
    assert.equal(measured.length,3);
    const active=measured.map(x=>x.counts[6]);
    const ledgers=report.scenes.map(x=>[x.counts[25],x.counts[26]]);
    assert(ledgers.every(x=>x[0]===ledgers[0][0]&&x[1]===ledgers[0][1]) && ledgers[0][0]>0);
    if(oracle){
      const lengths=Math.min(oracle.length,checks.length);
      assert(lengths>=1);
      assert.deepEqual(checks.slice(0,lengths),oracle.slice(0,lengths),"same-step state");
    } else oracle=checks;
    console.log(JSON.stringify({sha,set,pair:i+1,size,rate,seconds,mode,gpu,version,renderer,selected,active,ledgers,retries,
      valid:active.every(n=>n>0)&&retries.length===0,tps:report.tps,fps:report.submittedFps,gaps:report.submissionGaps,checkpoints:checks}));
   }finally{await b.close();}
  }
 }
}
main().catch(e=>{console.error(e);process.exitCode=1;});
