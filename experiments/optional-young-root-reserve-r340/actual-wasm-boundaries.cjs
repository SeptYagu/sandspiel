const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,mode){const n=9,u=w.universe_new(n,n),i=4*n+2,j=i+1,k=i+2;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const age=[0,6].includes(mode)?4:mode===1?0:mode===4?2:mode===5?3:1;
  const tick=age*1200+7;w.universe_restore_simulation_ticks(u,tick);
  const energy=[0,3].includes(mode)?77:[2,5,6].includes(mode)?76:mode===4?60:70;
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let q=0;q<n*n;q++)cells().set([1,0,0,0],4*q);
  cells().set([11,energy,6+16*Number(mode===11),0],4*i);
  cells().set([22,Number(mode===7),mode===9?0:2,0],4*j);
  cells().set([22,mode===8?1:5,mode===10?0:2,0],4*k);
  born().fill(0);born()[i]=1;temp().fill(23);
  const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,tick+1);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,mode,root:i,middle:j,donor:k,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const modes=process.argv.slice(2,5).map(load);const logs=process.argv.slice(5,8);
for(const m of modes){assert.deepEqual(m.imports,modes[0].imports);assert.deepEqual(m.exports,modes[0].exports);}
function native(path,tag){return fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag+' ')).map(x=>JSON.parse(x.slice(tag.length+1)));}
const targets=logs.map(p=>new Map(native(p,'R340_ROOT_FULL_ENGINE').map(x=>[x.seed+'|'+x.mode,x])));for(const v of targets)assert.equal(v.size,576);
const shape=(a,i)=>a.cells.slice(i*4,i*4+4);
function paid(x,y){assert.deepEqual(x.before,y.before);const a=x.after,b=y.after,i=x.root,j=x.middle,k=x.donor;
 assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));assert.deepEqual(a.birth,b.birth);assert.deepEqual(a.heat,b.heat);assert.deepEqual(a.rng,b.rng);
 const active=JSON.stringify(a)!==JSON.stringify(b);if(!active)return false;
 const r=shape(a,i),s=shape(b,i),d=shape(a,k),e=shape(b,k),m=shape(a,j);
 assert.equal(r[0],11);assert.equal(s[0],11);assert.equal(r[2]>>4,0);assert.equal(s[2]>>4,1);assert.equal(r[2]&15,s[2]&15);assert.ok(r[2]&15);
 assert.deepEqual([r[0],r[1],r[3]],[s[0],s[1],s[3]]);assert.equal(d[0],22);assert.equal(e[0],22);assert.equal(d[1],e[1]+1);assert.ok(e[1]>=1);assert.deepEqual(d.slice(2),e.slice(2));assert.equal(m[0],22);assert.equal(m[1],0);assert.ok(m[2]>0);
 for(let p=0;p<81;p++)if(p!==i&&p!==k)assert.deepEqual(shape(a,p),shape(b,p));
 return true;
}
let old=Array(12).fill(0),young=Array(12).fill(0),rows=[];
for(let seed=1;seed<=48;seed++)for(let mode=0;mode<12;mode++){
 const r=modes.map(x=>fixture(x.w,seed,mode));r.forEach((x,i)=>assert.deepEqual(x,targets[i].get(seed+'|'+mode)));
 const p=paid(r[0],r[1]),q=paid(r[1],r[2]);if(p)assert.ok([0,6].includes(mode));if(q){assert.ok([2,4,5,10].includes(mode));if(mode===10){const a=r[1],b=r[2],middleBefore=shape(a.before,a.middle),middleAfter=shape(a.after,a.middle),donorBefore=shape(a.before,a.donor),donorAfter=shape(a.after,a.donor);assert.equal(donorBefore[2],0);assert.equal(donorAfter[2],1);assert.equal(middleBefore[2],2);assert.equal(middleAfter[2],1);assert.equal(shape(b.after,b.donor)[2],1);assert.equal(shape(b.after,b.middle)[2],1);assert.equal(donorAfter[1],shape(b.after,b.donor)[1]+1);}}
 old[mode]+=Number(p);young[mode]+=Number(q);rows.push({seed,mode,actualOldEstablishedPaid:p,actualAdditionalYoungReservePaid:q});
}
for(const x of [0,6])assert.ok(old[x]>0);for(const x of [2,4,5,10])assert.equal(young[x],48);
const direct=logs.map(p=>native(p,'R340_ROOT_DIRECT'));for(const v of direct)assert.equal(v.length,12);let dp=[],dq=[];
for(let i=0;i<12;i++){if(paid(direct[0][i],direct[1][i]))dp.push(i);if(paid(direct[1][i],direct[2][i]))dq.push(i);}
assert.deepEqual(dp,[0,6]);assert.deepEqual(dq,[2,4,5]);for(const mode of direct){assert.equal(shape(mode[10].before,mode[10].donor)[2],0);assert.equal(shape(mode[10].after,mode[10].donor)[2],0);assert.equal(shape(mode[10].after,mode[10].root)[2]>>4,0);}
console.log(JSON.stringify({actualWasmSHAs:modes.map(x=>x.sha),actualABIIdentical:true,actualEachNativeWasmFullTicks:576,actualBaselineEstablishedPaidByMode:old,actualAdditionalYoungReservePaidByMode:young,actualDirectEstablishedPaidModes:dp,actualDirectAdditionalYoungPaidModes:dq,actualRealMaterialBirthHeatRNGClosed:true,actualMode10PreviouslyDryDonorReallyRewettedBothArmsBeforeNewPaidRoot:48,actualDirectDryMode10RemainsNegativeAllThree:true,rows},null,2));
