const assert=require("node:assert/strict");
const {readFileSync,writeFileSync,realpathSync}=require("node:fs");
const {createHash}=require("node:crypto");
const {chromium}=require("playwright");
const [before,next,live,result,portArg]=process.argv.slice(2);
const paths=[before,next,live].map(p=>realpathSync(p));
const files=paths.map(p=>readFileSync(p));
const digests=files.map(b=>createHash("sha256").update(b).digest("hex"));
assert(digests[0]!==digests[1]);
const host="http://127.0.0.1:"+portArg;
(async()=>{
 const browser=await chromium.launch({args:["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
 try {
  let blocked=0;
  const software=await browser.newContext({serviceWorkers:"block"});
  await software.route("**/*",r=>{blocked++;return r.abort();});
  const isolated=await software.newPage();
  await isolated.goto("about:blank");
  const receipt=await isolated.evaluate(({bytes})=>{
   const require=(x,m)=>{if(!x)throw Error(m);};
   const bind=raw=>{
    const m=new WebAssembly.Module(new Uint8Array(raw));
    const imports={};
    for(const {module,name,kind} of WebAssembly.Module.imports(m)){
      require(kind==="function","unexpected wasm host dependency");
      (imports[module]??={})[name]=()=>{throw Error("unexpected host call "+name);};
    }
    return new WebAssembly.Instance(m,imports).exports;
   };
   const exports=bytes.map(bind);
   const setup=(w,n,p,seed)=>{
     const u=w.universe_new(n,n);
     w.universe_seed_initial_simulation(u,seed);w.universe_restore_simulation_ticks(u,3*9600);
     w.universe_confirm_calm_wind(u);
     if(p==="empty")return u;
     const view=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
     const put=(x,y,s,a=0,b=0)=>view().set([s,a,b,0],(x*n+y)*4);
     const age=new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
     for(let x=0;x<n;x++){
       put(x,n-1,1);
       for(let y=n-8;y<n-1;y++)put(x,y,22,4,4);
       if(x%5===0)put(x,n-9,11,56,0x21);
     }
     const animal=(x,y,id)=>{
        put(x,y,id,93,0x24);age[x*n+y]=1;
        put(x+1,y,18,52,0x24);put(x,y+1,22,4,4);
     };
     if(p==="sparse")for(let i=0;i<16;i++){
       const x=3+11*i,y=5+(i*21)%(n-40);
       animal(x,y,i%5?15:24);if(i%5===0)animal(x+3,y,15);
     }
     if(p==="dense")for(let i=0;i<220;i++)animal(4+5*(i%70),6+7*Math.floor(i/70),i%17?15:24);
     return u;
   };
   const vector=(w,u,name)=>{
     const [p,len]=w["universe_"+name](u);
     try{return new Uint8Array(w.memory.buffer,p,len*4).slice();}
     finally{w.__wbindgen_free(p,len*4,4);}
   };
   const same=(a,b,tag)=>{
      require(a.length===b.length,tag+" byte length");
      for(let i=0;i<a.length;i++)if(a[i]!==b[i])throw Error(tag+" first byte mismatch "+i);
   };
   const parity=(n,p,seed)=>{
      const us=exports.map(w=>setup(w,n,p,seed)), steps=1200;
      const raw=[["cells",4],["temperatures",2],["birth_stamps",2],["burns",4]];
      const vectors=["weather_checkpoint","simulation_random_state","shared_bed_checkpoint","animal_birth_observation",
          "animal_death_observation","grass_seed_birth_observation","grass_germination_observation","ecology_stats","wind_peak_vector"];
      let c=0;
      try{
       for(let k=1;k<=steps;k++){
        for(let a=0;a<exports.length;a++){
          const w=exports[a],u=us[a];
          if(k===611){w.universe_push_undo(u);w.universe_paint(u,61,20,3,3);}
          if(k===617){require(w.universe_pop_undo(u),"native undo");w.universe_heat_brush(u,68,21,4,5);}
          w.universe_tick(u);
        }
        if(k%8)continue;
        const w=exports[0],u=us[0];
        for(let a=1;a<exports.length;a++){
          const v=exports[a],y=us[a];
          require(w.universe_simulation_ticks(u)===v.universe_simulation_ticks(y),"clock parity");
          for(const [f,b] of raw){
             same(new Uint8Array(w.memory.buffer,w["universe_"+f](u),n*n*b),
              new Uint8Array(v.memory.buffer,v["universe_"+f](y),n*n*b),[n,p,k,a,f].join("/"));
          }
          for(const f of vectors)same(vector(w,u,f),vector(v,y,f),[n,p,k,a,f].join("/"));
          c++;
        }
       }
      }finally{exports.forEach((w,j)=>w.__wbg_universe_free(us[j],0));}
      return {size:n,pattern:p,steps,exactComparisons:c,raw:raw.map(x=>x[0]),vectors};
   };
   const timing=(w,n,kind,r)=>{
     const u=setup(w,n,kind,r);
     try {
      for(let z=0;z<120;z++)w.universe_tick(u);
      const then=performance.now();
      for(let z=0;z<600;z++)w.universe_tick(u);
      const dt=performance.now()-then;
      require(Number.isFinite(dt)&&dt>0,"actual Chromium timer");
      require(w.universe_simulation_ticks(u)===3*9600+720,"actual duration tick count");
      return dt;
     }finally{w.__wbg_universe_free(u,0);}
   };
   const specs=[[300,"sparse",92069],[450,"sparse",640819],[450,"dense",923935],[300,"empty",123745]];
   const parityRows=specs.map(x=>parity(...x));
   const timingRows=specs.map(([size,pattern,seed])=>{
      // A/B and B/A, exact rebuilt stock from the same toolchain; do
      // not use historical marketplace build as a timing comparator.
      let pairsMs=[];
      for(let j=0;j<9;j++){
         const order=j%2===0?[0,1]:[1,0],m=[];
         for(const arm of order)m[arm]=timing(exports[arm],size,pattern,seed+j);
         pairsMs.push(m);
      }
      return {size,pattern,pairsMs,stepsPerTiming:600};
   });
   return {parityRows,timingRows};
  },{bytes:files.map(x=>Array.from(x))});
  assert.equal(blocked,0,"isolated WASM page requested network");
  await software.close();
  const layouts=[
    {name:"desktop",width:1280,height:840,size:450},
    {name:"portrait",width:390,height:844,size:300},
    {name:"landscape",width:883,height:412,size:450}
  ];
  const ui=[];
  for(const layout of layouts){
     const ctxt=await browser.newContext({locale:"en-US",viewport:{width:layout.width,height:layout.height},
       serviceWorkers:"block"});
     await ctxt.route("**/*",r=>new URL(r.request().url()).origin===host && ["GET","HEAD"].includes(r.request().method())?r.continue():r.abort());
     const page=await ctxt.newPage();
     const errs=[];
     page.on("pageerror",e=>errs.push(e.message));
     const url=host+(layout.size===300?"/?size=300":"/");
     await page.goto(url,{waitUntil:"domcontentloaded"});
     await page.waitForFunction(n=>window.UI&&window.u?.width()===n,layout.size,{timeout:45000});
     assert(!new URL(page.url()).searchParams.has("wind"),"default wind query was injected");
     await page.evaluate(()=>window.UI.pause());
     assert.equal(await page.locator("#ui #build-version").count(),1);
     assert.equal(await page.locator("#world-stage #build-version").count(),0);
     assert(await page.locator("#sand-canvas").isVisible());
     const shape=await page.evaluate(()=>{
        const c=document.querySelector("#sand-canvas").getBoundingClientRect(),p=document.querySelector("#ui").getBoundingClientRect();
        return {cw:c.width,ch:c.height,cl:c.left,ct:c.top,pr:p.right,pl:p.left,pt:p.top};
     });
     assert(Math.abs(shape.cw-shape.ch)<=1.01);
     if(layout.name==="portrait")assert(shape.pt>=shape.ct+shape.ch-2);
     else assert(shape.pl>=shape.cl+shape.cw-2);
     await page.locator(".element-button").filter({hasText:"Sand"}).click();
     assert((await page.locator(".element-button.selected").innerText()).includes("Sand"));
     await page.locator(".language-toggle").click();
     assert.equal((await page.locator(".element-button.selected").innerText()).trim(),"沙");
     await page.locator(".language-toggle").click();
     const edit=await page.evaluate(()=>{
       const u=window.u,s=window.species;u.reset();u.flush_undos();
       u.restore_simulation_ticks(9599);u.paint(60,60,1,s.Stone);u.push_undo();
       u.paint(80,80,1,s.Wall);u.restore_simulation_ticks(9601);
       return s.Stone;
     });
     await page.locator("#sand-canvas").evaluate(()=>document.activeElement?.blur());await page.keyboard.press("Control+z");
     assert.deepEqual(await page.evaluate(()=>[u.simulation_ticks(),u.species_at(60,60),u.species_at(80,80)]),[9599,edit,0]);
     assert.deepEqual(errs,[]);
     ui.push({...layout,defaultWindQueryOmitted:true,normalLocaleAndUndo:true,realLocalDist:true});await ctxt.close();
  }
  const o={classifierInput:"R102_BROWSER_NATIVE_ABI",exactWasmSha256:{rebuiltBaseline:digests[0],candidate:digests[1],publishedV296:digests[2]},
    parity:receipt.parityRows,timing:receipt.timingRows,ui,notRealHardwareOrBrowserFPS:true,softwarePageNoNetwork:true};
  writeFileSync(result,JSON.stringify(o,null,2)+"\n");
  console.log(JSON.stringify(o));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});

