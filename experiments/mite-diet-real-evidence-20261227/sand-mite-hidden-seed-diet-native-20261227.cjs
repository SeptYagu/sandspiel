/* Actual native hidden-seed food selection. The seed parks via the real engine
   at tick 1, never via restoring a synthetic shared-bed record. Tick 8
   executes the actual hungry grazer's choice, with owned host and pool intact. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto"),sha=b=>crypto.createHash("sha256").update(b).digest("hex");
const engines={
 stock:['sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm','87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'],
 mite:['sand-natural-arrival-run-52092129505/natural-arrival-factor-mite/actual.wasm','a6cc82a7e075a3f8037596d391716413c02ac335f93eb94a3ea691b355eadb31']
};
const [path,wanted]=engines[process.argv[2]]||[];assert(path);const wasm=fs.readFileSync(path);assert.equal(sha(wasm),wanted);
const mod=new WebAssembly.Module(wasm),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name)}}
const e=new WebAssembly.Instance(mod,imports).exports,n=11,at=(x,y)=>x*n+y,mid=at(5,5);
const W=r=>r&15,N=r=>r>>>4,ready=(e,r)=>e>=72&&W(r)>0&&N(r)>0;
function vec(u,name){const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4)}}
const parents=[{id:'ready48-w1n0',E:48,r:1},{id:'ready60-dry',E:60,r:0}],alts=[11,18],modes=['hidden','sated-hidden','isolated-seed-control'];
function trial(alt,p,flip,rnd,mode){
 const u=e.universe_new(n,n),host=at(flip?4:6,5),a=at(flip?6:4,5),seed=host-1,isolated=at(1,1);
 try{let g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let i=0;i<n*n;i++)g.set([1,0,0,0],4*i);
  g.set([15,mode==='sated-hidden'?100:p.E,p.r,0],mid*4);
  g.set([11,80,34,0],host*4);g.set([22,6,0,0],(host+1)*4);
  for(let q of [seed-n,seed+n,seed-1,seed])g.set([0,0,0,0],q*4);
  g.set([19,30,17,0],(mode==='isolated-seed-control'?isolated:seed)*4);
  g.set([alt,alt===11?80:30,34,0],a*4);
  g.set(alt===11?[22,6,0,0]:[23,96,0,0],(a+1)*4);
  e.universe_seed_initial_simulation(u,rnd);e.universe_restore_simulation_ticks(u,0);
  new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  const ledger=()=>vec(u,"ecology_stats").slice(25,27),initial=ledger();
  const getGrid=()=>new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);
  const snap=()=>{let q=getGrid();return [mid,host,a,seed,isolated].map(i=>Array.from(q.slice(i*4,i*4+4)))};
  e.universe_tick(u);const first=vec(u,"shared_bed_checkpoint");assert.deepEqual(ledger(),initial);
  if(mode==='isolated-seed-control')assert.equal(first.length,0);
  else{assert.equal(first.length,3);assert.equal(first[0],host);assert.equal(first[1]&255,19);assert.equal((first[1]>>>16)&255,17);assert.notEqual(first[2]>>>16,0)}
  for(let t=2;t<=7;t++)e.universe_tick(u);
  const pre=snap(),before=vec(u,"shared_bed_checkpoint"),preGrid=sha(Buffer.from(getGrid()));assert.deepEqual(ledger(),initial);
  assert.deepEqual(before,first); // actual physical claim survives to feeding tick
  e.universe_tick(u);assert.equal(e.universe_simulation_ticks(u),8);
  const post=snap(),after=vec(u,"shared_bed_checkpoint");assert.deepEqual(ledger(),initial);
  assert.deepEqual(vec(u,"natural_colony_arrivals"),[0,8,0,0,0,0,0]);
  const births=vec(u,"animal_birth_observation");assert.equal(births.slice(1).reduce((x,y,i)=>x+(i%3===0?0:y),0),0);
  const g2=getGrid(),mite=[];for(let j=0;j<n*n;j++)if(g2[4*j]===15)mite.push(j);assert.equal(mite.length,1);
  const m=Array.from(g2.slice(mite[0]*4,mite[0]*4+4));
  const claimAlive=after.length===3&&(after[1]&255)===19;
  const altStored=g2.reduce((s,v,i)=>s+Number(i%4===0&&v===alt),0);
  // If alt is also grass, the host contributes the other grass count.
  const altAlive=alt===11?altStored===2:altStored===1;
  const hiddenMeal=mode==='hidden'&&before.length===3&&!claimAlive&&after.length===0&&m[1]===p.E+30&&post[1][0]===11;
  const alternativeMeal=mode==='hidden'&&claimAlive&&mite[0]===mid&&(alt===11?m[1]===p.E+24&&post[2][0]===11&&post[2][1]+24===post[1][1]:m[1]===p.E+30&&!altAlive);
  const controlHostPartial=mode==='isolated-seed-control'&&m[1]===p.E+24&&post[1][0]===11&&post[1][1]<80;
  const flags=Number(hiddenMeal)|Number(alternativeMeal)<<1|Number(claimAlive)<<2|Number(ready(m[1],m[2]))<<3|Number(controlHostPartial)<<4|Number(post[4][0]===19)<<5;
  const packed=x=>((x[0]|x[1]<<8|x[2]<<16|x[3]<<24)>>>0);
  const record=[flags,mite[0],packed(m),...pre.map(packed),...post.map(packed),...([first,before,after].flatMap(q=>q.length?q:[0,0,0]))];
  return {record,initial,preGrid,postGrid:sha(Buffer.from(g2)),rng:vec(u,"simulation_random_state"),births,first,before,after};
 }finally{e.__wbg_universe_free(u,0)}
}
const MAX=128,R=22;
for(let alt of alts)for(let p of parents)for(let flip of [false,true]){
 const raw=Buffer.alloc(MAX*3*R*4),seal=crypto.createHash("sha256"),counts={actualParked:0,actualPreFeedClaim:0,hiddenMeal:0,alternativeMeal:0,unknown:0,hiddenMealReady:0,altMealReady:0,satedClaimRetained:0,isolatedSeedRetained:0,controlHostPartial:0},examples=[];let stock;
 for(let seed=1;seed<=MAX;seed++){
  const runs=modes.map(m=>trial(alt,p,flip,seed,m));if(!stock)stock=runs[0].initial;
  for(let k=0;k<3;k++){
   let z=runs[k],q=z.record;assert.equal(q.length,R);assert.deepEqual(z.initial,stock);
   q.forEach((v,j)=>raw.writeUInt32LE(v>>>0,((seed-1)*3*R+k*R+j)*4));
   seal.update(JSON.stringify([seed,k,...q,z.preGrid,z.postGrid,z.rng,z.births]));
  }
  const [r,s,c]=runs.map(x=>x.record),f=r[0];
  counts.actualParked+=Number(runs[0].first.length===3);counts.actualPreFeedClaim+=Number(runs[0].before.length===3);
  counts.hiddenMeal+=Number(!!(f&1));counts.alternativeMeal+=Number(!!(f&2));counts.unknown+=Number(!(f&3));
  counts.hiddenMealReady+=Number((f&9)===9);counts.altMealReady+=Number((f&10)===10);
  counts.satedClaimRetained+=Number(!!(s[0]&4));counts.isolatedSeedRetained+=Number(!!(c[0]&32));counts.controlHostPartial+=Number(!!(c[0]&16));
  if(examples.length<6&&(f&1||!(f&3)))examples.push({seed,raw:r,sated:s,control:c,checks:runs.map(z=>[z.first,z.before,z.after]),grid:runs.map(z=>[z.preGrid,z.postGrid]),rng:runs.map(z=>z.rng)});
 }
 console.log(JSON.stringify({engine:process.argv[2],wasmSha256:wanted,alt,parent:p,flip,stock,seedRange:[1,MAX],modeOrder:modes,columns:["flags","miteIndex","miteCell","beforeMite","beforeHost","beforeAlt","beforeVisibleSeed","beforeIsolatedSeed","afterMite","afterHost","afterAlt","afterVisibleSeed","afterIsolatedSeed","tick1ClaimIndex","tick1ClaimCell","tick1ClaimTempBirth","preFeedClaimIndex","preFeedClaimCell","preFeedClaimTempBirth","postFeedClaimIndex","postFeedClaimCell","postFeedClaimTempBirth"],recordStrideU32:R,rawAllBase64:raw.toString("base64"),rawSHA256:sha(raw),stateRngSeal:seal.digest("hex"),counts,examples}));
}