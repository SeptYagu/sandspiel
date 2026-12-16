// Fixed-step differential replay against published assets in isolated Edge.
const assert=require("node:assert/strict");
const {chromium}=require("playwright");
const sha=process.argv[2],steps=Number(process.argv[3]||12000);
const isolate=process.argv.includes("--isolate");
const fields=process.argv.find(a=>a.startsWith("--fields="));
const linear=process.argv.includes("--linear");
const period=fields && Number(fields.slice(9));
if(fields)assert(Number.isSafeInteger(period) && period>0);
const rates=isolate || !!fields || linear || process.argv.includes("--rates");
async function replay(browser,mode,size,speed,presentation){
  const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
  try{
    await page.addInitScript(require("./live-wind-trace.cjs"));
    let retries=0;
    page.on("console",m=>{if(m.text().startsWith("Retrying wind readback"))retries++;});
    await page.addInitScript(speed=>{
      localStorage.setItem("sandspiel-simulation-speed",String(speed));
      localStorage.setItem("sandspiel-language","en");
    },speed);
    await page.goto("https://sandspiel.yagu1.us.ci/?size="+size+"&wind="+mode);
    await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
    assert.equal(await page.locator("#ui").getAttribute("data-build-commit"),sha);
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    assert.equal(await page.evaluate(()=>UI.state.simulationSpeed),speed);
    const worker=page.workers()[0];
    if(fields)await worker.evaluate(require("./live-wind-fields.cjs"),{size,period,limit:steps,linear});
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
      // The fixture pushes an engine checkpoint without a toolbar edit.
      const beforeUndo=u.undo_depth();
      const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
      document.dispatchEvent(undoKey);
      if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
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
            if(step%3000===0 || step===limit){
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
        if((t+1)%3000===0)trace.stats.push([t+1,...u.ecology_stats(),...u.weather_checkpoint()].join(","));
        if(t+1===limit)UI.pause();
      };
      UI.play();
    },[steps,rates,presentation]);
    await page.waitForFunction(limit=>window.trace.wind.length>=limit,steps,
      {timeout:Math.max(300000,Math.ceil(steps*2000/(60*speed)))});
    assert.equal(await worker.evaluate(()=>self.layout),mode==="worker-wide-cells"?"RGBA":"R8");
    const result=await page.evaluate(()=>window.trace);
    if(fields){
      result.fields=await worker.evaluate(()=>self.fieldSamples);
      const ticks=Array.from({length:steps},(_,i)=>i+1).filter(k=>k===1 || k===steps || k%period===0);
      assert.deepEqual(result.fields.map(v=>v.k),ticks);
      for(const {k,burns,ids} of result.fields){
        const [step,cells,fire]=result.input[k-1].split(",").map(Number);
        assert.deepEqual([k,ids,burns],[step,cells,fire],"GPU input mismatch at "+k);
      }
    }
    assert.equal(result.rng.length,steps);
    assert.equal(result.wind.length,steps);
    assert.equal(result.stats.length,Math.floor(steps/3000));
    assert(result.wind.every((r,i)=>r.startsWith((i+1)+",")),"wind reply order");
    if(rates){
      assert.equal(result.input.length,steps);
      assert.equal(result.grid.length,Math.ceil(steps/3000));
      assert(result.grid.every((v,i)=>v.startsWith(Math.min(steps,(i+1)*3000)+",")));
      assert.equal(result.elapsed.length,steps);
      assert(result.elapsed.every(ms=>Number.isFinite(ms) && ms>=0));
    }
    result.retries=retries;
    return result;
  }finally{await page.close();}
}
async function main(){
  assert.match(sha,/^[a-f0-9]{40}$/);
  assert(Number.isInteger(steps) && steps>0);
  const args=process.argv.slice(4).filter(a=>a!=="--rates" && a!=="--isolate" && a!=="--linear" && a!==fields);
  const sizes=args.length?args.map(Number):[300,450];
  assert(sizes.every(n=>n===300 || n===450));
  const browser=await chromium.launch({channel:"msedge",headless:true});
  try{
    let failed=false;
    const probe=await browser.newPage();
    const gpu=await probe.evaluate(()=>{
      const gl=document.createElement("canvas").getContext("webgl2");
      return gl.getParameter(gl.getExtension("WEBGL_debug_renderer_info").UNMASKED_RENDERER_WEBGL);
    });
    console.log(JSON.stringify({sha,gpu,version:browser.version(),linear}));
    assert(!/swiftshader|llvmpipe|software|basic render/i.test(gpu));
    await probe.close();
    for(const size of sizes){
      let first;
      const runs=isolate?[[1,"normal"],[1,"hidden"],[10,"hidden"],[10,"normal"],[1,"normal"]]
        .map(([speed,display])=>["worker-aligned",speed,display]):
        rates?[1,5,10].map(speed=>["worker-aligned",speed]):
        ["worker-wide-cells","worker-aligned","worker-wide-cells","worker-aligned"].map(mode=>[mode,10]);
      for(const [path,speed,presentation="normal"] of runs){
        const mode=linear?"worker-linear":path;
        const result=await replay(browser,mode,size,speed,presentation);
        first??=result;
        const mismatches={};
        if(fields)for(const key of ["velocity","pressure","projected"]){
          const i=result.fields.findIndex((v,j)=>v[key]!==first.fields[j][key]);
          if(i>=0){
            failed=true;
            mismatches[key]=[result.fields[i].k,first.fields[i][key],result.fields[i][key]];
          }
        }
        for(const key of rates?["input","wind","rng","stats","grid"]:["rng","wind","stats"]){
          const i=result[key].findIndex((v,j)=>v!==first[key][j]);
          if(i>=0){
            failed=true;
            const tick=key==="grid" || key==="stats"?Math.min(steps,(i+1)*3000):i+1;
            mismatches[key]=[tick,first[key][i].slice(0,90),result[key][i].slice(0,90)];
          }
        }
        const summary={size,mode,speed,presentation,presents:result.presents,steps,mismatches,retries:result.retries,final:result.rng.at(-1)};
        if(rates){
          if(fields)summary.fields={period,count:result.fields.length,last:result.fields.at(-1)};
          summary.grid=result.grid;
          summary.maxMs=result.elapsed.reduce((a,b)=>Math.max(a,b),0);
          if(Object.keys(mismatches).length){
            const tick=Math.min(...Object.values(mismatches).map(v=>v[0]));
            const windowAt=r=>r.elapsed.slice(Math.max(0,tick-4),tick+1).map((ms,j)=>{
              const k=Math.max(0,tick-4)+j;
              return [k+1,ms,r.input[k],r.wind[k],r.rng[k]];
            });
            summary.context=[windowAt(first),windowAt(result)];
          }
        }
        console.log(JSON.stringify(summary));
      }
    }
    assert(!failed,"replay mismatch");
  }finally{await browser.close();}
}
main().catch(e=>{console.error(e);process.exitCode=1;});
