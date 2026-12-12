const bytes=require("node:fs").readFileSync(process.argv[2]);
// The clock guard first changes the step-40 checkpoint after a weather
// update. All three fixtures retain the old full-state digest through 32.
// Water / mineral ledgers are unchanged outside the temporary soil brush
// in the winter fixture. Check its actual cost and the post-undo return.
const previous={
  93:{prefix:"a7537b8ebf476f4a467755d4556176853e02e4e6253d91d54fc7bc932f77a84a",
    ledger:"c86d98cbb5b72f567e8ef3929c900efcb0fd7bbd9ce59286040a601993fef90f"},
  300:{prefix:"4c51abf4fc4de3a7e08d6f03f846a649425d84842e45859a2fd6d7ff609197ec",
    ledger:"fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e"},
  450:{prefix:"4730726b26d8504378fed5b20ae1c88d48586284e287377753a66fb328a6d7a3",
    ledger:"b9c4b4a613186f170187839aa53a607d403d1a99fb6eeebc532b758d582077b5"}
};
const assert = require("node:assert/strict");
const {createHash} = require("node:crypto");
const parity=require("node:fs").readFileSync(process.argv[3],"utf8").split(/\r?\n/)
  .filter(line=>line.startsWith("ENGINE_PARITY "));
assert.equal(parity.length,104,"missing native replay samples");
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
        if(width===300 && [64,72,80,88].includes(step)) {
          const minerals=new Uint32Array(w.memory.buffer,ptr+26*4,1)[0];
          assert.equal(minerals,step===72||step===80 ? 11752 : 11708);
        }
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
      if(i===65){w.universe_push_undo(u);paint(22,12,4,22);}
      if(i===81){assert(w.universe_pop_undo(u));paint(42,14,5,3);}
      if(i===97)w.universe_heat_brush(u,42,18,7,5);
      if(i===33) {
        assert.equal(hash.copy().digest("hex"),previous[width].prefix,"drift before wind dispatch");
      }
      w.universe_tick(u);
      if(i%8===0)checkpoint(i);
    }
    assert.equal(ledger.digest("hex"),previous[width].ledger,"water/mineral drift at "+width);
    return hash.digest("hex");
  } finally {w.__wbg_universe_free(u,0);}
}
// Verify the same boundary cases through the published WASM ABI.
function fixture(n,run) {
  const u=w.universe_new(n,n);
  try {
    w.universe_reset(u);
    w.universe_restore_simulation_random_state(u,16,0,0);
    w.universe_confirm_calm_wind(u);
    const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const heat=new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
    for(let i=0;i<n*n;i++)cells()[i*4]=1;
    const step=n=>{for(let i=0;i<n;i++)w.universe_tick(u);};
    return run(cells,heat,step);
  } finally {w.__wbg_universe_free(u,0);}
}

const deaths=[-9,-2,2,3,42,43,47,56].map(t=>fixture(8,(cells,heat,step)=>{
  const i=(4*8+4)*4;
  cells().set([24,65,0,0],i);
  heat.fill(t);
  for(let tick=8;tick<=19200;tick+=8){
    step(8);
    if(cells()[i]!==24)return tick;
  }
  throw Error("unfed predator did not die at "+t);
}));
console.log("WASM_TEMPERATURE",deaths.join(","));
assert.equal(deaths[0],8);
assert.equal(deaths[7],8);
// 65 starting energy, 3 per maintenance, 84 ecology steps per payment.
assert.equal(deaths[3],22*84*8);
assert.equal(deaths[4],22*84*8);
assert(deaths[2]*3>=2*deaths[3] && deaths[2]<deaths[3]);
assert.equal(deaths[2],deaths[5]);
assert(deaths[1]<deaths[2] && deaths[1]===deaths[6]);
for(const species of [19,25])fixture(12,(cells,heat,step)=>{
  const i=(5*12+3)*4;
  for(let k=0;k<6;k++)cells()[i+4*k]=3;
  cells().set([species,30,0,0],i+24);
  step(64);
  assert.equal(cells()[i],species);
  for(let k=1;k<7;k++)assert.equal(cells()[i+4*k],3);
});
for(const t of [-3,0,1])fixture(16,(cells,heat,step)=>{
  const i=(6*16+9)*4;
  cells().set([22,14,1,0],i);
  cells().set([22,2,1,0],i+64);
  heat.fill(t);
  step(8);
  assert.deepEqual([cells()[i+1],cells()[i+65]],t>0?[13,3]:[14,2]);
});

for(const start of [127,128,255,256]){
  const results=[0,17].map(clock=>{
    const u=w.universe_new(4,4);
    try {
      w.universe_confirm_calm_wind(u);
      w.universe_restore_simulation_ticks(u,start);
      w.universe_restore_simulation_random_state(u,16,0,2*start&255);
      const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),64);
      for(let x=0;x<4;x++)cells()[4*(4*x+3)]=1;
      cells().set([22,0,5,0],24);
      cells().set([11,55,0,clock],20);
      for(let k=start;k<Math.ceil(start/128)*128+8;k++)w.universe_tick(u);
      return [...cells().slice(20,23),...cells().slice(24,27)];
    } finally {w.__wbg_universe_free(u,0);}
  });
  assert.deepEqual(results[0],results[1],"stale ecological clock at "+start);
  assert.equal(results[0][1],start%128?77:78);
}
const drift=[];
for(const [x,y,d,t,expected] of [
  [93,79,0,512,"e197fccd181dbe15a9b93e99611e269dab2085263d4f0ca5c6aa18a6c88a166b"],
  [300,300,30,160,"c5b1b67f940ec6ef9d52811215ab29d1b060a77f8ab35ea4d210e0d6217e9f0d"],
  [450,450,12,160,"f171b2e02051a5986a62895f4ccc9c0dc8130a915a0fb471be43908c5040479b"]
]) {
  const actual=replay(x,y,d,t);
  if(actual!==expected)drift.push({x,y,d,t,expected,actual});
  else console.log("WASM_REPLAY",x,y,"matched reviewed dispatch and resource ledger at",t/8,"checkpoints");
}
assert.deepEqual(drift,[],"simulation drift; review all changed fixtures before updating a baseline");
