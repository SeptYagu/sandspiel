const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,mode){const n=9,u=w.universe_new(n,n),i=4*n+3;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const parity=mode===10?1:0;w.universe_restore_simulation_ticks(u,parity);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
  const birth=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
  const temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  const set=(x,y,s,e=0,r=0)=>cells().set([s,e,r,0],4*(x*n+y));
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  set(4,3,mode===6?25:19,30,17);set(4,4,mode===5?13:mode===9?0:19,mode===9?0:30,mode===9?0:18);
  if([0,2,5,6,10].includes(mode)){set(3,3,0);set(3,4,0);}
  if([1,2,10].includes(mode)){set(5,3,0);set(5,4,0);}
  if(mode===3){set(3,4,0);set(5,4,0);}
  if(mode===4){set(3,3,0);set(3,4,22,3,2);}
  if(mode===7){set(3,3,18,45,34);set(3,4,18,44,49);}
  if(mode===8){set(3,3,0);set(3,4,3,0,0);}
  birth().fill(0);birth()[i]=1;if(mode!==5&&mode!==9)birth()[i+1]=2;
  if(mode===7){birth()[i-n]=3;birth()[i-n+1]=4;}
  temp().fill(20);if(parity===0){temp()[i]=17;temp()[i-n+1]=24;temp()[i+n+1]=28;}
  const snapshot=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(birth()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snapshot();w.universe_tick(u);const after=snapshot();assert.equal(after.tick,parity+1);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,mode,index:i,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),candidate=load(process.argv[3]),policy=process.argv[4];assert(['off','on'].includes(policy));assert.equal(old.sha,'36c078caed3937b6fb9be0949dcf26800f8fbe24a978b086261fd0ef89fe9dbd');
assert.deepEqual(candidate.imports,old.imports);assert.deepEqual(candidate.exports,old.exports);
// Exact additional native full-engine witnesses are compiled only after the exact product WASM build.
const native=new Map(fs.readFileSync(process.argv[5],'utf8').split('\n').filter(x=>x.startsWith('SEED_SIDE_ENGINE ')).map(x=>{let q=JSON.parse(x.slice(17));return [q.seed+'|'+q.mode,q];}));assert.equal(native.size,88);
const rows=[];let moves=0,neutral=0;const shape=(a,i)=>a.cells.slice(i*4,i*4+3);
for(const seed of [13,16,21,33,71,97,110,239])for(let mode=0;mode<11;mode++){
 const x=fixture(old.w,seed,mode),y=fixture(candidate.w,seed,mode),i=x.index;assert.deepEqual(x.before,y.before);
 const a=x.after,b=y.after;assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));assert.deepEqual(y,native.get(seed+'|'+mode));
 if(policy==='on'&&[0,1,2,7,10].includes(mode)){
  const target=i+(mode===1||mode===10?9:-9)+1,side=target-1;
  assert.equal(shape(a,i)[0],19);assert.deepEqual(shape(b,target),shape(x.before,i));assert.deepEqual(shape(b,i),shape(x.before,target));
  assert.deepEqual(shape(b,side),shape(x.before,side));assert.deepEqual(shape(b,i+1),shape(x.before,i+1));
  assert.equal(b.birth[target],x.before.birth[i]);assert.equal(b.birth[i+1],x.before.birth[i+1]);
  if(mode===7)assert.equal(b.birth[i],x.before.birth[target]);
  if(mode!==10){assert.equal(b.heat[target],x.before.heat[i]);assert.equal(b.heat[i],x.before.heat[target]);}
  for(let k=0;k<81;k++)if(k!==i&&k!==target)assert.deepEqual(shape(a,k),shape(b,k));assert.deepEqual(a.rng,b.rng);moves++;
 }else{assert.deepEqual(a,b);neutral++;}
 rows.push({seed,mode,actualOldSource:shape(a,i),actualNewSource:shape(b,i),materialBefore:x.before.stats.slice(25,27),materialAfter:b.stats.slice(25,27),actualWholeStateEqual:JSON.stringify(a)===JSON.stringify(b)});
}
assert.deepEqual([moves,neutral],policy==='on'?[40,48]:[0,88]);console.log(JSON.stringify({oldWasmSHA:old.sha,newWasmSHA:candidate.sha,policy,actualABIMatches:true,actualNativeFullEngineWasmEqual:88,actualWholeSeedSideMoves:moves,actualOtherCasesNeutral:neutral,rows},null,2));
