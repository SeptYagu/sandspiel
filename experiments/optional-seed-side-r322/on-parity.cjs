// Intentional feature-ON only; historical default parity pins remain in the
// original complete OFF gate. Compare actual native/WASM full physical
// trajectories and charge all actual brush additions and undo.
const assert=require("node:assert/strict");
const {createHash}=require("node:crypto");
const fs=require("node:fs");
const parity=fs.readFileSync(process.argv[3],"utf8").split(/\r?\n/).filter(x=>x.startsWith("ENGINE_PARITY "));
assert.equal(parity.length,104);
const recorded=[];
const bytes=require("node:fs").readFileSync(process.argv[2]);
const imports = {};
const mod = new WebAssembly.Module(bytes);
for(const {module:ns,name,kind} of WebAssembly.Module.imports(mod)) {
  assert.equal(kind,"function");
  (imports[ns] ??= {})[name]=()=>{throw Error("unexpected host call "+name)};
}
const w = new WebAssembly.Instance(mod,imports).exports;

function replay(width,height,day,steps) {
  const u=w.universe_new(width,height);
  const count=width*height;
  const paint=(x,y,r,id)=>w.universe_paint(u,x,y,r,id);
  const hash=createHash("sha256"),ledger=createHash("sha256");
  let expectedMaterial;
  const material=()=>{
    const [ptr,len]=w.universe_ecology_stats(u);
    try{return Array.from(new Uint32Array(w.memory.buffer,ptr+25*4,2));}
    finally{w.__wbindgen_free(ptr,len*4,4);}
  };
  const countWater=()=>{const d=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);let n=0;for(let i=0;i<d.length;i+=4)if(d[i]===3)n++;return n;};
  function checkpoint(step){
    // Rebind after every allocation, including calls returning vectors.
    function digest(ptr,len){hash.update(new Uint8Array(w.memory.buffer,ptr,len));}
    for(const [name,stride] of [["cells",4],["temperatures",2],["birth_stamps",2],["burns",4]]) {
      digest(w["universe_"+name](u),count*stride);
    }
    for(const name of ["weather_checkpoint","simulation_random_state","ecology_stats"]) {
      const [ptr,len]=w["universe_"+name](u);
      if(name==="ecology_stats"){
        assert(len>=27);
        const [water,minerals]=new Uint32Array(w.memory.buffer,ptr+25*4,2);
        assert.deepEqual([water,minerals],expectedMaterial,"actual material payment drift at "+width+" step "+step);
        ledger.update(new Uint8Array(w.memory.buffer,ptr+25*4,8));
      }
      digest(ptr,len*4);
      w.__wbindgen_free(ptr,len*4,4);
    }
    hash.update(String(w.universe_simulation_ticks(u)));
    const expected=parity.shift().split(" ");
    assert.deepEqual(["ENGINE_PARITY",String(width),String(step),hash.copy().digest("hex"),ledger.copy().digest("hex"),...expectedMaterial.map(String)],
      expected,"actual ON native/WASM full-state and physical material divergence at "+width+" step "+step);
    recorded.push(expected.join(" "));
  }
  try {
    w.universe_seed_initial_simulation(u,73);
    w.universe_restore_simulation_ticks(u,day*9600+32);
    for(let x=0;x<width;x++) {
      paint(x,height-1,1,1);
      for(let y=height-10;y<height-1;y++) paint(x,y,1,22);
      paint(x,height-11,1,[11,19,23,18,25,7,3][x%7]);
      if(x%9===0)paint(x,height-12,1,x%27?15:24);
    }
    const grid=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
    for(let k=0;k<grid.length;k+=4)if(grid[k]===22)grid[k+2]=5;
    paint(8,15,10,3);paint(30,10,7,21);paint(55,20,6,2);
    paint(41,6,2,15);paint(23,42,3,18);
    paint(width-3,5,3,6);
    expectedMaterial=material();const initialMaterial=expectedMaterial.slice();
    for(let i=1;i<=steps;i++){
      if(i===65){
        w.universe_push_undo(u);
        const before=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
        const empty=[];
        for(let dx=-2;dx<=2;dx++)for(let dy=-2;dy<=2;dy++){
          const at=((22+dx)*height+12+dy)*4;
          if(dx*dx+dy*dy<=4 && !before[at])empty.push(at);
        }
        paint(22,12,4,22);
        const after=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
        for(const at of empty)assert.deepEqual([...after.slice(at,at+3)],[22,4,0]);
        expectedMaterial=[initialMaterial[0],initialMaterial[1]+4*empty.length];assert.deepEqual(material(),expectedMaterial);
      }
      if(i===81){assert(w.universe_pop_undo(u));assert.deepEqual(material(),initialMaterial);const before=countWater();paint(42,14,5,3);expectedMaterial=[initialMaterial[0]+countWater()-before,initialMaterial[1]];assert.deepEqual(material(),expectedMaterial);}
      if(i===97)w.universe_heat_brush(u,42,18,7,5);
      w.universe_tick(u);
      if(i%8===0)checkpoint(i);
    }
    assert.deepEqual(material(),expectedMaterial);
    return hash.digest("hex");
  } finally {w.__wbg_universe_free(u,0);}
}

for(const [w,h,day,steps] of [[93,79,0,512],[300,300,30,160],[450,450,12,160]])replay(w,h,day,steps);
assert.equal(parity.length,0);assert.equal(recorded.length,104);
console.log(JSON.stringify({actualNativeWasmParity:104,actualRows:recorded,actualBrushDebitsAndUndo:true}));
