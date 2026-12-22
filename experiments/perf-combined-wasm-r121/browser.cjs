const assert=require("node:assert/strict");
const {readFileSync,writeFileSync,realpathSync}=require("node:fs");
const {join}=require("node:path");
const {createHash}=require("node:crypto");
const {chromium}=require("playwright");
const [before,fauna,climate,combo,opening,result,portArg]=process.argv.slice(2);
const files=[before,fauna,climate,combo].map(p=>readFileSync(realpathSync(p)));
const sha=b=>createHash("sha256").update(b).digest("hex");
const digests=files.map(sha);assert.equal(new Set(digests).size,4);
const host="http://127.0.0.1:"+portArg;
const manifest=JSON.parse(readFileSync(join(opening,"manifest.json"),"utf8"));
const grounds=manifest.map(m=>{
  const cells=readFileSync(join(opening,m.label,"cells.bin"));
  const heat=readFileSync(join(opening,m.label,"heat.bin"));
  assert.equal(cells.length,4*m.size*m.size);
  assert.equal(heat.length,2*m.size*m.size);
  assert.equal(sha(cells),m.cells);assert.equal(sha(heat),m.heat);
  return {m,cells:cells.toString("base64"),heat:heat.toString("base64")};
});
(async()=>{
 const browser=await chromium.launch({args:["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
 try {
  let blocked=0;
  const software=await browser.newContext({serviceWorkers:"block"});
  await software.route("**/*",r=>{blocked++;return r.abort();});
  const isolated=await software.newPage();
  await isolated.goto("about:blank");
  const receipt=await isolated.evaluate(({bytes,grounds})=>{
   const require=(yes,message)=>{if(!yes)throw Error(message);};
   const unpack=s=>Uint8Array.from(atob(s),x=>x.charCodeAt(0));
   const bind=b64=>{
    const m=new WebAssembly.Module(unpack(b64));
    const imports={};
    for(const {module,name,kind} of WebAssembly.Module.imports(m)){
      require(kind==="function","unexpected wasm host dependency");
      (imports[module]??={})[name]=()=>{throw Error("unexpected host call "+name);};
    }
    return new WebAssembly.Instance(m,imports).exports;
   };
   const wasm=bytes.map(bind);
   const decoded=Object.fromEntries(grounds.map(({m,cells,heat})=>[m.label,{m,cells:unpack(cells),heat:unpack(heat)}]));
   const range=(w,u,name,len)=>new Uint8Array(w.memory.buffer,w["universe_"+name](u),len);
   const pack=(w,n)=>(n<<4)|w;
   const specs=[
       {key:"grass300-day",label:"grass300",n:300,offset:1504,phase:"day"},
       {key:"grass300-night",label:"grass300",n:300,offset:7040,phase:"night"},
       {key:"wet450-day",label:"wet450",n:450,offset:720,phase:"day"},
       {key:"wet450-night",label:"wet450",n:450,offset:7960,phase:"night"},
       {key:"grass300-mixed",label:"grass300",n:300,offset:7040,phase:"mixed",addSparse:true},
       {key:"wet450-mixed",label:"wet450",n:450,offset:7960,phase:"mixed",addSparse:true},
       {key:"empty300",n:300,tick:1504,rng:2582004,phase:"control"},
       {key:"active450",n:450,tick:30*9600+7784,rng:4502906,phase:"control"},
       {key:"dense450",n:450,tick:3*9600,rng:923935,phase:"control",addDense:true},
   ];
   const setup=(w,s)=>{
     const n=s.n,area=n*n,u=w.universe_new(n,n);
     const place=decoded[s.label];
     const start=place?place.m.ticks+s.offset:s.tick;
     w.universe_seed_initial_simulation(u,place?place.m.rng:s.rng);
     w.universe_restore_simulation_ticks(u,start);
     w.universe_confirm_calm_wind(u);
     const cells=range(w,u,"cells",4*area);
     const heat=range(w,u,"temperatures",2*area);
     if(place){cells.set(place.cells);heat.set(place.heat);}
     if(s.addSparse) {
       const cols=[9,25,41,57,73,89,105,121,137,153,169,185,201,217,233,249];
       const t=new DataView(heat.buffer,heat.byteOffset,heat.byteLength);
       for(const [j,x] of cols.entries()){
         const first=Array.from({length:n},(_,y)=>y).find(y=>cells[(x*n+y)*4]===22);
         require(first!==undefined&&first>16,s.key+"/real ordinary mineral floor");
         let y=first-8;
         while(y>0&&cells[(x*n+y)*4]!==0)y--;
         require(y>0,s.key+"/real air slot");
         const id=j%5===0?24:15;
         const pos=x*n+y;
         cells.set([id,87,pack(3,2),0],pos*4);
         t.setInt16(pos*2,19,true);
       }
     }
     if(s.key==="active450"){
       const t=new DataView(heat.buffer,heat.byteOffset,heat.byteLength);
       const k=[[3,110,0,29],[20,110,128,7],[21,110,19,-4],[9,110,0,-2],[22,4,3,22],
                [23,pack(3,4),12,22],[18,40,pack(1,1),18],[8,110,0,680],[13,110,0,17],
                [1,110,0,16],[4,110,0,16],[0,0,0,16]];
       const put=(x,y,id,ra,rb,temp)=>{
          const i=x*n+y;cells.set([id,ra,rb,0],i*4);t.setInt16(i*2,temp,true);
       };
       for(let x=0;x<n;x++){
         const roof=36+(x%13);put(x,roof,13,110,0,20);
         for(let y=roof+1;y<n-1;y++)put(x,y,...k[(Math.floor(x/4)+Math.floor(y/16))%12]);
         put(x,n-1,1,110,0,20);
       }
     }
     if(s.addDense){
       const t=new DataView(heat.buffer,heat.byteOffset,heat.byteLength);
       for(let j=0;j<180;j++){
         const x=6+6*(j%66), y=6+7*Math.floor(j/66);
         const q=[[0,0,j%17?15:24,93,pack(4,2)],[1,0,18,52,pack(4,2)],[0,1,22,4,4]];
         for(const [dx,dy,id,a,b] of q){
           const i=(x+dx)*n+y+dy;cells.set([id,a,b,0],i*4);t.setInt16(2*i,20,true);
         }
       }
     }
     return {u,start};
   };
   const vector=(w,u,name)=>{
     const [p,len]=w["universe_"+name](u);
     try{return new Uint8Array(w.memory.buffer,p,len*4).slice();}
     finally{w.__wbindgen_free(p,len*4,4);}
   };
   const equal=(a,b,tag)=>{
      require(a.length===b.length,tag+" byte length");
      // Uint32 comparison for the exact bytes, including a possible short tail.
      let i=0;
      if(((a.byteOffset|b.byteOffset)&3)===0){
       const limit=a.length>>>2;
       const aa=new Uint32Array(a.buffer,a.byteOffset,limit),bb=new Uint32Array(b.buffer,b.byteOffset,limit);
       for(;i<limit;i++)if(aa[i]!==bb[i]){
          for(let j=i*4;j<i*4+4;j++)if(a[j]!==b[j])throw Error(tag+" first byte "+j);
       }
       i*=4;
      }
      for(;i<a.length;i++)if(a[i]!==b[i])throw Error(tag+" first byte "+i);
   };
   const animals=(w,u,n)=>{
     const raw=range(w,u,"cells",4*n*n);
     let count=0,lo=n,hi=-1;
     for(let i=0;i<n*n;i++)if(raw[i*4]===15||raw[i*4]===24){
       count++;let y=i%n;lo=Math.min(y,lo);hi=Math.max(y,hi);
     }
     return {count,span:count?(hi-lo+1):0};
   };
   const parity=s=>{
      const us=wasm.map(w=>setup(w,s)),steps=1200,raw=[["cells",4],["temperatures",2],["birth_stamps",2],["burns",4]];
      const every=["simulation_random_state","weather_checkpoint","shared_bed_checkpoint"];
      const interval=["animal_birth_observation","animal_death_observation","grass_seed_birth_observation",
          "grass_germination_observation","ecology_stats","natural_colony_arrivals","water_flow_observation",
          "grass_mineral_flow_observation","wind_peak_vector"];
      try{
       for(const [i,o] of us.entries()){
          wasm[i].universe_start_water_flow_observation(o.u);wasm[i].universe_start_grass_mineral_flow_observation(o.u);
       }
       let everyChecks=0,intervalChecks=0,animalSamples=[];
       for(let k=0;k<=steps;k++){
        if(k)for(let i=0;i<wasm.length;i++){
          const w=wasm[i],u=us[i].u;
          if(k===611){w.universe_push_undo(u);w.universe_paint(u,61,20,3,3);}
          if(k===617){require(w.universe_pop_undo(u),"actual native undo");w.universe_heat_brush(u,68,21,4,5);}
          w.universe_tick(u);
        }
        const w=wasm[0],u=us[0].u;
        if([0,120,400,720,1200].includes(k)) animalSamples.push({step:k,...animals(w,u,s.n)});
        for(let i=1;i<wasm.length;i++){
          const v=wasm[i],q=us[i].u,tag=[s.key,k,i].join("/");
          require(w.universe_simulation_ticks(u)===v.universe_simulation_ticks(q),tag+"/actual clock");
          for(const [f,b] of raw)equal(range(w,u,f,s.n*s.n*b),range(v,q,f,s.n*s.n*b),tag+"/"+f);
          for(const f of every)equal(vector(w,u,f),vector(v,q,f),tag+"/"+f);
          everyChecks++;
          if(k%8===0){for(const f of interval)equal(vector(w,u,f),vector(v,q,f),tag+"/"+f);intervalChecks++;}
        }
       }
       return {case:s.key,size:s.n,steps,everyChecks,intervalChecks,start:us[0].start,raw:raw.map(v=>v[0]),every,interval,animalSamples};
      }finally{wasm.forEach((w,i)=>w.__wbg_universe_free(us[i].u,0));}
   };
   const time=(w,s)=>{
      const {u,start}=setup(w,s);
      try{
       for(let k=0;k<120;k++)w.universe_tick(u);
       const a=performance.now();
       for(let k=0;k<600;k++)w.universe_tick(u);
       const elapsed=performance.now()-a;
       require(elapsed>0&&Number.isFinite(elapsed),"Chromium interval missing");
       require(w.universe_simulation_ticks(u)===start+720,"timed actual 600 passes");
       return elapsed;
      }finally{w.__wbg_universe_free(u,0);}
   };
   const parityRows=specs.map(parity);
   const timingRows=specs.map(s=>{
     const pairsMs=[];
     const seq=[[0,1,3,2],[1,2,0,3],[2,3,1,0],[3,0,2,1]];
     const orders=seq.concat(seq.map(x=>x.slice().reverse()));
     for(const order of orders){
       const row=[];
       for(const i of order)row[i]=time(wasm[i],s);
       pairsMs.push(row);
     }
     return {case:s.key,size:s.n,phase:s.phase,pairsMs,orders,stepsPerTiming:600};
   });
   return {parityRows,timingRows,noMeasuredRender:true};
  },{bytes:files.map(x=>x.toString("base64")),grounds});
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
  const out={classifierInput:"R121_FOUR_RELEASE_WASM",exactWasmSha256:{stock:digests[0],fauna:digests[1],climate:digests[2],combo:digests[3]},
    parity:receipt.parityRows,timing:receipt.timingRows,ui,softwarePageNoNetwork:true,
    actualPerTickParity:true,noMeasuredRender:receipt.noMeasuredRender,notPhysicalHardwareOrRelease:true,
    generatedInputs:manifest};
  writeFileSync(result,JSON.stringify(out,null,2)+"\n");
  console.log("R121_BROWSER "+JSON.stringify({parity:out.parity,timingCases:out.timing.map(t=>t.case),ui}));
 }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
