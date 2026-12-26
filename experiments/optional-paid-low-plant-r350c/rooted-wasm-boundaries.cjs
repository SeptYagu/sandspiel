const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
const kinds=[0,1,2,3,4,5,6,7,8,9,11,13,14];
function fixture(w,seed,kind){const n=9,u=w.universe_new(n,n),i=4*n+4,j=3*n+4;try{
 w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);w.universe_restore_simulation_ticks(u,7);
 const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
 const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
 for(let q=0;q<n*n;q++)cells().set([1,0,0,0],4*q);born().fill(0);temp().fill(20);
 const e=[60,70,64,79,70,48,68,79,65,65,65,100,65,65,65][kind];
 const food=[45,32,30,23,45,45,45,22,46,45,45,45,45,45,45][kind];
 const aw=[1,6].includes(kind)?0:1,bw=kind===6?0:2,an=Number(kind!==4);
 cells().set([kind===13?24:15,e,aw+16*an,0],4*i);born()[i]=1;
 cells().set([kind===9?19:kind===13?15:kind===14?28:11,food,bw+16,0],4*j);born()[j]=1;
 cells().set([22,0,0,0],4*(j+1));
 const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
 const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,8);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,kind,mite:i,donor:j,before,after};
}finally{w.__wbg_universe_free(u,0);}}
const modes=process.argv.slice(2,4).map(load),logs=process.argv.slice(4,6);
assert.deepEqual(modes[0].imports,modes[1].imports);assert.deepEqual(modes[0].exports,modes[1].exports);
function records(path,tag){return new Map(fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag+' ')).map(x=>JSON.parse(x.slice(tag.length+1))).map(x=>[x.seed+'|'+x.kind,x]));}
const full=logs.map(p=>records(p,'R350_SMALL_GRAZE_FULL_ENGINE')),direct=process.argv.slice(6,8).map(p=>records(p,'R350_SMALL_GRAZE_DIRECT'));assert(full.every(x=>x.size===624));assert(direct.every(x=>x.size===720));
const cell=(r,i)=>r.cells.slice(i*4,i*4+4);let paid=0,neutral=0,fullChanges=0,fullLivingWitness=0,fullKindCounts={};
for(let seed=1;seed<=48;seed++)for(let kind=0;kind<15;kind++){
 const [a,b]=direct.map(m=>m.get(seed+'|'+kind));assert.deepEqual(a.before,b.before);
 if(kind<4){const x=cell(b.before,b.mite),y=cell(b.before,b.donor),nx=cell(b.after,b.mite),ny=cell(b.after,b.donor),old=cell(a.after,a.donor),bite=Math.min(24,100-x[1],y[1]-22);
  assert.equal(nx[0],15);assert.equal(ny[0],11);assert.notEqual(old[0],11);assert.equal(nx[1],x[1]+bite);assert.equal(ny[1],y[1]-bite);assert.equal(ny[3],y[3]);assert(nx[1]>=72&&ny[1]>=22);assert.deepEqual(b.before.birth,b.after.birth);assert.deepEqual(b.before.heat,b.after.heat);assert.deepEqual(b.before.rng,b.after.rng);
  assert.equal((nx[2]&15)+(ny[2]&15),(x[2]&15)+(y[2]&15));assert.equal((nx[2]>>4)+(ny[2]>>4),(x[2]>>4)+(y[2]>>4));assert.deepEqual(b.before.stats.slice(25,27),b.after.stats.slice(25,27));paid++;
 }else{assert.deepEqual(a.after,b.after);neutral++;}
 if(!kinds.includes(kind))continue;
 const rows=modes.map(m=>fixture(m.w,seed,kind));rows.forEach((r,m)=>assert.deepEqual(r,full[m].get(seed+'|'+kind)));assert.deepEqual(rows[0].before,rows[1].before);
 const off=rows[0].after,on=rows[1].after;fullChanges+=Number(JSON.stringify(off)!==JSON.stringify(on));
 if(kind<4){const old=cell(off,rows[0].donor),fresh=cell(on,rows[1].donor);if(old[0]!==11&&fresh[0]===11){assert.equal(old[0],0);assert.equal(fresh[1],22);fullLivingWitness++;fullKindCounts[kind]=(fullKindCounts[kind]||0)+1;}}
}
assert.equal(paid,192);assert.equal(neutral,528);assert.equal(fullLivingWitness,192);assert.equal(fullChanges,192);assert.deepEqual(fullKindCounts,{0:48,1:48,2:48,3:48});
console.log(JSON.stringify({actualWasmSHAs:modes.map(m=>m.sha),actualABIIdentical:true,actualNativeWasmFullTicksPerMode:624,actualNativeDirectControlsPerMode:720,actualDirectSmallPaidPlant:paid,actualDirectOriginalNeutral:neutral,actualFullChangedStateCount:fullChanges,actualFullLivingPlantAtOldConsumedSite:fullLivingWitness,actualFullOwnKinds:fullKindCounts,actualDirectWaterMineralEnergyBirthHeatRNGClosed:true,actualFullRNGNotAssumedEqual:true},null,2));
