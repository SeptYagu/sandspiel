import assert from "node:assert/strict";
import { readFileSync } from "node:fs";
const compiled=new WebAssembly.Module(readFileSync(process.argv[2])),imports={};
for(const {module,name,kind} of WebAssembly.Module.imports(compiled)){
  assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error("unexpected: "+name)};
}
const w=(new WebAssembly.Instance(compiled,imports)).exports;
function get(u,name){
  const [p,n]=w["universe_"+name](u);
  try{return Array.from(new Uint32Array(w.memory.buffer,p,n));}
  finally{w.__wbindgen_free(p,n*4,4);}
}
for(const shared of [false,true]){
  const n=12,u=w.universe_new(n,n);
  try {
    w.universe_reset(u);
    w.universe_seed_initial_simulation(u,shared?115:73);
    const b=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const put=(x,y,c)=>b().set(c,4*(x*n+y));
    for(let x=0;x<n;x++)put(x,7,[1,0,0,0]);
    put(5,6,[22,6,5,0]);put(5,5,[22,6,4,0]);
    if(shared){
      // Same finite resources as the native real-emergence fixture. Load
      // a supported, actually parked seed using the normal checkpoint ABI.
      put(5,5,[23,0x65,12,0]);put(5,4,[11,57,0x11,0]);
      new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n).fill(18);
      const words=Uint32Array.from([5*n+4,19|(29<<8)|(0x32<<16),18|(1<<16)]);
      const p=w.__wbindgen_malloc(words.byteLength,4);
      new Uint32Array(w.memory.buffer,p,words.length).set(words);
      assert.equal(Boolean(w.universe_restore_shared_bed_checkpoint(u,p,words.length)),true);
      assert.deepEqual(get(u,"shared_bed_checkpoint"),Array.from(words));
    }else w.universe_paint(u,5,4,1,19);
    assert.deepEqual(get(u,"grass_germination_observation"),[0,0,0,0]);
    let parked=shared,live=null;
    for(let i=0;i<800;i++){
      w.universe_tick(u);
      if(get(u,"shared_bed_checkpoint").some((v,i)=>i%3===1&&(v&255)===19))parked=true;
      live=get(u,"grass_germination_observation");
      if(live[2]+live[3])break;
    }
    assert.deepEqual(live,shared?[0,0,0,1]:[0,0,1,0]);
    assert.equal(parked,shared);
    if(shared)assert.deepEqual(get(u,"shared_bed_checkpoint"),[]);
    const t=w.universe_simulation_ticks(u);
    for(let i=0;i<128;i++)w.universe_tick(u);
    assert.deepEqual(get(u,"grass_germination_observation"),live,"additional branches counted as sprouts");
    console.log("WASM_GRASS_ACTUAL "+JSON.stringify({shared,parked,t,counts:live}));
  } finally {w.__wbg_universe_free(u,0);}
}
