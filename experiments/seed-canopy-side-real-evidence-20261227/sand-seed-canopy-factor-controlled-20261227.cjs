/* Independent real native canopy lodging/physical path controls.
   Path-control Seed is initially supplied directly at the geometrically
   open diagonal (no injected motion, no candidate engine change). */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto"),sha=b=>crypto.createHash("sha256").update(b).digest("hex");
const engines={
 stock:['sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm','87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'],
 mite:['sand-natural-arrival-run-52092129505/natural-arrival-factor-mite/actual.wasm','a6cc82a7e075a3f8037596d391716413c02ac335f93eb94a3ea691b355eadb31']
};
const path=process.env.SAND_RESEARCH_WASM,wanted=process.env.EXPECT_WASM_SHA;assert(path&&/^[0-9a-f]{64}$/.test(wanted||"")&&["off","canopy","both"].includes(process.argv[2]));const wasm=fs.readFileSync(path);assert.equal(sha(wasm),wanted);
const mod=new WebAssembly.Module(wasm),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name)}}
const e=new WebAssembly.Instance(mod,imports).exports,n=17,at=(x,y)=>x*n+y;
function vec(u,name){const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l))}finally{e.__wbindgen_free(p,l*4,4)}}
function ev(a){return a.slice(1).reduce((x,y,i)=>x+(i%3===0?0:y),0)}
const stops=[0,1,8,16,32,64,128];
function trial(depth,flip,rnd,mode){
 const u=e.universe_new(n,n),x=8,side=flip?9:7,rootY=12,top=rootY-depth,original=at(x,top-1),diag=at(side,top),root=at(x,rootY),landing=at(side,rootY),remote=at(1,1),dry=mode==='path-dry';
 try{
  let g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);
  for(let j=0;j<n*n;j++)g.set([1,0,0,0],4*j);
  for(let y=top;y<rootY;y++)g.set([11,70,17,0],at(x,y)*4);
  g.set([22,5,depth===1?3:0,0],root*4);
  g.set([22,5,dry?0:3,0],landing*4);
  g.set([22,3,dry?3:0,0],remote*4);
  if(mode!=='canopy-closed')for(let y=top-1;y<rootY;y++)g.set([0,0,0,0],at(side,y)*4);
  g.set([0,0,0,0],(original-1)*4); // actual overhead air, cannot open sealed opposite side
  const start=mode==='path-wet'||mode==='path-dry'?diag:original;
  g.set([19,30,17,0],start*4);
  e.universe_seed_initial_simulation(u,rnd);e.universe_restore_simulation_ticks(u,0);
  new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  const stock=vec(u,"ecology_stats").slice(25,27),snaps=[];
  let t=0;
  for(const stop of stops){
   while(t<stop){e.universe_tick(u);t++}
   const a=vec(u,"ecology_stats"),arr=vec(u,"natural_colony_arrivals"),germ=vec(u,"grass_germination_observation"),grassBirth=vec(u,"grass_seed_birth_observation"),park=vec(u,"shared_bed_checkpoint"),rng=vec(u,"simulation_random_state");
   assert.deepEqual(a.slice(25,27),stock);assert.equal(ev(grassBirth),0); // all initial grass still young
   const q=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),pos=[];
   for(let i=0;i<n*n;i++)if(q[i*4]===19)pos.push(i);
   const parked=[];for(let j=0;j<park.length;j+=3)if((park[j+1]&255)===19)parked.push(park[j]);
   const read=i=>[q[i*4],q[i*4+1],q[i*4+2]];
   snaps.push({tick:stop,visible:pos,parked,actualGerm:ev(germ),naturalArr:arr.slice(2),landing:read(landing),host:read(original+1),root:read(root),gridSHA:sha(Buffer.from(q)),rng});
  }
  return {stock,start,original,diag,landing,snaps};
 }finally{e.__wbg_universe_free(u,0)}
}
const MAX=64,modeList=['canopy-open','canopy-closed','path-wet','path-dry'];
for(const depth of [1,2,5,9])for(const flip of [false,true]){
 const seal=crypto.createHash("sha256"),rows=[],counts=Object.fromEntries(modeList.map(m=>[m,{actualGerm:0,seedRemainedAtOriginal:0,actualParked:0,otherVisibleLocation:0,actualNaturalArrivalUnexpected:0,terminalWetBed:0,terminalDryBed:0,other:0}]));
 let stock=null;
 for(let seed=1;seed<=MAX;seed++)for(const mode of modeList){
  const r=trial(depth,flip,seed,mode);if(!stock)stock=r.stock;assert.deepEqual(r.stock,stock);const last=r.snaps.at(-1),x=counts[mode],anyArr=last.naturalArr.reduce((a,b)=>a+b,0)>0;
  x.actualNaturalArrivalUnexpected+=Number(anyArr);x.actualGerm+=Number(last.actualGerm>0&&!anyArr);
  x.seedRemainedAtOriginal+=Number(last.visible.includes(r.original)&&!anyArr);x.actualParked+=Number(last.parked.length>0&&!anyArr);
  x.otherVisibleLocation+=Number(last.visible.length>0&&!last.visible.includes(r.original)&&!anyArr);
  x.terminalWetBed+=Number(last.landing[0]===22&&last.landing[1]>0&&last.landing[2]>0);
  x.terminalDryBed+=Number(last.landing[0]===22&&last.landing[2]===0);
  x.other+=Number(!last.actualGerm&&!last.parked.length&&!last.visible.length);
  rows.push({seed,mode,start:r.start,original:r.original,diag:r.diag,landing:r.landing,snaps:r.snaps});seal.update(JSON.stringify(rows.at(-1)));
 }
 console.log(JSON.stringify({engine:process.argv[2],wasmSha256:wanted,depth,flip,seedRange:[1,MAX],stock,counts,completeActualRows:rows,stateRngSeal:seal.digest("hex")}));
}