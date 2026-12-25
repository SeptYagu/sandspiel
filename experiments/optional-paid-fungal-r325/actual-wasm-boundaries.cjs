const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,mode){const n=9,u=w.universe_new(n,n),i=4*n+4,j=3*n+4;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const age=mode===1?1:mode===2?20:3,tick=age*1200+7;w.universe_restore_simulation_ticks(u,tick);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
  const born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
  const temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  cells().set([18,mode===3?50:95,2,0],4*i);cells().set([mode===7?22:23,mode===7?3:(mode===6?0:1)+16*(mode===4?0:mode===6?1:2),0,0],4*j);
  born().fill(0);born()[i]=1;temp().fill(18);if(mode===5)temp()[j]=-40;
  const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,tick+1);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,mode,index:i,target:j,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),candidate=load(process.argv[3]),policy=process.argv[4];assert(['off','on'].includes(policy));assert.equal(old.sha,'36c078caed3937b6fb9be0949dcf26800f8fbe24a978b086261fd0ef89fe9dbd');
assert.deepEqual(candidate.imports,old.imports);assert.deepEqual(candidate.exports,old.exports);
const lines=fs.readFileSync(process.argv[5],'utf8').split('\n').filter(x=>x.startsWith('FUNGAL_PAID_ENGINE '));const native=new Map(lines.map(x=>{let q=JSON.parse(x.slice('FUNGAL_PAID_ENGINE '.length));return[q.seed+'|'+q.mode,q];}));assert.equal(native.size,768);
const active=Array(8).fill(0),vegetative=Array(8).fill(0),rows=[];const shape=(a,i)=>a.cells.slice(i*4,i*4+3);
for(let seed=1;seed<=96;seed++)for(let mode=0;mode<8;mode++){
 const x=fixture(old.w,seed,mode),y=fixture(candidate.w,seed,mode),i=x.index,j=x.target;assert.deepEqual(x.before,y.before);assert.deepEqual(y,native.get(seed+'|'+mode));
 const a=x.after,b=y.after;assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));
 const oldChild=shape(a,j),newChild=shape(b,j),oldParent=shape(a,i),newParent=shape(b,i);
 const colonized=oldChild[0]===18;
 if(colonized&&[0,6].includes(mode)&&policy==='on'){
  assert.equal(oldParent[0],18);assert.equal(newChild[0],18);assert.equal(newParent[0],18);
  assert.equal(newChild[1],oldChild[1]+10);assert.equal(newParent[1],oldParent[1]-10);assert.equal(oldChild[2],newChild[2]);assert.equal(oldParent[2],newParent[2]);
  assert.equal(a.birth[j],a.birth[i]);assert.equal(b.birth[i],a.birth[i]);assert.notEqual(b.birth[j],b.birth[i]);assert.equal(b.birth[j],Math.floor(b.tick/1200)+1);
  for(let k=0;k<81;k++)if(k!==i&&k!==j)assert.deepEqual(shape(a,k),shape(b,k));assert.deepEqual(a.rng,b.rng);active[mode]++;
 }else{assert.deepEqual(a,b);if(colonized)vegetative[mode]++;}
 rows.push({seed,mode,actualPriorColonization:colonized,actualPaidIndependent:colonized&&[0,6].includes(mode)&&policy==='on',actualWholeStateEqual:JSON.stringify(a)===JSON.stringify(b),actualOldParent:oldParent,actualNewParent:newParent,actualOldChild:oldChild,actualNewChild:newChild,oldChildStamp:a.birth[j],newChildStamp:b.birth[j]});
}
assert.deepEqual(active,policy==='on'?[25,0,0,0,0,0,25,0]:Array(8).fill(0));
assert.deepEqual(vegetative,policy==='on'?[0,25,25,25,0,0,0,0]:[25,25,25,25,0,0,25,0]);
console.log(JSON.stringify({oldWasmSHA:old.sha,newWasmSHA:candidate.sha,actualABIMatches:true,actualNativeFullEngineWasmEqual:768,policy,actualPaidIndependentByMode:active,actualVegetativeOrOriginalColonizationByMode:vegetative,rows},null,2));
