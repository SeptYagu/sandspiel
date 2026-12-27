/* Independent new actual-WASM feeding choice experiment.
  All records from native universe_tick; finite exact fixture W/N.
  This is not a new engine, no injected meal, no candidate priority code. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto"),sha=b=>crypto.createHash("sha256").update(b).digest("hex");
const engines={
 stock:['sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm','87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'],
 mite:['sand-natural-arrival-run-52092129505/natural-arrival-factor-mite/actual.wasm','a6cc82a7e075a3f8037596d391716413c02ac335f93eb94a3ea691b355eadb31']
};
const [path,wanted]=engines[process.argv[2]]||[];assert(path);
const wasm=fs.readFileSync(path);assert.equal(sha(wasm),wanted);
const mod=new WebAssembly.Module(wasm),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name)}}
const e=new WebAssembly.Instance(mod,imports).exports,n=11,at=(x,y)=>x*n+y,mid=at(5,5);
const W=r=>r&15,N=r=>r>>>4;
const specs=[
 {id:'seed-rich-grass',seed:19,seedReserve:17,alt:11,altEnergy:80,altReserve:34,soil:[22,3,0,0]},
 {id:'seed-poor-grass',seed:19,seedReserve:0,alt:11,altEnergy:80,altReserve:0,soil:[22,0,0,0]},
 {id:'seed-weak-grass',seed:19,seedReserve:17,alt:11,altEnergy:45,altReserve:34,soil:[22,3,0,0]},
 {id:'seed-rich-fungus',seed:19,seedReserve:17,alt:18,altEnergy:30,altReserve:34,soil:[23,50,0,0]},
 {id:'seed-rich-leaf',seed:19,seedReserve:17,alt:28,altEnergy:80,altReserve:34,soil:[27,80,67,0]},
 {id:'seed-tree-seed',seed:19,seedReserve:17,alt:25,altEnergy:30,altReserve:17,soil:[22,3,0,0]},
 {id:'tree-seed-rich-grass',seed:25,seedReserve:17,alt:11,altEnergy:80,altReserve:34,soil:[22,3,0,0]},
 {id:'tree-seed-rich-fungus',seed:25,seedReserve:17,alt:18,altEnergy:30,altReserve:34,soil:[23,50,0,0]}
];
const parents=[{id:'hungry40-w1n0',E:40,r:1},{id:'ready48-w1n0',E:48,r:1},{id:'ready60-dry',E:60,r:0},{id:'ready60-w1n1',E:60,r:17}];
const modes=['dual','seedOnly','altOnly','sated'];
function vec(u,name){const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4)}}
function trial(s,p,flip,seed,mode){
 const u=e.universe_new(n,n),S=at(flip?6:4,5),A=at(flip?4:6,5);
 try{
  const g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let i=0;i<n*n;i++)g.set([1,0,0,0],4*i);
  g.set([15,mode==='sated'?100:p.E,p.r,0],mid*4);
  // Absent-food controls retain exactly the structural mineral and reserve
  // as ordinary unedible soil. No extra nutritional credit.
  g.set(mode==='altOnly'?[22,1+N(s.seedReserve),W(s.seedReserve),0]:[s.seed,30,s.seedReserve,0],S*4);
  g.set(mode==='seedOnly'?[22,1+N(s.altReserve),W(s.altReserve),0]:[s.alt,s.altEnergy,s.altReserve,0],A*4);
  g.set([22,3,0,0],(S+1)*4);g.set(s.soil,(A+1)*4);
  if(s.alt===28){g.set([26,80,67,0],(A+2)*4);g.set([22,3,3,0],(A+3)*4)}
  e.universe_seed_initial_simulation(u,seed);
  e.universe_restore_simulation_ticks(u,7);
  new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  const before=vec(u,"ecology_stats").slice(25,27);
  e.universe_tick(u);assert.equal(e.universe_simulation_ticks(u),8);
  const q=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),read=i=>Array.from(q.slice(i*4,i*4+4));
  const after=vec(u,"ecology_stats").slice(25,27);assert.deepEqual(after,before);
  assert.deepEqual(vec(u,"natural_colony_arrivals"),[7,8,0,0,0,0,0]);
  const b=vec(u,"animal_birth_observation");assert.equal(b.slice(1).reduce((a,v,i)=>a+(i%3===0?0:v),0),0);
  const mites=[];for(let i=0;i<n*n;i++)if(q[4*i]===15)mites.push(i);
  assert.equal(mites.length,1);let m=read(mites[0]),sc=read(S),ac=read(A);
  const allKinds={};for(let i=0;i<n*n;i++)allKinds[q[i*4]]=(allKinds[q[i*4]]||0)+1;
  return {record:[mites[0],m[1],m[2],sc[0],sc[1],sc[2],ac[0],ac[1],ac[2],allKinds[s.seed]||0,allKinds[s.alt]||0],before,rng:vec(u,"simulation_random_state"),grid:sha(Buffer.from(q)),births:b};
 }finally{e.__wbg_universe_free(u,0)}
}
const MAX=64,R=11,rows=4*R;
function ready(a){return a[1]>=72&&W(a[2])>0&&N(a[2])>0}
for(const s of specs)for(const p of parents)for(const flip of [false,true]){
 const raw=Buffer.alloc(MAX*rows),seal=crypto.createHash("sha256"),cnt={seedChosen:0,altChosen:0,unclassified:0,satedSeedSurvives:0,satedAltSurvives:0,satedNoMeal:0,seedOnlyReady:0,altOnlyReady:0,dualReady:0,dualSeedReady:0,dualAltReady:0,seedChosenWhenAltOnlyReady:0,seedChosenWhenBothOnlyReady:0,seedChosenWhenAltButNotSeedReady:0,seedChosenWhenAltOnlyNotReady:0,wholeGrassOrLeafAlternate:0,partialGrassOrLeafAlternate:0,alternateFoodPresentSated:0};
 let initial=null;
 const examples=[];
 for(let seed=1;seed<=MAX;seed++){
  const cases=modes.map(mode=>trial(s,p,flip,seed,mode)),[d,onlyS,onlyA,sat]=cases.map(x=>x.record);
  if(!initial)initial=cases[0].before;
  for(let k=0;k<4;k++){
    assert.deepEqual(cases[k].before,initial);
    assert(cases[k].record.every(v=>Number.isInteger(v)&&v>=0&&v<=255));
    Buffer.from(cases[k].record).copy(raw,(seed-1)*rows+k*R);
    seal.update(JSON.stringify([seed,k,...cases[k].record,cases[k].rng,cases[k].grid,cases[k].births]));
  }
  const seedRemoved=d[9]===0;const seedSurvives=sat[9]===1;
  const altSurvives=sat[10]===1;
  cnt.satedSeedSurvives+=Number(seedSurvives);cnt.satedAltSurvives+=Number(altSurvives);cnt.satedNoMeal+=Number(sat[1]===100);
  const seedChosen=seedRemoved&&d[0]===mid&&d[1]===p.E+30&&seedSurvives;
  const alternatePartial=(s.alt===11||s.alt===28)&&d[6]===s.alt&&sat[6]===s.alt&&d[7]+24===sat[7]&&d[1]===p.E+24;
  // For the selected states E<=60 so there is no capped energy ambiguity.
  const alternateWhole=d[10]===0&&d[1]===p.E+30&&altSurvives;
  const altChosen=d[9]===1&&d[0]===mid&&(alternateWhole||alternatePartial);
  cnt.seedChosen+=Number(seedChosen);cnt.altChosen+=Number(altChosen);cnt.unclassified+=Number(!seedChosen&&!altChosen);
  cnt.partialGrassOrLeafAlternate+=Number(altChosen&&alternatePartial);
  cnt.wholeGrassOrLeafAlternate+=Number(altChosen&&alternateWhole&&(s.alt===11||s.alt===28));
  const sReady=ready(onlyS),aReady=ready(onlyA),dReady=ready(d);
  cnt.seedOnlyReady+=Number(sReady);cnt.altOnlyReady+=Number(aReady);cnt.dualReady+=Number(dReady);
  cnt.dualSeedReady+=Number(dReady&&seedChosen);cnt.dualAltReady+=Number(dReady&&altChosen);
  cnt.alternateFoodPresentSated+=Number(altSurvives);
  cnt.seedChosenWhenAltOnlyReady+=Number(seedChosen&&aReady);
  cnt.seedChosenWhenBothOnlyReady+=Number(seedChosen&&sReady&&aReady);
  cnt.seedChosenWhenAltButNotSeedReady+=Number(seedChosen&&!sReady&&aReady);
  cnt.seedChosenWhenAltOnlyNotReady+=Number(seedChosen&&!aReady);
  if((!seedChosen&&!altChosen||seedChosen&&aReady)&&examples.length<8)examples.push({seed,d,onlyS,onlyA,sat,grid:cases.map(x=>x.grid),rng:cases.map(x=>x.rng)});
 }
 console.log(JSON.stringify({engine:process.argv[2],wasmSha256:wanted,spec:s,parent:p,flip,initial,seedRange:[1,MAX],modeOrder:modes,columns:["miteIndex","miteEnergy","miteReserve","seedCellSpecies","seedCellEnergy","seedCellReserve","altCellSpecies","altCellEnergy","altCellReserve","wholeGridSeedCount","wholeGridAltCount"],recordStride:R,rawAllBase64:raw.toString("base64"),rawSHA256:sha(raw),stateRngSeal:seal.digest("hex"),counts:cnt,examples}));
}