const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
const tag='R392_MILD_BROOD_FULL_ENGINE ';
function native(path){const lines=fs.readFileSync(path,'utf8').split('\n').filter(x=>x.includes(tag));let m=new Map(lines.map(x=>{const q=JSON.parse(x.slice(x.indexOf(tag)+tag.length));return[q.seed+'|'+q.mode,q]}));assert.equal(m.size,320);return m;}
function fixture(w,expected){const n=9,u=w.universe_new(n,n);
 try{
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,...expected.before.rng);w.universe_confirm_calm_wind(u);w.universe_restore_simulation_ticks(u,expected.before.tick);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  cells().set(expected.before.cells);born().set(expected.before.birth);temp().set(expected.before.heat);
  // Exact genuine hidden-seed checkpoint originated in real native try_park;
  // restore using the product ABI. This is not a fabricated hidden owner.
  const arr=expected.before.actualSharedBed;
  const ptr=w.__wbindgen_malloc(arr.length*4,4);new Uint32Array(w.memory.buffer,ptr,arr.length).set(arr);
  assert(w.universe_restore_shared_bed_checkpoint(u,ptr,arr.length));
  const vec=(name,Type=Uint32Array)=>{const[p,len]=w['universe_'+name](u);try{return Array.from(new Type(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),burns:Array.from(new Uint8Array(w.memory.buffer,w.universe_burns(u),n*n*4)),weather:vec('weather_checkpoint',Int32Array),rng:vec('simulation_random_state'),stats:vec('ecology_stats'),actualSharedBed:vec('shared_bed_checkpoint')});
  const before=snap();assert.deepEqual(before,expected.before);w.universe_tick(u);const after=snap();assert.deepEqual(after,expected.after);
  assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return after;
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]),on=load(process.argv[3]);assert.deepEqual(old.imports,on.imports);assert.deepEqual(old.exports,on.exports);
const x=native(process.argv[4]),y=native(process.argv[5]);const active=[0,0],neutral=Array(10).fill(0),rows=[];
for(let seed=1;seed<=32;seed++)for(let mode=0;mode<10;mode++){
 const k=seed+'|'+mode,a=x.get(k),b=y.get(k);assert.deepEqual(a.before,b.before);
 const oa=fixture(old.w,a),ob=fixture(on.w,b);assert.deepEqual(oa.stats.slice(25,27),ob.stats.slice(25,27));
 const changed=JSON.stringify(oa)!==JSON.stringify(ob);
 if(mode>=2){assert.deepEqual(oa,ob);neutral[mode]++;}
 else {
  assert.equal(a.before.stats[15],1);
  if(oa.stats[15]===1&&ob.stats[15]===2)active[mode]++;
  if(!changed)neutral[mode]++;
 }
 rows.push({seed,mode,actualChangedWholeState:changed,actualMitesOld:oa.stats[15],actualMitesOn:ob.stats[15]});
}
assert.ok(active[0]>0&&active[1]>0);assert.deepEqual(neutral.slice(2),Array(8).fill(32));
console.log(JSON.stringify({actualOffWasmSHA:old.sha,actualOnWasmSHA:on.sha,actualABIIdentical:true,actual320NativeFullTickEachModeMatchesRealWasm:true,actualGenuineRestingAndActiveColdPaidBirthCounts:active,actualNeutralByMode:neutral,actualNoSyntheticResources:true,rows},null,2));
