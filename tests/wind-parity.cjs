const assert=require("node:assert/strict");

// Compare the actual WebGL2 solver against the unclipped WebGL1-compatible
// programs on the same GPU. These counters are injected by the test only.
async function trial(browser,url,size,reference,scene){
  const page=await browser.newPage({locale:"en-US",viewport:{width:1280,height:800}});
  try {
    const errors=[];
    page.on("pageerror",e=>errors.push(e.message));
    page.on("console",m=>{if(m.text().includes("Using full-grid wind solver"))errors.push(m.text());});
    await page.addInitScript(()=>{
      localStorage.setItem("sandspiel-language","en");
      localStorage.setItem("sandspiel-simulation-speed","10");
      const proto=WebGL2RenderingContext.prototype;
      function wrap(name,record){
        const fn=proto[name];
        proto[name]=function(...args){
          const result=fn.apply(this,args);
          if (this.canvas.id==="fluid-canvas" && window.metrics) record(...args);
          return result;
        };
      }
      wrap("scissor",(x,y,w,h)=>{metrics.clip=w*h;});
      wrap("disable",cap=>{if(cap===0x0c11)metrics.clip=0;});
      wrap("drawElements",()=>{
        if(metrics.clip){
          metrics.clipped++;
          metrics.pixels+=metrics.clip;
        }
      });
      wrap("readPixels",()=>{metrics.issued++;metrics.sent=performance.now();});
      wrap("getBufferSubData",(_target,_offset,dest)=>{
        metrics.wait.push(performance.now()-metrics.sent);
        metrics.last=dest;
      });
    });
    await page.goto(url+"?size="+size+(reference?"&wind=reference":""));
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
    const result=await page.evaluate(async scene=>{
      window.stopboot=true;
      UI.pause();
      u.reset();
      u.restore_simulation_ticks(0);
      u.restore_simulation_random_state(16,0,0);
      u.push_undo();
      document.querySelector('[aria-label="Undo"]').click();
      const n=u.width(), count=n*n, s=window.species;
      const offset=scene==="corner"?2:Math.floor(n/2);
      u.paint(offset,offset,7,s.Fire);
      u.paint(offset+3,offset+6,6,s.Gas);
      u.paint(offset+7,offset+6,5,s.Water);
      for(let y=offset-2;y<offset+10;y++)u.paint(offset+14,y,1,s.Wall);
      if(scene==="broad"){
        u.paint(2,n-2,7,s.Fire);
        u.paint(n-2,2,7,s.Fire);
      }
      const m=window.metrics={clip:0,clipped:0,pixels:0,issued:0,wait:[],last:null};
      function hash(bytes){
        let h=2166136261;
        for(let i=0;i<bytes.length;i++)h=Math.imul(h^bytes[i],16777619);
        return h>>>0;
      }
      const samples=[];
      let active=0;
      const steps=scene==="broad"?10:24;
      const tick=u.tick.bind(u);
      u.tick=()=>{
        if(m.last){
          const winds=m.last;
          if(winds.byteLength!==count*4)throw Error("lost readback view");
          for(let i=3;i<winds.length;i+=4) {
            if(winds[i])throw Error("support flag leaked into wind bytes");
            if(winds[i-1]>0 || Math.abs(winds[i-3]-128)>3 || Math.abs(winds[i-2]-128)>3)active++;
          }
          const grid=(ptr,stride)=>hash(new Uint8Array(winds.buffer,ptr,count*stride));
          samples.push([u.simulation_ticks(),hash(winds),grid(u.cells(),4),grid(u.temperatures(),2),
            grid(u.birth_stamps(),2),grid(u.burns(),4),...u.simulation_random_state()]);
          m.last=null;
        }
        if(scene==="corner" && u.simulation_ticks()===12)u.paint(n-3,n-4,6,s.Fire);
        tick();
        if(u.simulation_ticks()===steps)UI.pause();
      };
      const start=performance.now();
      UI.play();
      while(!window.paused){
        await new Promise(requestAnimationFrame);
        if(performance.now()-start>30000)throw Error("stalled GPU replay");
      }
      const elapsed=Math.round(performance.now()-start);
      if (window.paused && m.last) {
        // The final completed copy is available after UI.pause in the tick wrapper.
        const a=m.last;
        samples.push([u.simulation_ticks(),hash(a),hash(new Uint8Array(a.buffer,u.cells(),count*4))]);
      }
      const gl=document.querySelector("#fluid-canvas").getContext("webgl2");
      if(gl.getError()!==gl.NO_ERROR || gl.isEnabled(gl.SCISSOR_TEST))throw Error("GL error or scissor leak");
      m.wait.sort((a,b)=>a-b);
      return {
        state:{samples,stats:[...u.ecology_stats()],weather:[...u.weather_checkpoint()],ticks:u.simulation_ticks()},
        active,steps,issued:m.issued,elapsed,clipped:m.clipped,
        saved:Math.round((m.clipped-m.pixels/count)*100/(25*steps)),
        delivery:[0.5,0.95,1].map(q=>Math.round(m.wait[Math.ceil(m.wait.length*q)-1])),
      };
    },scene);
    assert.deepEqual(errors,[]);
    assert.equal(result.issued,result.steps);
    assert.equal(result.state.samples.length,result.steps-1);
    assert(result.active>0,"no active wind feedback");
    if(scene==="center"&&!reference){
      const after=await page.evaluate(async ()=>{
        const button=document.querySelector("#ecology-dock .ecology-step");
        const start=u.simulation_ticks(), before=metrics.issued;
        for(let i=0;i<5;i++)button.click();
        const at=performance.now();
        while(u.simulation_ticks()<start+5){
          if(performance.now()-at>10000)throw Error("stalled manual steps");
          await new Promise(requestAnimationFrame);
        }
        const delivered=metrics.issued-before;
        u.push_undo();
        for(let i=0;i<5;i++)button.click();
        document.querySelector('[aria-label="Undo"]').click();
        await new Promise(resolve=>setTimeout(resolve,350));
        return [delivered,u.simulation_ticks()-start,window.paused];
      });
      assert.deepEqual(after,[5,5,true],"manual clicks lost wind feedback or leaked through undo");
      console.log("WIND_STEP five clicks, five transfers; undo cancelled the next batch");
    }
    return result;
  } finally {await page.close();}
}

module.exports=async (browser,url)=>{
  for(const [size,scene] of [[300,"corner"],[450,"center"],[450,"broad"]]){
    const original=await trial(browser,url,size,true,scene);
    const local=await trial(browser,url,size,false,scene);
    assert.equal(original.clipped,0);
    assert.equal(local.clipped%25,0);
    if(scene!=="broad")assert(local.saved>=20,"expected bounded pressure work "+JSON.stringify(local));
    assert.deepEqual(local.state,original.state,"wind or world divergence "+size+" "+scene);
    console.log("WIND_PARITY",size,scene,local.steps,"steps, identical wind and world snapshots;",
      "ms",original.elapsed,local.elapsed,"pressure pixel savings %",local.saved,
      "delivery ms p50/p95/max",original.delivery,local.delivery);
  }
};
