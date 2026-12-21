"use strict";
const fs=require("node:fs"),assert=require("node:assert/strict");
const wasm=new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const imports={};
for(const {module,name} of WebAssembly.Module.imports(wasm))(imports[module]??={})[name]=()=>{throw Error(name);};
const w=new WebAssembly.Instance(wasm,imports).exports;
function vec(u,name){
  const [p,n]=w["universe_"+name](u);
  const a=Array.from(new Uint32Array(w.memory.buffer,p,n));
  w.__wbindgen_free(p,n*4,4);
  return a;
}
for(const n of [300,450]){
  const u=w.universe_new(n,n);
  try{
    const cell=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const at=(x,y)=>cell()[(x*n+y)*4];
    const physical=()=>[cell().slice(),vec(u,"simulation_random_state"),vec(u,"shared_bed_checkpoint"),w.universe_simulation_ticks(u)];
    w.universe_paint(u,90,103,1,11);
    const before=physical();
    assert.ok(w.universe_can_paint_straight(u,80,103,100,103,1,1));
    assert.ok(!w.universe_can_paint_straight(u,80,105,100,105,1,0));
    assert.ok(!w.universe_can_paint_straight(u,-1,105,100,105,1,1));
    assert.deepEqual(physical(),before);
    w.universe_push_undo(u);
    assert.equal(w.universe_paint_straight(u,80,103,100,103,1,1),20);
    assert.equal(at(90,103),11);
    for(let x=0;x<n;x++)for(let y=0;y<n;y++){
      if(y===103&&x>=80&&x<=100)assert.equal(at(x,y),x===90?11:1);
      else assert.equal(at(x,y),0);
    }
    const after=physical();
    assert.equal(w.universe_undo_depth(u),1);
    assert.ok(!w.universe_can_paint_straight(u,80,103,100,103,1,1));
    assert.equal(w.universe_paint_straight(u,80,103,100,103,1,1),0);
    assert.deepEqual(physical(),after);
    assert.ok(w.universe_undo_edit_checkpoint(u));
    assert.deepEqual(physical(),before);
    assert.ok(w.universe_redo_edit_checkpoint(u));
    assert.deepEqual(physical(),after);
    console.log("STRAIGHT_MATERIAL_WASM "+JSON.stringify({size:n,tube:20,untouchedPlant:true,exactByteUndoRedo:true,noOp:true}));
  }finally{w.__wbg_universe_free(u,0);}
}
