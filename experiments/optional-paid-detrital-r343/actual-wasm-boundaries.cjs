const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,kind){const n=9,u=w.universe_new(n,n),i=4*n+4,j=3*n+4,k=5*n+4;try{
 w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);w.universe_restore_simulation_ticks(u,7);
 const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
 const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
 for(let q=0;q<n*n;q++)cells().set([1,0,0,0],4*q);
 born().fill(0);temp().fill(20);
 cells().set([kind===12?24:15,kind===8?72:65,([9,10].includes(kind)?0:2)+16*Number(kind===3),0],4*i);born()[i]=1;
 cells().set([kind===11?1:23,kind===11?0:(kind===10?0:1)+16*(kind===2?1:3),kind===11?0:kind===4?92:kind===5?93:20,0],4*j);
 if(kind===6)temp()[j]=0;
 if(kind===7){cells().set([11,75,17,0],4*k);born()[k]=1;}
 if(kind===9)cells().set([3,0,0,0],4*k);
 const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
 const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,8);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,kind,mite:i,donor:j,before,after};
}finally{w.__wbg_universe_free(u,0);}}
const modes=process.argv.slice(2,5).map(load),logs=process.argv.slice(5,8);
for(const m of modes){assert.deepEqual(m.imports,modes[0].imports);assert.deepEqual(m.exports,modes[0].exports);}
function records(path,tag){return fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag+' ')).map(x=>JSON.parse(x.slice(tag.length+1)));}
const full=logs.map(p=>new Map(records(p,'R343_DETRITAL_FULL_ENGINE').map(x=>[x.seed+'|'+x.kind,x])));for(const x of full)assert.equal(x.size,624);
const direct=logs.map(p=>records(p,'R343_DETRITAL_DIRECT'));for(const x of direct)assert.equal(x.length,672);
let counts=[],actualFullChanges=[0,0],physicalFullPaidWitness=[0,0];const cell=(r,i)=>r.cells.slice(i*4,i*4+4);
for(let m=0;m<3;m++){let paid=0,mineral=0;for(const r of direct[m]){assert.equal(r.paid,m>0&&[0,1,2,3,4,10].includes(r.kind));assert.equal(r.mineral,Number(m===2&&[0,1,4,10].includes(r.kind)));paid+=Number(r.paid);mineral+=r.mineral;}counts.push({paid,mineral,neutral:672-paid});}
for(let seed=1;seed<=48;seed++)for(let kind=0;kind<13;kind++){
 const rows=modes.map(x=>fixture(x.w,seed,kind));rows.forEach((r,m)=>assert.deepEqual(r,full[m].get(seed+'|'+kind)));
 assert.deepEqual(rows[0].before,rows[1].before);assert.deepEqual(rows[0].before,rows[2].before);
 for(let m=1;m<3;m++){const a=rows[0].after,b=rows[m].after;actualFullChanges[m-1]+=Number(JSON.stringify(a)!==JSON.stringify(b));const old=cell(a,rows[0].donor),next=cell(b,rows[0].donor),oldM=cell(a,rows[0].mite),newM=cell(b,rows[0].mite);
  if(old[0]===23&&next[0]===23&&next[2]===old[2]+4&&newM[0]===15&&oldM[0]===15&&newM[1]===oldM[1]+8)physicalFullPaidWitness[m-1]++;
 }
}
assert.ok(physicalFullPaidWitness.every(x=>x>0));
console.log(JSON.stringify({actualWasmSHAs:modes.map(m=>m.sha),actualABIIdentical:true,actualNativeWasmFullTicksPerMode:624,actualNativeDirectControlsPerMode:672,actualDirectModeCounts:counts,actualFullChangedStateCounts:actualFullChanges,actualFullPhysicalPaidWitnessCounts:physicalFullPaidWitness,actualDirectMaterialBirthHeatRNGClosed:true,actualOrdinaryFullModeRNGNotAssumedEqual:true},null,2));
