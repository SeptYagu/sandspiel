const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,mode){const n=9,u=w.universe_new(n,n),i=4*n+4,j=3*n+4,k=5*n+4;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const tick=(mode===0?9600:mode===5?1200:9608)-1;w.universe_restore_simulation_ticks(u,tick);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
  const born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
  const temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  cells().set([15,mode===8?70:90,(mode===6?0:2)+16*Number(mode===3),0],4*i);
  cells().set(mode===7?[22,4,3,0]:[23,1+16*(mode===2?1:2),27,0],4*j);
  if(mode!==4){cells().set([0,0,0,0],4*k);cells().set([0,0,0,0],4*(i-1));}
  born().fill(0);born()[i]=1;temp().fill(20);if(mode===9)temp()[i]=1;
  const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,tick+1);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,mode,index:i,target:j,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),candidate=load(process.argv[3]);assert.deepEqual(old.imports,candidate.imports);assert.deepEqual(old.exports,candidate.exports);
function native(path){const tag='MITE_DETRITAL_FULL_ENGINE ';const lines=fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag));let m=new Map(lines.map(x=>{const q=JSON.parse(x.slice(tag.length));return[q.seed+'|'+q.mode,q]}));assert.equal(m.size,480);return m;}
const oldNative=native(process.argv[4]),newNative=native(process.argv[5]);const active=Array(10).fill(0),neutral=Array(10).fill(0),rows=[];
const shape=(a,i)=>a.cells.slice(i*4,i*4+4),mites=a=>Array.from({length:a.birth.length},(_,i)=>i).filter(i=>a.cells[4*i]===15);
for(let seed=1;seed<=48;seed++)for(let mode=0;mode<10;mode++){
 const x=fixture(old.w,seed,mode),y=fixture(candidate.w,seed,mode),i=x.index,j=x.target;
 assert.deepEqual(x,oldNative.get(seed+'|'+mode));assert.deepEqual(y,newNative.get(seed+'|'+mode));assert.deepEqual(x.before,y.before);
 const a=x.after,b=y.after;assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));
 const before=shape(x.before,j),oldDonor=shape(a,j),newDonor=shape(b,j);const paid=oldDonor[0]===23&&newDonor[0]===23&&(oldDonor[1]>>4)===(newDonor[1]>>4)+1;
 const coldFixturePhysicallyWarmed=mode===9;
 if(coldFixturePhysicallyWarmed){
  // Original exact compiled full tick performs temperature exchange before
  // the animal probe. Verify both actual warmed Mite cells, not the prior
  // direct update fixture's initial temperature. Current TEMP_MIN is 3.
  assert.equal(x.before.heat[i],1);assert.equal(y.before.heat[i],1);assert.equal(mites(a).length,1);assert.equal(mites(b).length,1);
  assert.equal(a.heat[mites(a)[0]],3);assert.equal(b.heat[mites(b)[0]],3);assert.equal(paid,true);
 }
 if((mode>1&&!coldFixturePhysicallyWarmed)||!paid){assert.deepEqual(a,b);neutral[mode]++;}
 else{
  assert.equal(before[0],23);assert.equal(before[1]>>4,2);assert.equal(newDonor[1]>>4,1);assert.equal(oldDonor[1]&15,newDonor[1]&15);assert.deepEqual(oldDonor.slice(2),newDonor.slice(2));active[mode]++;
  if(mode===1||coldFixturePhysicallyWarmed){
   assert.equal(mites(a).length,1);assert.equal(mites(b).length,1);assert.deepEqual(mites(a),mites(b));const m=mites(a)[0];const oldM=shape(a,m),newM=shape(b,m);assert.equal(oldM[2]>>4,0);assert.equal(newM[2]>>4,1);assert.equal(oldM[2]&15,newM[2]&15);assert.deepEqual(oldM.slice(0,2),newM.slice(0,2));assert.equal(oldM[3],newM[3]);assert.deepEqual(a.birth,b.birth);assert.deepEqual(a.heat,b.heat);assert.deepEqual(a.rng,b.rng);
   for(let k=0;k<81;k++)if(k!==j&&k!==m)assert.deepEqual(shape(a,k),shape(b,k));
  }else{assert.equal(mites(a).length,1);assert.ok([1,2].includes(mites(b).length));if(mites(b).length===2)assert.equal(mites(b).filter(k=>b.birth[k]===Math.floor(b.tick/1200)+1).length,1);}
 }
 rows.push({seed,mode,actualRealMineralTransfer:paid,actualOldMites:mites(a).length,actualNewMites:mites(b).length,actualWholeStateEqual:JSON.stringify(a)===JSON.stringify(b),actualInitialColdFixtureWarmedBeforeProbe:coldFixturePhysicallyWarmed});
}
assert.deepEqual(active,[48,48,0,0,0,0,0,0,0,48]);assert.deepEqual(neutral,[0,0,48,48,48,48,48,48,48,0]);
console.log(JSON.stringify({actualControlWasmSHA:old.sha,actualCandidateWasmSHA:candidate.sha,actualABIIdentical:true,actualEachNativeFullTickMatchesWasm:480,actualPaidByMode:active,actualNeutralByMode:neutral,actualNoExtraBroodInEarlierMode:true,actualInitialColdFullTickWarmedToExisting3CThreshold:48,actualMaterialClosure:true,rows},null,2));
