const nativeOnly=false; // Research-only exact 104 native/WASM pairs. Historical pins are reported separately.
// Changes in water release affect occupancy at brush time.
// Pin both resource costs and native and release
// state at 32 ticks and at the end, and check every brush and undo cost.
const previous={
  93:{prefix:"0897b57f96a344717a464d709ba09e4f3073dcbfd539a45649b613d3ce506292",
    ledger:"c86d98cbb5b72f567e8ef3929c900efcb0fd7bbd9ce59286040a601993fef90f"},
  300:{prefix:"33fb704428047e6b1e4d8e73dd6f2b6d78f4498fe43b4f80914790c2a012e4e0",
    ledger:"fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e"},
  450:{prefix:"471512364438e171f6152bb61e3b1057c1898ac3cee9c224fe9019dced683210",
    ledger:"b9c4b4a613186f170187839aa53a607d403d1a99fb6eeebc532b758d582077b5"}
};
const assert = require("node:assert/strict");
const {createHash} = require("node:crypto");
const parity=require("node:fs").readFileSync(process.argv[3],"utf8").split(/\r?\n/)
  .filter(line=>line.startsWith("ENGINE_PARITY "));
assert.equal(parity.length,104,"missing native replay samples");
// Native replay retains the pre-meal and pre-hydration rules and pins.
// Hydration first changes samples at steps 24/16/16. Local recruitment
// and wicking change the 93 map at 40 with all resource pins intact.
// The winter 300 final pin includes the cold-rest debit change at step 120.
const cases=[
  [93,79,0,512,"9d925f2dc54709ac910525b8e714802f7122ee58c2bafbebd8e0771357b879dc"],
  [300,300,30,160,"5dfd7038e7c96b9ef21581816abfb64be147c88ef034cc9e2a3bed2c9934da08"],
  [450,450,12,160,"11d09521d25cc8a655dfbe72217a1b946c32559486c91f991468586d451a8ec6"]
];
if(nativeOnly){
  for(const [x,,,steps,expected] of cases){
    const row=t=>parity.find(line=>line.startsWith("ENGINE_PARITY "+x+" "+t+" ")).split(" ");
    assert.deepEqual([row(32)[3],...row(steps).slice(3,5)],[previous[x].prefix,expected,previous[x].ledger],
      "review ecology change for "+x);
  }
  console.log("Reviewed native checkpoints match");
  process.exit(0);
}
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
        const [initial,base,soilCost,added]={
          93:[4316,3635,48,16],300:[13660,11708,44,21],450:[20432,17546,44,16]
        }[width];
        assert.equal(minerals,base+(step===72||step===80?soilCost:0));
        assert.equal(water,initial+(step>=88?added:0));
        ledger.update(new Uint8Array(w.memory.buffer,ptr+25*4,8));
      }
      digest(ptr,len*4);
      w.__wbindgen_free(ptr,len*4,4);
    }
    hash.update(String(w.universe_simulation_ticks(u)));
    const expected=parity.shift().split(" ").slice(0,5).join(" ");
    assert.equal(["ENGINE_PARITY",width,step,hash.copy().digest("hex"),ledger.copy().digest("hex")].join(" "),
      expected,"native/WASM full-state divergence at "+width+" step "+step);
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
    for(let i=1;i<=steps;i++){
      if(i===65){
        w.universe_push_undo(u);
        const before=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
        const empty=[];
        for(let dx=-2;dx<=2;dx++)for(let dy=-2;dy<=2;dy++){
          const at=((22+dx)*height+12+dy)*4;
          if(dx*dx+dy*dy<=4 && !before[at])empty.push(at);
        }
        assert.equal(empty.length,width===93?12:11,"brush occupancy at "+width);
        paint(22,12,4,22);
        const after=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
        for(const at of empty)assert.deepEqual([...after.slice(at,at+3)],[22,4,0]);
      }
      if(i===81){assert(w.universe_pop_undo(u));paint(42,14,5,3);}
      if(i===97)w.universe_heat_brush(u,42,18,7,5);
      if(i===33) {
        console.log("HISTORICAL_PREFIX",width,hash.copy().digest("hex"),previous[width].prefix,hash.copy().digest("hex")===previous[width].prefix);
      }
      w.universe_tick(u);
      if(i%8===0)checkpoint(i);
    }
    assert.equal(ledger.digest("hex"),previous[width].ledger,"water/mineral drift at "+width);
    return hash.digest("hex");
  } finally {w.__wbg_universe_free(u,0);}
}

for(const [x,y,d,t,oldExpected] of cases){const sameSource=replay(x,y,d,t);console.log("HISTORICAL_FINAL",x,sameSource,oldExpected,sameSource===oldExpected)}
assert.equal(parity.length,0,"all 104 same-source native rows must be consumed");
console.log("RESEARCH_SAME_SOURCE_NATIVE_WASM 104/104; historical pins separately reported, never replaced");
