"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs");
const wasm=new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const imports={};
for(const {module,name} of WebAssembly.Module.imports(wasm))(imports[module]??={})[name]=()=>{throw Error(name)};
const w=new WebAssembly.Instance(wasm,imports).exports;
function vec(u,name){
  const [ptr,len]=w["universe_"+name](u);
  const vector=Array.from(new Uint32Array(w.memory.buffer,ptr,len));
  w.__wbindgen_free(ptr,len*4,4);
  return vector;
}
for(const size of [300,450]){
  const u=w.universe_new(size,size);
  try{
    const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),size*size*4);
    const set=(x,y,id,ra=0,rb=0)=>cells().set([id,ra,rb,0],(x*size+y)*4);
    for(let y=0;y<8;y++)set(0,y,22,4,1);
    set(0,0,0);
    set(0,4,22,4,6);
    set(1,0,22,4,3);
    set(1,6,22,4,4);
    for(const [i,id] of [3,9,20,21].entries())set(2,i,id);
    for(const [i,id] of [11,19,18,15,24,25,26,27,28].entries())set(3,i,id,80,35);
    set(3,9,23,36,42);
    set(3,10,7);
    const initial=cells().slice(),rng=vec(u,"simulation_random_state"),tick=w.universe_simulation_ticks(u);
    const result=vec(u,"ecology_water_ledger"),legacy=vec(u,"ecology_stats");
    assert.deepEqual(result,[1,1,1,1,16,3,27,4]);
    assert.equal(legacy.length,31);
    assert.equal(result.reduce((n,x)=>n+x,0),legacy[25]);
    assert.deepEqual(cells(),initial);
    assert.deepEqual(vec(u,"simulation_random_state"),rng);
    assert.equal(w.universe_simulation_ticks(u),tick);
    console.log("PASS",size,"read-only water ledger",result.join(","),"total",legacy[25]);
  }finally{w.__wbg_universe_free(u,0);}
}
