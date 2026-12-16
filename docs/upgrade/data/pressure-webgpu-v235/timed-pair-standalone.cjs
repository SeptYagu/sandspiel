"use strict";
// Hardware diagnostic only. Isolated localhost, no profile/settings changes,
// no network calls to game or elsewhere, no timing claim from fallback.
const fs=require("node:fs"),path=require("node:path"),zlib=require("node:zlib");
const {chromium}=require(process.env.DOT_PLAYWRIGHT||"playwright");
const here=f=>path.join(__dirname,f);
const shaders=["baseline.wgsl","pressure-tile-5.wgsl"].map(x=>fs.readFileSync(here(x),"utf8"));
const rows=JSON.parse(zlib.gunzipSync(fs.readFileSync(here("checks.json.gz"))));
const cases=rows.filter(r=>r.w===r.h&&(r.w===300||r.w===450));
if(cases.length!==2)throw Error("Expected two dense controls");
(async()=>{
 const luid=process.argv[2];
 if(!/^\d+,\d+$/.test(luid||""))throw Error("Explicit adapter required");
 const b=await chromium.launch({channel:"msedge",headless:true,args:["--use-angle=d3d11","--use-adapter-luid="+luid]});
 try {
  const p=await b.newPage(),origin="http://localhost:43434/";
  await p.route("**/*",r=>r.request().url()===origin?r.fulfill({body:"<title>Paired pressure diagnostic</title>",contentType:"text/html"}):r.abort());
  await p.goto(origin);
  const out=await p.evaluate(async({shaders,cases})=>{
   const gl=document.createElement("canvas").getContext("webgl2");
   const ext=gl?.getExtension("WEBGL_debug_renderer_info");
   const reference=ext&&gl.getParameter(ext.UNMASKED_RENDERER_WEBGL);
   if(!/Intel.*UHD Graphics 630/i.test(reference||""))return {unavailable:"host WebGL adapter mismatch",reference};
   const adapter=await navigator.gpu?.requestAdapter({powerPreference:"low-power"});
   if(!adapter)return {unavailable:"WebGPU adapter"};
   const i=adapter.info, card={vendor:i.vendor,architecture:i.architecture,device:i.device,description:i.description,fallback:i.isFallbackAdapter??adapter.isFallbackAdapter??null};
   if(card.fallback!==false||!card.vendor?.toLowerCase().includes("intel"))return {unavailable:"verified non-fallback Intel adapter",card};
   if(!adapter.features.has("timestamp-query"))return {unavailable:"GPU timestamp-query is not exposed by the normal browser",card};
   const dev=await adapter.requestDevice({requiredFeatures:["timestamp-query"]});
   const decode=s=>Uint8Array.from(atob(s),c=>c.charCodeAt(0));
   function summary(t){const sorted=t.slice().sort((a,b)=>a-b);
    return {p50_ms:sorted[Math.ceil(.5*sorted.length)-1],p95_ms:sorted[Math.ceil(.95*sorted.length)-1]};}
   try{
    const pipeline=[];
    for(const shader of shaders){
     const module=dev.createShaderModule({code:shader});
     const errs=(await module.getCompilationInfo()).messages.filter(m=>m.type==="error");
     if(errs.length)throw Error(errs.map(m=>m.message).join("; "));
     pipeline.push(await dev.createComputePipelineAsync({layout:"auto",compute:{module,entryPoint:"solve"}}));
    }
    const result=[];
    for(const row of cases){
     const pressure=decode(row.pressure),diff=decode(row.divergence);
     const unit=GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_SRC|GPUBufferUsage.COPY_DST;
     const make=(size,usage)=>dev.createBuffer({size,usage});
     const initial=make(pressure.length,GPUBufferUsage.COPY_DST|GPUBufferUsage.COPY_SRC);
     const div=make(diff.length,GPUBufferUsage.STORAGE|GPUBufferUsage.COPY_DST);
     const a=make(pressure.length,unit), b=make(pressure.length,unit);
     const grid=make(16,GPUBufferUsage.UNIFORM|GPUBufferUsage.COPY_DST);
     dev.queue.writeBuffer(initial,0,pressure);dev.queue.writeBuffer(div,0,diff);
     dev.queue.writeBuffer(grid,0,new Uint32Array([row.w,row.h,Math.ceil(row.w/2),0]));
     const qs=dev.createQuerySet({type:"timestamp",count:2});
     const resolved=make(16,GPUBufferUsage.QUERY_RESOLVE|GPUBufferUsage.COPY_SRC);
     const timeRead=make(16,GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ);
     const dataRead=make(pressure.length,GPUBufferUsage.COPY_DST|GPUBufferUsage.MAP_READ);
     const pairs=pipeline.map(p=>[[a,b],[b,a]].map(([src,dst])=>dev.createBindGroup({layout:p.getBindGroupLayout(0),entries:[grid,src,div,dst].map((buffer,binding)=>({binding,resource:{buffer}}))})));
     async function run(arm,verify){
      const enc=dev.createCommandEncoder();
      enc.copyBufferToBuffer(initial,0,a,0,a.size);
      for(let k=0;k<5;k++){
       const timestampWrites=k===0?{querySet:qs,beginningOfPassWriteIndex:0}:k===4?{querySet:qs,endOfPassWriteIndex:1}:undefined;
       const pass=enc.beginComputePass(timestampWrites?{timestampWrites}:{});
       pass.setPipeline(pipeline[arm]);pass.setBindGroup(0,pairs[arm][k&1]);
       pass.dispatchWorkgroups(Math.ceil(row.w/16),Math.ceil(row.h/16));pass.end();
      }
      enc.resolveQuerySet(qs,0,2,resolved,0);enc.copyBufferToBuffer(resolved,0,timeRead,0,16);
      if(verify)enc.copyBufferToBuffer(b,0,dataRead,0,b.size);
      dev.queue.submit([enc.finish()]);
      await timeRead.mapAsync(GPUMapMode.READ);
      const [start,end]=new BigUint64Array(timeRead.getMappedRange());
      const ms=Number(end-start)/1e6;timeRead.unmap();
      if(end<=start||!Number.isFinite(ms))throw Error("Invalid GPU interval");
      if(verify){
       await dataRead.mapAsync(GPUMapMode.READ);
       const hash=Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",dataRead.getMappedRange())),x=>x.toString(16).padStart(2,"0")).join("");
       dataRead.unmap();if(hash!==row.expected.at(-1))throw Error("Exact pressure mismatch "+row.w+" arm "+arm);
      }
      return ms;
     }
     try {
      await run(0,true);await run(1,true);
      for(let k=0;k<3;k++){await run(k%2,false);await run(1-k%2,false);}
      const raw=[];
      for(let k=0;k<15;k++){
       const first=k%2,last=1-first,r=[];
       r[first]=await run(first,k===14);r[last]=await run(last,k===14);
       raw.push(r);
      }
      result.push({size:row.w,unit:"GPU milliseconds / 25 Jacobi passes only",baseline:summary(raw.map(x=>x[0])),interior:summary(raw.map(x=>x[1])),raw_ms:raw});
     }finally{qs.destroy();for(const c of [a,b,initial,div,grid,resolved,timeRead,dataRead])c.destroy();}
    }
    return {kind:"isolated pressure-only GPU intervals, not whole-game 5x/10x",reference,card,result};
   }finally{dev.destroy();}
  },{shaders,cases});
  console.log(JSON.stringify({browser:b.version(),...out}));
  if(out.unavailable)process.exitCode=2;
 }finally{await b.close();}
})().catch(e=>{console.error(e.message);process.exitCode=1;});
