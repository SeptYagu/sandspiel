const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,mode){const n=9,u=w.universe_new(n,n),i=4*n+2,j=i+1,k=i+2;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const tick=mode===1?7:mode===8?4808:mode===9?240007:4807;w.universe_restore_simulation_ticks(u,tick);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  cells().set([11,77,6+16*Number(mode===6),0],4*i);
  if(mode!==7)cells().set([22,Number(mode===5),mode===3?0:mode===4?1:2,0],4*j);
  cells().set([22,mode===2?1:5,mode===3?1:mode===4?0:2,0],4*k);
  born().fill(0);born()[i]=1;temp().fill(23);
  const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,tick+1);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,mode,root:i,middle:j,donor:k,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),candidate=load(process.argv[3]);assert.deepEqual(old.imports,candidate.imports);assert.deepEqual(old.exports,candidate.exports);
function native(path,tag){const lines=fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag+' '));return lines.map(x=>JSON.parse(x.slice(tag.length+1)));}
const oldRows=native(process.argv[4],'R332_ROOT_FULL_ENGINE'),newRows=native(process.argv[5],'R332_ROOT_FULL_ENGINE');assert.equal(oldRows.length,480);assert.equal(newRows.length,480);
const oldNative=new Map(oldRows.map(x=>[x.seed+'|'+x.mode,x])),newNative=new Map(newRows.map(x=>[x.seed+'|'+x.mode,x]));assert.equal(oldNative.size,480);assert.equal(newNative.size,480);
const shape=(a,i)=>a.cells.slice(i*4,i*4+4);
function checkPair(x,y,full){
 assert.deepEqual(x.before,y.before);let a=x.after,b=y.after,i=x.root,j=x.middle,k=x.donor;
 assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));assert.deepEqual(a.birth,b.birth);assert.deepEqual(a.heat,b.heat);assert.deepEqual(a.rng,b.rng);
 let active=JSON.stringify(a)!==JSON.stringify(b);
 if(active){
  assert.ok(x.mode===0||x.mode===9);let r=shape(a,i),s=shape(b,i),d=shape(a,k),e=shape(b,k),m=shape(a,j);
  assert.equal(r[0],11);assert.equal(s[0],11);assert.equal(r[2]>>4,0);assert.equal(s[2]>>4,1);assert.equal(r[2]&15,s[2]&15);assert.ok(r[2]&15);
  assert.deepEqual([r[0],r[1],r[3]],[s[0],s[1],s[3]]);assert.equal(d[0],22);assert.equal(e[0],22);assert.equal(d[1],e[1]+1);assert.ok(e[1]>=1);assert.deepEqual(d.slice(2),e.slice(2));assert.equal(m[0],22);assert.equal(m[1],0);assert.ok(m[2]>0);
  for(let p=0;p<81;p++)if(p!==i&&p!==k)assert.deepEqual(shape(a,p),shape(b,p));
 }else assert.deepEqual(a,b);
 return active;
}
let paid=Array(10).fill(0),neutral=Array(10).fill(0),rows=[];
for(let seed=1;seed<=48;seed++)for(let mode=0;mode<10;mode++){
 const x=fixture(old.w,seed,mode),y=fixture(candidate.w,seed,mode);assert.deepEqual(x,oldNative.get(seed+'|'+mode));assert.deepEqual(y,newNative.get(seed+'|'+mode));const change=checkPair(x,y,true);
 (change?paid:neutral)[mode]++;rows.push({seed,mode,actualPaid:change});
}
assert.ok(paid[0]>0&&paid[9]>0);for(let m=1;m<9;m++)assert.equal(neutral[m],48);
let a=native(process.argv[4],'R332_ROOT_DIRECT'),b=native(process.argv[5],'R332_ROOT_DIRECT');assert.equal(a.length,9);assert.equal(b.length,9);
let directPaid=[];for(let n=0;n<a.length;n++){assert.equal(a[n].mode,b[n].mode);if(checkPair(a[n],b[n],false))directPaid.push(a[n].mode);}assert.deepEqual(directPaid,[0,9]);
console.log(JSON.stringify({actualControlWasmSHA:old.sha,actualCandidateWasmSHA:candidate.sha,actualABIIdentical:true,actualEachNativeFullTickMatchesWasm:480,actualPaidByMode:paid,actualNeutralByMode:neutral,actualDirectNativePaidModes:directPaid,actualRealMaterialAndBirthHeatRNGClosed:true,rows},null,2));
