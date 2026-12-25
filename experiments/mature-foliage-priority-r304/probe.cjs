const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
function load(path) {
 const b=fs.readFileSync(path),mod=new WebAssembly.Module(b),imports={};
 for(const x of WebAssembly.Module.imports(mod)){assert.equal(x.kind,'function');(imports[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}
 return {imports:WebAssembly.Module.imports(mod),exports:WebAssembly.Module.exports(mod),sha:crypto.createHash('sha256').update(b).digest('hex'), w:new WebAssembly.Instance(mod,imports).exports};
}
function fixture(w,e,leaf,foodW=3,foodN=2,eaterW=1,eaterN=1) {
 const n=9,u=w.universe_new(n,n);
 try {
  w.universe_reset(u);w.universe_restore_simulation_random_state(u,16,0,0);w.universe_confirm_calm_wind(u);w.universe_restore_simulation_ticks(u,0);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
  const vec=(name,...args)=>{const [p,len]=w['universe_'+name](u,...args);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
  const i=(3*n+4)*4,j=(4*n+4)*4;
  for(let k=0;k<n*n;k++)cells()[4*k]=1;
  cells().set([15,e,(eaterN<<4)|eaterW,0],i);
  cells().set([11,leaf,(foodN<<4)|foodW,0],j);
  cells().set([22,4,3,0],j+4);
  new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n).fill(20);
  const before=vec('ecology_stats').slice(25,27),opening=Array.from(cells()),openRandom=vec('simulation_random_state');let snapshots=[];
  for(let k=1;k<=8;k++){w.universe_tick(u);snapshots.push({tick:k,cells:Array.from(cells()),birth:Array.from(new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n)),heat:Array.from(new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n)),rng:vec('simulation_random_state'),material:vec('ecology_stats').slice(25,27)});}
  assert.deepEqual(snapshots.at(-1).material,before);return {e,leaf,i,j,before,openRandom,opening,snapshots};
 }finally{w.__wbg_universe_free(u,0);}
}
const old=load(process.argv[2]);assert.equal(old.sha,'706e6c974c4821a9cdd3c24d18b27005c9128308167e579ddcf52b3cecdc98a6');
const cand=process.argv[3]?load(process.argv[3]):null;const mode=process.argv[4]||"on";assert(["on","off"].includes(mode));if(cand){assert.deepEqual(cand.imports,old.imports);assert.deepEqual(cand.exports,old.exports);}let rows=[];
for(const e of [30,76,77,78,79,80])for(const leaf of [46,72,100]){
 const a=fixture(old.w,e,leaf),x=a.snapshots.at(-1);const row={e,leaf,beforeMite:a.opening.slice(a.i,a.i+4),beforePlant:a.opening.slice(a.j,a.j+4),oldMite:x.cells.slice(a.i,a.i+4),oldPlant:x.cells.slice(a.j,a.j+4)};
 if(cand){const b=fixture(cand.w,e,leaf),y=b.snapshots.at(-1);assert.deepEqual(a.opening,b.opening);assert.deepEqual(a.openRandom,b.openRandom);for(let k=0;k<7;k++)assert.deepEqual(a.snapshots[k],b.snapshots[k]);assert.deepEqual(x.birth,y.birth);assert.deepEqual(x.rng,y.rng);assert.deepEqual(x.heat,y.heat);assert.deepEqual(x.material,y.material);assert.deepEqual(x.cells.slice(a.i,a.i+4),y.cells.slice(a.i,a.i+4));const kept=mode==="on"?Math.max(0,e+24-100)*(e<=79?1:0):0;assert.equal(y.cells[a.j+1]-x.cells[a.j+1],kept);const z=y.cells.slice();z[a.j+1]-=kept;assert.deepEqual(x.cells,z);row.candidatePlant=y.cells.slice(a.j,a.j+4);row.actualRetainedEnergy=kept;}
 rows.push(row);
}
console.log(JSON.stringify({oldWasmSHA:old.sha,newWasmSHA:cand?.sha??null,mode,exactABIMatched:!!cand,rows},null,2));
