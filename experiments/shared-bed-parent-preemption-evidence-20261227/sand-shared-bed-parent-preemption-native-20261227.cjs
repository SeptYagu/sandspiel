/* Actual native stock v330 tiny closed worlds: existing shared claim
   competes with its rooted host for ordinary finite Soil reserves.
   Independent initial reserve allocations only, no subsequent edits. */
const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto'),sha=b=>crypto.createHash('sha256').update(b).digest('hex');
const path='sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm',wanted='87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d';
const binary=fs.readFileSync(path);assert.equal(sha(binary),wanted);const mod=new WebAssembly.Module(binary),imports={};for(const {module,name,kind} of WebAssembly.Module.imports(mod)){assert.equal(kind,'function');(imports[module]??={})[name]=()=>{throw Error(name)}}
const e=new WebAssembly.Instance(mod,imports).exports,n=17,at=(x,y)=>x*n+y,W=p=>p&15,N=p=>p>>4,pack=(w,n)=>(n<<4)|w;
const vect=(u,name)=>{const [p,l]=e['universe_'+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l))}finally{e.__wbindgen_free(p,l*4,4)}};
const event=a=>a.slice(1).reduce((x,y,i)=>x+(i%3===0?0:y),0);
const setup=[{factor:'mineral',w:3,n:1},{factor:'mineral',w:3,n:2},{factor:'mineral',w:3,n:4},{factor:'water',w:1,n:3},{factor:'water',w:2,n:3},{factor:'water',w:4,n:3},{factor:'both',w:1,n:1},{factor:'control-no-mineral',w:3,n:0},{factor:'control-no-water',w:0,n:3}];
const stops=[0,1,7,8,9,16,24,32,64,128,256];
function trial(d,rnd,flip,mode){
 const u=e.universe_new(n,n),x=8,y=11,host=at(x,y),seed=at(x,y-1),bed=at(x,y+1),remote=at(flip?14:2,2);
 try{
  const g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let j=0;j<n*n;j++)g.set([1,0,0,0],4*j);
  const low=mode==='host-low';
  const hw=low&&['water','both'].includes(d.factor)?1:6;
  const hn=low&&['mineral','both'].includes(d.factor)?0:4;
  g.set([11,50,pack(hw,hn),0],host*4);g.set([19,30,pack(1,1),0],seed*4);g.set([22,d.n,d.w,0],bed*4);
  g.set([22,4-hn,6-hw,0],remote*4);
  g.set([0,0,0,0],(seed-1)*4); // true open upper cell; lateral root and bed are walls
  g.set([0,0,0,0],at(flip?9:7,y-1)*4);
  e.universe_seed_initial_simulation(u,rnd);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  e.universe_start_grass_mineral_flow_observation(u);
  const stock=vect(u,'ecology_stats').slice(25,27),snap=[];let tick=0;
  for(const t of stops){
   while(tick<t){e.universe_tick(u);tick++}
   const a=vect(u,'ecology_stats'),park=vect(u,'shared_bed_checkpoint'),germ=vect(u,'grass_germination_observation'),birth=vect(u,'grass_seed_birth_observation'),arr=vect(u,'natural_colony_arrivals'),flow=vect(u,'grass_mineral_flow_observation');
   assert.deepEqual(a.slice(25,27),stock);assert.equal(event(birth),0);assert(arr.slice(2).every(v=>!v));assert.equal(flow.length,7);
   const q=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),read=i=>Array.from(q.slice(i*4,i*4+4)),slots=[];
   for(let k=0;k<park.length;k+=3)slots.push(park.slice(k,k+3));
   snap.push({tick:t,host:read(host),bed:read(bed),source:read(seed),remote:read(remote),parked:slots,realGermination:event(germ),nativeMineralFlow:flow,natural:arr.slice(2),stateSHA256:sha(Buffer.from(q)),rng:vect(u,'simulation_random_state')});
  }
  assert(snap[1].parked.length===1&&snap[1].parked[0][0]===host,'all initial shared claims genuine');
  return {stock,hostInitial:[hw,hn],bedInitial:[d.w,d.n],snap};
 }finally{e.__wbg_universe_free(u,0)}
}
for(const d of setup){
 const rows=[],summary={};for(const mode of ['host-low','host-ready'])summary[mode]={germ:0,atTick8Germ:0,atTick8RootMineralDraw:0,atTick8BedDry:0,atTick8BedMineralZero:0,terminalPending:0};
 for(const flip of [false,true])for(let seed=1;seed<=64;seed++){
  const a=trial(d,seed,flip,'host-low'),b=trial(d,seed,flip,'host-ready');assert.deepEqual(a.stock,b.stock);
  for(const [mode,r] of [['host-low',a],['host-ready',b]]){
   const q=r.snap.find(x=>x.tick===8),l=r.snap.at(-1),s=summary[mode];
   s.germ+=Number(l.realGermination>0);s.atTick8Germ+=Number(q.realGermination>0);s.atTick8RootMineralDraw+=q.nativeMineralFlow[3];
   s.atTick8BedDry+=Number(q.bed[0]===22&&q.bed[2]===0);s.atTick8BedMineralZero+=Number(q.bed[0]===22&&q.bed[1]===0);s.terminalPending+=Number(l.parked.some(x=>(x[1]&255)===19));
   rows.push({mode,flip,seed,...r});
  }
 }
 console.log(JSON.stringify({factor:d.factor,bed:[d.w,d.n],wasmSha256:wanted,worldCount:rows.length,summary,rows}));
}
