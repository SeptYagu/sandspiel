// Fixed-step differential replay against published assets in isolated Edge.
const assert=require("node:assert/strict");
const {chromium}=require("playwright");
const sha=process.argv[2],steps=Number(process.argv[3]||12000);
async function replay(browser,mode,size){
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
  try{
    await page.addInitScript(()=>{
      localStorage.setItem("sandspiel-simulation-speed","10");
      localStorage.setItem("sandspiel-language","en");
      window.Worker=class extends Worker{
        constructor(...args){
          super(...args);
          this.addEventListener("message",({data:d})=>{
            const t=window.trace;
            if(!t || d.type!=="result" || d.generation!==t.generation)return;
            const n=u.width(),x=d.x??0,y=d.y??0,w=d.cols??n,h=d.rows??n;
            const wind=new Uint32Array(d.buffer,d.cols===undefined?4*n*y:0,w*h);
            let hash=0;
            for(let i=0;i<wind.length;i++)hash=Math.imul(hash^wind[i],16777619);
            t.wind.push([d.step,x,y,w,h,hash].join(","));
          });
        }
        postMessage(msg,...rest){
          if(window.trace && msg.type==="step")trace.generation=msg.generation;
          super.postMessage(msg,...rest);
        }
      };
    });
    await page.goto("https://sandspiel.yagu1.us.ci/?size="+size+"&wind="+mode);
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),sha);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    const worker=page.workers()[0];
    await worker.evaluate(()=>{
      const p=WebGL2RenderingContext.prototype,upload=p.texSubImage2D;
      self.layout=null;
      p.texSubImage2D=function(...args){
        if(args[8]?.byteOffset===0){
          self.layout=args[6]===this.RED?"R8":"RGBA";
          p.texSubImage2D=upload;
        }
        return upload.apply(this,args);
      };
    });
    await page.evaluate(limit=>{
      window.stopboot=true;
      UI.pause();
      u.reset();
      u.restore_simulation_ticks(0);
      u.restore_simulation_random_state(16,0,0);
      u.push_undo();
      document.querySelector('[aria-label="Undo"]').click();
      const tick=u.tick.bind(u),n=u.width();
      window.trace={rng:[],wind:[],stats:[]};
      u.tick=()=>{
        const t=u.simulation_ticks();
        if(t%120===0)for(const x of [18,n-18]){
          u.paint(x,Math.floor(n*.65),6,species.Fire);
          u.paint(x,Math.floor(n*.65)+7,4,species.Gas);
        }
        tick();
        trace.rng.push(String(u.simulation_random_state()));
        if((t+1)%3000===0)trace.stats.push([t+1,...u.ecology_stats(),...u.weather_checkpoint()].join(","));
        if(t+1===limit)UI.pause();
      };
      UI.play();
    },steps);
    await page.waitForFunction(limit=>window.trace.wind.length>=limit,steps,{timeout:300000});
    assert.equal(await worker.evaluate(()=>self.layout),mode==="worker-aligned"?"R8":"RGBA");
    const result=await page.evaluate(()=>window.trace);
    assert.equal(result.rng.length,steps);
    assert.equal(result.wind.length,steps);
    assert.equal(result.stats.length,Math.floor(steps/3000));
    assert(result.wind.every((r,i)=>r.startsWith((i+1)+",")),"wind reply order");
    return result;
  }finally{await page.close();}
}
async function main(){
  assert.match(sha,/^[a-f0-9]{40}$/);
  assert(Number.isInteger(steps) && steps>0);
  const sizes=process.argv.length>4?process.argv.slice(4).map(Number):[300,450];
  assert(sizes.every(n=>n===300 || n===450));
  const browser=await chromium.launch({channel:"msedge",headless:true});
  try{
    let failed=false;
    const probe=await browser.newPage();
    const gpu=await probe.evaluate(()=>{
      const gl=document.createElement("canvas").getContext("webgl2");
      return gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL);
    });
    console.log(JSON.stringify({sha,gpu,version:browser.version()}));
    assert(!/swiftshader|llvmpipe|software|basic render/i.test(gpu));
    await probe.close();
    for(const size of sizes){
      let first;
      for(const mode of ["worker-wide-cells","worker-aligned","worker-wide-cells","worker-aligned"]){
        const result=await replay(browser,mode,size);
        first??=result;
        const mismatches={};
        for(const key of ["rng","wind","stats"]){
          const i=result[key].findIndex((v,j)=>v!==first[key][j]);
          if(i>=0){
            failed=true;
            const tick=key==="stats"?(i+1)*3000:i+1;
            mismatches[key]=[tick,first[key][i].slice(0,90),result[key][i].slice(0,90)];
          }
        }
        console.log(JSON.stringify({size,mode,steps,mismatches,final:result.rng.at(-1)}));
      }
    }
    assert(!failed,"replay mismatch");
  }finally{await browser.close();}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
