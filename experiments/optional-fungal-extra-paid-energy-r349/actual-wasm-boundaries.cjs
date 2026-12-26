const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,mode){const n=9,u=w.universe_new(n,n),i=4*n+4,j=3*n+4;
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);
  const age=mode===6?1:mode===7?20:3,tick=age*1200+7;w.universe_restore_simulation_ticks(u,tick);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  for(let k=0;k<n*n;k++)cells().set([1,0,0,0],4*k);
  const e=mode===1?63:mode===2?62:mode===5?54:95; const w0=mode===3?1:2;
  cells().set([18,e,w0,0],4*i);cells().set([23,([3,4].includes(mode)?0:1)+16*(mode===8?0:2),0,0],4*j);
  born().fill(0);born()[i]=1;temp().fill(18);if(mode===9)temp()[j]=-40;
  const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
  const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,tick+1);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,mode,index:i,target:j,before,after};
 }finally{w.__wbg_universe_free(u,0);}
}
const modes=process.argv.slice(2,5).map(load),logs=process.argv.slice(5,8);
for(const m of modes){assert.deepEqual(m.imports,modes[0].imports);assert.deepEqual(m.exports,modes[0].exports);}
function native(path,tag){return new Map(fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag+' ')).map(l=>{const x=JSON.parse(l.slice(tag.length+1));return[x.seed+'|'+x.mode,x]}));}
const full=logs.map(p=>native(p,'R349_FUNGAL_EXTRA_FULL')),direct=logs.map(p=>native(p,'R349_FUNGAL_EXTRA_DIRECT'));for(const x of [...full,...direct])assert.equal(x.size,960);
const shape=(a,i)=>a.cells.slice(i*4,i*4+4);
function ordinary(a0,b0){assert.deepEqual(a0.before,b0.before);const a=a0.after,b=b0.after,i=a0.index,j=a0.target;assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));assert.deepEqual(a.rng,b.rng);assert.deepEqual(a.heat,b.heat);
 const op=shape(a,i),oc=shape(a,j),np=shape(b,i),nc=shape(b,j);
 const independent=nc[0]===18&&b.birth[j]!==b.birth[i];
 if(independent){assert.equal(oc[0],18);assert.equal(op[0],18);assert.equal(np[0],18);assert.equal(nc[1],oc[1]+10);assert.equal(np[1],op[1]-10);assert.deepEqual(nc.slice(2),oc.slice(2));assert.deepEqual(np.slice(2),op.slice(2));assert.equal(a.birth[j],a.birth[i]);assert.equal(a.birth[i],b.birth[i]);assert.equal(b.birth[j],Math.floor(b.tick/1200)+1);
  for(let k=0;k<81;k++)if(k!==i&&k!==j){assert.deepEqual(shape(a,k),shape(b,k));assert.equal(a.birth[k],b.birth[k]);}
 }else{assert.deepEqual(a,b);}
 return independent;
}
function extra(a0,b0){assert.deepEqual(a0.before,b0.before);const a=a0.after,b=b0.after,i=a0.index,j=a0.target;
 assert.deepEqual(a.birth,b.birth);assert.deepEqual(a.heat,b.heat);assert.deepEqual(a.rng,b.rng);assert.deepEqual(a.stats.slice(25,27),b.stats.slice(25,27));
 const op=shape(a,i),oc=shape(a,j),np=shape(b,i),nc=shape(b,j);
 const admitted=oc[0]===18&&a.birth[j]!==a.birth[i]&&op[0]===18;
 const eligible=admitted&&op[1]>=43&&(op[2]&15)>0;
 if(eligible){
  assert.equal(oc[1],30);assert.equal(nc[1],38);assert.equal(np[1],op[1]-8);assert.ok(np[1]>=35&&(np[2]&15)>0);
  assert.deepEqual([op[0],...op.slice(2)],[np[0],...np.slice(2)]);assert.deepEqual([oc[0],...oc.slice(2)],[nc[0],...nc.slice(2)]);
  for(let k=0;k<81;k++)if(k!==i&&k!==j)assert.deepEqual(shape(a,k),shape(b,k));
 }else{assert.deepEqual(a,b);}
 return eligible;
}
const all=[['full',full],['direct',direct]],results={};for(const [name,sets]of all){let a=Array(10).fill(0),b=Array(10).fill(0),rows=[];
 for(let seed=1;seed<=96;seed++)for(let mode=0;mode<10;mode++){
  const key=seed+'|'+mode;const n=sets.map(x=>x.get(key));if(name==='full')modes.forEach((x,i)=>assert.deepEqual(fixture(x.w,seed,mode),n[i]));
  let c=ordinary(n[0],n[1]),d=extra(n[1],n[2]);a[mode]+=Number(c);b[mode]+=Number(d);if(d)assert.ok(c);rows.push({seed,mode,actualExistingPaidIndependent:c,actualExtraPaidDaughterEnergy:d});
 }
 for(let m of [0,4])assert.ok(b[m]>0);
 if(name==='direct'){assert.ok(b[1]>0);for(let m of [2,3,5,6,7,8,9])assert.equal(b[m],0);}
 results[name]={actualOriginalPaidIndependentByMode:a,actualAdditionalPaidEnergyByMode:b,rows};
}
console.log(JSON.stringify({actualAllThreeWasmSHAs:modes.map(x=>x.sha),actualABIAllIdentical:true,actualEachModeFullNativeWasmEqual:960,actualEachModeDirectNativeContexts:960,actualEnergyTransferOnlyAndMaterialBirthRNGHeatSame:true,actualExistingIndependentBehaviorSeparate:results},null,2));
