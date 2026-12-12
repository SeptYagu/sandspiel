const bytes=require("node:fs").readFileSync(process.argv[2]);
// 4255e9d changes upkeep from every 448 ticks to 672 and removes the
// off-cycle cold charge. Preserve all pre-payment checkpoints from
// v0.1.104/108 plus their water & mineral totals across the entire run.
// The summer fixture never reaches a payment; it must match in full.
const previous={
  93:{step:432,prefix:"5d129c58d413c90c6ad1f70cf66261d01b7d054562fdbc877e47a972485dbb18",
    ledger:"c86d98cbb5b72f567e8ef3929c900efcb0fd7bbd9ce59286040a601993fef90f"},
  300:{step:32,prefix:"258f82039eec2fd612ad66ad8e917615e49f4551a671f975a8dd440919b2c07c",
    ledger:"a15c490b5e7ded36a8625c2e2928e19bd297ffde2cacfe905c111be70709c371"},
  450:{ledger:"b9c4b4a613186f170187839aa53a607d403d1a99fb6eeebc532b758d582077b5"}
};
const assert = require("node:assert/strict");
const {createHash} = require("node:crypto");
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
  function checkpoint(){
    // Rebind after every allocation, including calls returning vectors.
    function digest(ptr,len){hash.update(new Uint8Array(w.memory.buffer,ptr,len));}
    for(const [name,stride] of [["cells",4],["temperatures",2],["birth_stamps",2],["burns",4]]) {
      digest(w["universe_"+name](u),count*stride);
    }
    for(const name of ["weather_checkpoint","simulation_random_state","ecology_stats"]) {
      const [ptr,len]=w["universe_"+name](u);
      if(name==="ecology_stats"){
        assert(len>=27);
        ledger.update(new Uint8Array(w.memory.buffer,ptr+25*4,8));
      }
      digest(ptr,len*4);
      w.__wbindgen_free(ptr,len*4,4);
    }
    hash.update(String(w.universe_simulation_ticks(u)));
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
      if(i===previous[width].step){
        assert.equal((w.universe_simulation_ticks(u)+1)%448,0);
        assert.equal(hash.copy().digest("hex"),previous[width].prefix,"drift before upkeep");
      }
      w.universe_tick(u);
      if(i%8===0)checkpoint();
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

const deaths=[-9,0,4,5,40,41,45,56].map(t=>fixture(8,(cells,heat,step)=>{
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

const drift=[];
for(const [x,y,d,t,expected] of [
  [93,79,0,512,"9bf1922a34f05318c3e892081a737607ea347a9546d5477c383b89f020c33a95"],
  [300,300,30,160,"dcc91655ca5f1211b754ac49633b6b54c11923712d15393e0f02373d6927bd12"],
  [450,450,12,160,"8d0b26558ef36e96612869fadade096ad0838153d2024637affe0096c1e7e50e"]
]) {
  const actual=replay(x,y,d,t);
  if(actual!==expected)drift.push({x,y,d,t,expected,actual});
  else console.log("WASM_REPLAY",x,y,"matched reviewed state and v0.1.108 resource ledger at",t/8,"checkpoints");
}
assert.deepEqual(drift,[],"simulation drift; review all changed fixtures before updating a baseline");
