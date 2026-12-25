const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){
 const b=fs.readFileSync(path),m=new WebAssembly.Module(b),imports={};
 for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(imports[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}
 return {imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),sha:sha(b),w:new WebAssembly.Instance(m,imports).exports};
}
function fixture(w,seed,mode){
 const n=9,u=w.universe_new(n,n),i=4*n+4;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const phase=mode===4?84*17:mode===5?84*16+1:84*16;
  w.universe_restore_simulation_ticks(u,phase*8-1);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
  const birth=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
  const temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  cells().set([mode===6?24:15,mode===7?2:95,(mode===1?0:2)|16,0],4*i);
  birth().fill(0);birth()[i]=1;
  temp().fill(mode===2?-2:mode===3?45:20);
  const snapshot=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(birth()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snapshot();w.universe_tick(u);const after=snapshot();
  assert.equal(after.tick,phase*8);
  assert.deepEqual(after.stats.slice(25,27),before.stats.slice(25,27));
  return {seed,mode,index:i,phase,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),candidate=load(process.argv[3]),policy=process.argv[4];
assert(['off','on'].includes(policy));assert.equal(old.sha,'f17b99013bd65e0277073a53fcd4090d8a7ba6ef098676436cd91d86b21ef24a');
assert.deepEqual(candidate.imports,old.imports);assert.deepEqual(candidate.exports,old.exports);
const rows=[];let paid=0,deferred=0,neutral=0;
for(const seed of [13,16,21,33,71,97,110,239])for(let mode=0;mode<8;mode++){
 const x=fixture(old.w,seed,mode),y=fixture(candidate.w,seed,mode),i=x.index;
 assert.deepEqual(x.before,y.before);
 const a=x.after,b=y.after,pa=a.cells.slice(4*i,4*i+4),pb=b.cells.slice(4*i,4*i+4);
 assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));
 if(policy==='on'&&(mode===0||mode===7)){
  for(let j=0;j<a.cells.length;j++)if(j<4*i||j>=4*i+4)assert.equal(a.cells[j],b.cells[j]);
  if(mode===0){
   assert.equal(pa[0],15);assert.equal(pb[0],15);assert.deepEqual([pa[1],pb[1]],[93,94]);assert.equal(pa[2],pb[2]);
   assert.deepEqual(a.birth,b.birth);assert.deepEqual(a.heat,b.heat);assert.deepEqual(a.rng,b.rng);paid++;
  }else{
   assert.equal(pa[0],23);assert.equal(pb[0],15);assert.equal(pb[1],1);assert.equal(pb[2],18);
   deferred++;
  }
 }else{assert.deepEqual(a,b);neutral++;}
 rows.push({seed,mode,actualPhase:x.phase,actualOldAnimal:pa,actualNewAnimal:pb,actualPublicMaterialBefore:x.before.stats.slice(25,27),actualPublicMaterialAfter:b.stats.slice(25,27),actualWholeStateEqual:JSON.stringify(a)===JSON.stringify(b)});
}
assert.deepEqual([paid,deferred,neutral],policy==='on'?[8,8,48]:[0,0,64]);
console.log(JSON.stringify({oldWasmSHA:old.sha,newWasmSHA:candidate.sha,policy,actualABIMatches:true,actualCases:64,actualFiniteOneUnitPayments:paid,actualExhaustionDeferred:deferred,actualOtherStateNeutral:neutral,rows},null,2));
