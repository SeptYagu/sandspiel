"use strict";
const assert=require("node:assert/strict");
const expected=[26,18,4,13,14,6,9,8,4];
const ticks=12*9600+4800, birthStamp=12*8+1;
function fixture(n){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const k=(x,y)=>x*n+y,pack=(w,m)=>(m<<4)|w;
  function set(x,y,s,a,b,live=false){
    const i=k(x,y);cells.set([s,a,b,0],4*i);
    if(live)birth.writeUInt16LE(birthStamp,2*i);
  }
  for(let y=1;y<8;y++)set(0,y,22,y,4);
  set(1,0,22,7,4);set(1,6,22,9,4);
  set(2,5,11,60,pack(3,2),true);set(3,5,11,60,pack(3,0),true);
  set(2,6,22,0,4);set(3,6,22,0,4);
  set(1,1,19,30,pack(1,4),true);
  for(let y=0;y<4;y++)set(2,y,25+y,50,pack(1,y+1),true);
  set(3,0,18,60,pack(1,5),true);
  set(3,1,15,65,pack(1,3),true);set(3,2,24,65,pack(1,4),true);
  set(3,8,23,pack(1,2),42);set(3,9,7,0,0);set(3,10,3,9,3);
  const words=[k(2,5),19+(30<<8)+(pack(1,7)<<16),(birthStamp<<16)|20,
    k(3,5),23+(pack(1,6)<<8)+(42<<16),20];
  const snapshot={format:6,size:n,ticks,cells:cells.toString("base64"),heat:heat.toString("base64"),
    birth:birth.toString("base64"),random:[73,1,0],history:[],sharedBed:words};
  return {cells,heat,birth,words,backup:{kind:"sandspiel-world-backup",version:1,name:"Mineral ledger proof",snapshot}};
}
module.exports={fixture,expected,ticks};
if(require.main===module){
  const fs=require("node:fs");
  const wasm=new WebAssembly.Module(fs.readFileSync(process.argv[2]));
  const imports={};
  for(const {module,name} of WebAssembly.Module.imports(wasm))(imports[module]??={})[name]=()=>{throw Error(name)};
  const w=new WebAssembly.Instance(wasm,imports).exports;
  function vec(u,name){
    const [ptr,len]=w["universe_"+name](u);
    const out=Array.from(new Uint32Array(w.memory.buffer,ptr,len));
    w.__wbindgen_free(ptr,len*4,4);
    return out;
  }
  for(const n of [300,450]){
    const u=w.universe_new(n,n);
    try{
      const f=fixture(n),cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
      cells().set(f.cells);
      const p=w.__wbindgen_malloc(f.words.length*4,4);
      new Uint32Array(w.memory.buffer,p,f.words.length).set(f.words);
      assert.ok(w.universe_restore_shared_bed_checkpoint(u,p,f.words.length));
      w.universe_restore_simulation_ticks(u,ticks);
      const before=[cells().slice(),vec(u,"shared_bed_checkpoint"),vec(u,"simulation_random_state"),w.universe_simulation_ticks(u)];
      const found=vec(u,"ecology_mineral_ledger"),legacy=vec(u,"ecology_stats");
      assert.deepEqual(found,expected);
      assert.equal(legacy.length,31);
      assert.equal(legacy[26],102);
      assert.equal(found.reduce((n,x)=>n+x,0),legacy[26]);
      assert.deepEqual(before[1],f.words);
      assert.deepEqual([cells().slice(),vec(u,"shared_bed_checkpoint"),vec(u,"simulation_random_state"),w.universe_simulation_ticks(u)],before);
      console.log("MINERAL_LEDGER_WASM "+JSON.stringify({size:n,found,total:legacy[26],sharedWords:f.words.length,unchanged:true}));
    }finally{w.__wbg_universe_free(u,0);}
  }
}
