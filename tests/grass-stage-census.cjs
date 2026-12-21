"use strict";
const assert=require("node:assert/strict");
const expected=[2,2,1,1,1],ticks=41*9600+4800,stamp=333;
function fixture(n){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const k=(x,y)=>x*n+y;
  function set(x,y,s,a,b,born){
    const i=k(x,y);cells.set([s,a,b,0],4*i);
    birth.writeUInt16LE(born,2*i);
  }
  [stamp,stamp-3,stamp-4,stamp-40,stamp-230,stamp-300,0].forEach((b,i)=>set(i+2,12,11,60,17,b));
  set(0,1,19,30,17,stamp);set(0,3,28,60,17,stamp);set(0,4,18,60,17,stamp);set(1,11,22,4,4,0);
  const snapshot={format:5,size:n,ticks,cells:cells.toString("base64"),heat:heat.toString("base64"),
    birth:birth.toString("base64"),random:[73,1,0],history:[]};
  return {cells,heat,birth,backup:{kind:"sandspiel-world-backup",version:1,name:"Grass stage fixture",snapshot}};
}
module.exports={fixture,expected,ticks};
if(require.main===module){
  const fs=require("node:fs"),mod=new WebAssembly.Module(fs.readFileSync(process.argv[2])),refs={};
  for(const {module,name} of WebAssembly.Module.imports(mod))(refs[module]??={})[name]=()=>{throw Error(name)};
  const w=new WebAssembly.Instance(mod,refs).exports;
  function vec(u,name){
    const [ptr,len]=w["universe_"+name](u);
    const out=Array.from(new Uint32Array(w.memory.buffer,ptr,len));
    w.__wbindgen_free(ptr,len*4,4);
    return out;
  }
  for(const n of [300,450]){
    const u=w.universe_new(n,n);
    try{
      const f=fixture(n);
      const mem=(name,len)=>new Uint8Array(w.memory.buffer,w["universe_"+name](u),len);
      const cells=()=>mem("cells",n*n*4),birth=()=>mem("birth_stamps",n*n*2),heat=()=>mem("temperatures",n*n*2);
      cells().set(f.cells);heat().set(f.heat);birth().set(f.birth);
      w.universe_restore_simulation_ticks(u,ticks);
      const image=()=>[cells().slice(),birth().slice(),heat().slice(),vec(u,"shared_bed_checkpoint"),
        vec(u,"simulation_random_state"),vec(u,"weather_checkpoint"),vec(u,"grass_seed_birth_observation"),w.universe_simulation_ticks(u)];
      const before=image(),observed=vec(u,"ecology_grass_stages");
      assert.deepEqual(observed,expected);
      assert.deepEqual(vec(u,"ecology_grass_stages"),expected);
      assert.equal(observed.reduce((a,b)=>a+b,0),vec(u,"ecology_stats")[11]);
      assert.deepEqual(image(),before);
      console.log("GRASS_STAGE_WASM "+JSON.stringify({size:n,observed,total:7,unchanged:true}));
    }finally{w.__wbg_universe_free(u,0);}
  }
}
