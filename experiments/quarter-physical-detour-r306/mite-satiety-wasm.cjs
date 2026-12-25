const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
function load(path){
 const b=fs.readFileSync(path),m=new WebAssembly.Module(b),imports={};
 for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(imports[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}
 return {imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),sha:crypto.createHash('sha256').update(b).digest('hex'),w:new WebAssembly.Instance(m,imports).exports};
}
function fixture(w,seed,label,species,e,water,food){
 const n=9,u=w.universe_new(n,n);
 try {
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,0);w.universe_confirm_calm_wind(u);w.universe_restore_simulation_ticks(u,0);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
  const vec=(name)=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  for(let x=2;x<=7;x++)cells().set([0,0,0,0],4*(x*n+4));
  const i=5*n+4,j=2*n+4;
  cells().set([species,e,water,0],4*i);
  if(food!==null)cells().set([food,70,17,0],4*j);
  if(food===11)cells().set([22,4,0,0],4*(j+1));
  new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n).fill(20);
  const opening=Array.from(cells()),rng=vec('simulation_random_state'),before=vec('ecology_stats').slice(25,27);
  let snapshots=[];
  for(let k=1;k<=8;k++){
   w.universe_tick(u);
   snapshots.push({tick:k,cells:Array.from(cells()),birth:Array.from(new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n)),heat:Array.from(new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n)),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  }
  assert.deepEqual(snapshots.at(-1).stats.slice(25,27),before);
  return {label,seed,opening,rng,before,i,j,species,e,water,food,snapshots};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),cand=load(process.argv[3]),mode=process.argv[4];assert(['off','on'].includes(mode));
assert.equal(old.sha,'f17b99013bd65e0277073a53fcd4090d8a7ba6ef098676436cd91d86b21ef24a');
assert.deepEqual(cand.imports,old.imports);assert.deepEqual(cand.exports,old.exports);
const rows=[];let changed=0;
for(const seed of [13,16,21,33,71,97,110,239])for(const args of [
 ['wet-sated',15,80,2,11],['dry-sated',15,80,0,11],['wet-hungry',15,79,2,11],['wet-no-food',15,80,2,null],['predator',24,80,2,15]
]){
 const a=fixture(old.w,seed,...args),b=fixture(cand.w,seed,...args);assert.deepEqual(a.opening,b.opening);assert.deepEqual(a.rng,b.rng);
 for(let k=0;k<7;k++)assert.deepEqual(a.snapshots[k],b.snapshots[k]);
 const x=a.snapshots.at(-1),y=b.snapshots.at(-1),active=mode==='on'&&a.label==='wet-sated';
 if(!active)assert.deepEqual(x,y);
 assert.deepEqual(x.stats.slice(25,27),y.stats.slice(25,27));
 const positions=(s,sp)=>Array.from({length:s.cells.length/4},(_,i)=>i).filter(i=>s.cells[4*i]===sp);
 const oa=positions(x,a.species),ob=positions(y,a.species);assert.equal(oa.length,1);assert.equal(ob.length,1);
 const pa=positions(x,a.food),pb=positions(y,a.food);
 if(a.food===11){assert.equal(pa.length,pb.length);assert.deepEqual(pa,pb);for(const i of pa)assert.deepEqual(x.cells.slice(4*i,4*i+4),y.cells.slice(4*i,4*i+4));}
 const changedPosition=oa[0]!==ob[0];if(active&&changedPosition)changed++;
 if(active){assert.deepEqual(x.cells.slice(4*oa[0]+1,4*oa[0]+3),y.cells.slice(4*ob[0]+1,4*ob[0]+3));assert.equal(x.birth[oa[0]],y.birth[ob[0]]);}
 rows.push({case:a.label,seed,actualOldPosition:oa[0],actualNewPosition:ob[0],positionChanged:changedPosition,actualOldAnimal:x.cells.slice(4*oa[0],4*oa[0]+4),actualNewAnimal:y.cells.slice(4*ob[0],4*ob[0]+4),actualBeforeMaterial:a.before,actualAfterMaterial:y.stats.slice(25,27),actualUnchangedAllEight:JSON.stringify(a.snapshots)===JSON.stringify(b.snapshots)});
}
if(mode==='on')assert(changed>0);else assert.equal(changed,0);
console.log(JSON.stringify({oldWasmSHA:old.sha,newWasmSHA:cand.sha,mode,exactABIMatched:true,actualChangedWetSatedPositions:changed,rows},null,2));
