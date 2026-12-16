const samplePacked=require("./hook-proof.cjs");
// Fixed-step differential replay against published assets in isolated Edge.
const assert=require("node:assert/strict");
const {chromium}=require(process.env.DOT_PLAYWRIGHT || "playwright");
const artifact=require("./artifact.cjs");
const [sha,dir,luid,exe]=process.argv.slice(2);
const steps=96;
const samples=[12,48,96];
const exact=artifact(dir,sha);
const fs=require("node:fs"), path=require("node:path");
const workerChunk="356.58f17043537bff8d9a33.js";
const before=fs.readFileSync(path.join(dir,workerChunk),"utf8");
const old=/vec2 l=c\.x==0[^;]+;(?:\\n| )*vec2 r=c\.x==last\.x[^;]+;(?:\\n| )*vec2 b=c\.y==0[^;]+;(?:\\n| )*vec2 t=c\.y==last\.y[^;]+;/g;
const parts=[...before.matchAll(old)];
assert.equal(parts.length,1);
const replacement=`vec2 l,r,b,t;
if(all(greaterThan(c,ivec2(0))) && all(lessThan(c,last))){
  l=texelFetch(uPressure,c-ivec2(1,0),0).yw;
  r=texelFetch(uPressure,c+ivec2(1,0),0).xz;
  b=texelFetch(uPressure,c-ivec2(0,1),0).zw;
  t=texelFetch(uPressure,c+ivec2(0,1),0).xy;
}else{${parts[0][0].replace(/vec2 /g,"")}}
`;
const shader=before.replace(old,()=>replacement.replaceAll("\n","\\n"));

const sizes=[450,300];
const gpuRequired=/Intel.*UHD Graphics 630/i;
const rates=true;
async function replay(browser,size,diagnostic){
  const speed=10,presentation="normal",archive=exact;
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US",serviceWorkers:"block"});
  try{
    page.on("pageerror",err=>console.error(JSON.stringify({size,diagnostic,pageError:String(err)})));
    let delivered=0;
    await page.route("**/*",r=>{
      if(diagnostic&&new URL(r.request().url()).pathname==="/"+workerChunk){
        delivered++;return r.fulfill({body:shader,contentType:"text/javascript"});
      }
      return archive.serve(r);
    });
    await page.addInitScript(traceWind);
    let retries=0;
    page.on("console",m=>{if(m.text().startsWith("Retrying wind readback"))retries++;});
    await page.addInitScript(speed=>{
      localStorage.setItem("sandspiel-simulation-speed",String(speed));
      localStorage.setItem("sandspiel-language","en");
    },speed);
    await page.goto("https://sandspiel.yagu1.us.ci/?size="+size);
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),archive.sha);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    assert.equal(await page.evaluate(()=>UI.state.simulationSpeed),speed);
    console.error(JSON.stringify({phase:"start-arm",size,diagnostic}));
    const worker=page.workers()[0];
    const checkWorker=await worker.evaluate(()=>{
      const g=new OffscreenCanvas(16,16).getContext("webgl2");
      const ext=g?.getExtension("WEBGL_debug_renderer_info");
      const info=ext?g.getParameter(ext.UNMASKED_RENDERER_WEBGL):null;
      g?.getExtension("WEBGL_lose_context")?.loseContext();
      return info;
    });
    if(!exe)assert.match(checkWorker,gpuRequired);
    
    await worker.evaluate(samplePacked,{size,steps:samples});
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
    await page.evaluate(([limit,compareRates,display])=>{
      window.stopboot=true;
      UI.pause();
      u.reset();
      u.restore_simulation_ticks(0);
      u.restore_simulation_random_state(16,0,0);
      u.push_undo();
      document.querySelector('[aria-label="Undo"]').click();
      for(let x=10;x<100;x+=5)u.paint(x,90,6,species.Water);
      u.paint(140,80,3,species.Seed);
      u.paint(150,120,4,species.Sand);
      const tick=u.tick.bind(u),n=u.width();
      window.trace={rng:[],wind:[],stats:[],presentation:display,presents:0};
      if(compareRates){
        trace.input=[];
        trace.grid=[];
        trace.elapsed=[];
        trace.sent=[];
        // Read the current memory at submission, after a possible WASM grow.
        // The wind pointer itself has side effects, so never request it.
        const copy=Uint8Array.prototype.set;
        Uint8Array.prototype.set=function(src,...rest){
          if(this.length===4*n*n && this.byteOffset===0 && this.buffer.byteLength===2*this.length &&
              src?.length===n*n && src.buffer.byteLength>this.buffer.byteLength){
            const step=trace.rng.length;
            if(step%48===0 || step===limit){
              function hash(ptr,bytes){
                const a=new Uint8Array(src.buffer,ptr,bytes*n*n);
                let h=2166136261;
                for(let i=0;i<a.length;i++)h=Math.imul(h^a[i],16777619);
                return h>>>0;
              }
              trace.grid.push([step,hash(u.cells(),4),hash(u.temperatures(),2),hash(u.birth_stamps(),2)].join(","));
            }
          }
          return copy.call(this,src,...rest);
        };
      }
      u.tick=()=>{
        const t=u.simulation_ticks();
        if(t%120===0)for(const x of [18,n-18]){
          u.paint(x,Math.floor(n*.65),6,species.Fire);
          u.paint(x,Math.floor(n*.65)+7,4,species.Gas);
        }
        tick();
        trace.rng.push(String(u.simulation_random_state()));
        if((t+1)%3000===0 || (t+1)===limit)trace.stats.push([t+1,...u.ecology_stats(),...u.weather_checkpoint()].join(","));
        if(t+1===limit)UI.pause();
      };
      UI.play();
    },[steps,rates,presentation]);
    await page.waitForFunction(limit=>window.trace.wind.length>=limit,steps,
      {timeout:Math.max(300000,Math.ceil(steps*2000/(60*speed)))});
    assert.equal(await worker.evaluate(()=>self.layout),"R8");
    const result=await page.evaluate(()=>window.trace);
    assert.equal(delivered>0,diagnostic,"candidate shader route must be loaded");
    const {counters,failures}=await worker.evaluate(()=>self.interiorProof());
    assert.deepEqual(failures,[]);
    assert.deepEqual(counters.map(v=>v.step),samples);
    counters.forEach(v=>{assert.equal(v.count,25);assert(Number.isInteger(v.a)&&Number.isInteger(v.b));});
    assert(counters.some(v=>v.dx===size/2 && v.dy===size/2),"full domain not exercised");
    assert(counters.some(v=>v.dx<size/2||v.dy<size/2),"clipped domain not exercised");
    result.planes=counters;
    result.workerRenderer=checkWorker;
    assert.equal(result.rng.length,steps);
    assert.equal(result.wind.length,steps);
    assert.equal(result.stats.length,Math.ceil(steps/3000));
    assert(result.wind.every((r,i)=>r.startsWith((i+1)+",")),"wind reply order");
    if(rates){
      assert.equal(result.input.length,steps);
      assert.deepEqual(result.grid.map(v=>+v.split(",")[0]),[48,96]);
      assert.equal(result.elapsed.length,steps);
      assert(result.elapsed.every(ms=>Number.isFinite(ms) && ms>=0));
    }
    console.error(JSON.stringify({phase:"finish-arm",size,diagnostic,steps}));
    result.retries=retries;
    return result;
  }finally{await page.close();}
}

function quantiles(values){
  const sorted=values.slice().sort((a,b)=>a-b);
  return [0.50,0.95].map(v=>+sorted[Math.ceil(v*sorted.length)-1].toFixed(3));
}
async function main(){
  assert.match(sha,/^[0-9a-f]{40}$/);
  if(!exe)assert.match(luid,/^-?\d+,\d+$/);
  const b=await chromium.launch(exe?{executablePath:exe,headless:true,args:["--no-sandbox","--disable-dev-shm-usage","--enable-unsafe-swiftshader","--use-gl=angle","--use-angle=swiftshader"]}:{channel:"msedge",headless:true,args:["--use-angle=d3d11","--use-adapter-luid="+luid]});
  try{
    const page=await b.newPage();
    const gpu=await page.evaluate(()=>{
      const gl=document.createElement("canvas").getContext("webgl2");
      return gl?.getParameter(gl.getExtension("WEBGL_debug_renderer_info")?.UNMASKED_RENDERER_WEBGL);
    });
    if(!exe)assert.match(gpu,gpuRequired);
    await page.close();
    for(const size of sizes){
      console.error(JSON.stringify({phase:"begin-pair",size,steps,sha,gpu}));
      const a=await replay(b,size,false), c=await replay(b,size,true);
      const keys=["input","wind","rng","stats","grid","planes"];
      for(const key of keys)assert.deepEqual(c[key],a[key],key+" "+size);
      assert.equal(a.workerRenderer,c.workerRenderer);
      assert.equal(a.retries,0);assert.equal(c.retries,0);
      const r=Object.fromEntries(keys.map(k=>[k,require("node:crypto").createHash("sha256").update(JSON.stringify(a[k])).digest("hex")]));
      console.log(JSON.stringify({size,steps,sha,gpu,workerGpu:c.workerRenderer,version:b.version(),synthetic:!!exe,
       matched:keys,diagnostic:"interior-only control-flow change, software wind and state parity only",
       digest:require('node:crypto').createHash('sha256').update(JSON.stringify(r)).digest('hex'),
       records:r,planes:a.planes}));

    }
  }finally{await b.close();}
}
// Runs inside the test page before the application creates its worker.
function traceWind(){
  window.Worker=class extends Worker{
    constructor(...args){
      super(...args);
      this.addEventListener("message",({data:d})=>{
        const t=window.trace;
        if(!t || d.type!=="result" || d.generation!==t.generation)return;
        if(t.elapsed)t.elapsed.push(performance.now()-t.sent[d.step-1]);
        const n=u.width(),x=d.x??0,y=d.y??0,w=d.cols??n,h=d.rows??n;
        const wind=new Uint32Array(d.buffer,d.cols===undefined?4*n*y:0,w*h);
        let hash=0;
        for(let i=0;i<wind.length;i++)hash=Math.imul(hash^wind[i],16777619);
        t.wind.push([d.step,x,y,w,h,hash].join(","));
      });
    }
    postMessage(msg,...rest){
      const t=window.trace;
      if(t?.presentation && msg.type==="present"){
        t.presents++;
        if(t.presentation==="hidden")return;
      }
      if(t && msg.type==="step"){
        t.generation=msg.generation;
        if(t.input){
          const count=u.width()*u.height();
          const burns=new Uint32Array(msg.buffer,4*count,count);
          const cells=new Uint8Array(msg.buffer,0,4*count);
          let fire=0,ids=0;
          if(msg.cellBox===undefined){
            for(let i=0;i<count;i++)ids=Math.imul(ids^cells[4*i],16777619);
          } else {
            for(let i=0;i<count;i++)ids=Math.imul(ids^cells[i],16777619);
          }
          for(let i=0;i<count;i++)fire=Math.imul(fire^burns[i],16777619);
          t.input.push([msg.step,ids,fire,msg.source].join(","));
        }
        if(t.sent)t.sent.push(performance.now());
      }
      super.postMessage(msg,...rest);
    }
  };
}
main().catch(e=>{console.error(e);process.exitCode=1;});
