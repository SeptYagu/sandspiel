const nativeOnly=process.argv[2]==="--native";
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
// The ordinary original command (no fourth argument) retains the exact old
// default contract. An explicit research/opt-in mode selects only its already
// independently measured new cumulative physical end hashes. All resource,
// early prefix, brush, undo, fixture and 104 native parity checks below remain.
const organicMode=process.argv[4];
if(organicMode!==undefined){
  assert(["root","second"].includes(organicMode),"unknown explicit Organic replay contract");
  const measured=require("./organic-root-replay-pins.json");
  assert.equal(measured.schema,1);
  assert.equal(measured.sourceCandidateTree,"4b880c6688b60e2bc7978a9e19c02879269ebaaa");
  const selected=measured.arms[organicMode].cases;
  assert.equal(selected.length,cases.length);
  for(let i=0;i<cases.length;i++){
    const [x,y,d,t,oldEnd]=cases[i], p=selected[i];
    assert.deepEqual([p.width,p.height,p.day,p.steps],[x,y,d,t]);
    assert.equal(p.openPrefix,previous[x].prefix);
    assert.equal(p.openLedger,previous[x].ledger);
    assert.match(p.openEnd,/^[a-f0-9]{64}$/);
    assert.notEqual(p.openEnd,oldEnd);
    cases[i][4]=p.openEnd;
  }
}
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
        assert.equal(hash.copy().digest("hex"),previous[width].prefix,"early ecology drift");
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
    return run(cells,heat,step,u);
  } finally {w.__wbg_universe_free(u,0);}
}

for(const energy of [58,59,79,80])fixture(9,(cells,heat,step)=>{
  const i=(4*9+4)*4;
  cells().set([24,energy,0,0],i);
  cells().set([15,30,0,0],i+4);
  heat.fill(20);
  step(8);
  assert.equal(cells()[i],24);
  assert.equal(cells()[i+1],energy===58?100:energy);
  assert.equal(cells()[i+4]===15,energy>58);
});

function vector(u,name,...args) {
  const [ptr,len]=w["universe_"+name](u,...args);
  try { return Array.from(new Int32Array(w.memory.buffer,ptr,len)); }
  finally { w.__wbindgen_free(ptr,len*4,4); }
}
for(const id of [19,25])for(const cover of ["dark","earth","litter","dry","deep"]){
  fixture(12,(cells,heat,step,u)=>{
    const col=5*12*4;
    const put=(y,s,a=0,b=0)=>cells().set([s,a,b,0],col+4*y);
    for(let i=0;i<6;i++)put(i,0);
    if(cover==="dark"){put(5,1);w.universe_restore_simulation_ticks(u,4800);}
    if(cover==="earth"||cover==="deep")for(let j=0;j<(cover==="deep"?4:3);j++)put(5-j,22,7,5);
    if(cover==="litter")for(let k=3;k<=5;k++)put(k,23,0x43);
    put(6,id,30);
    for(let k=7;k<11;k++)put(k,22,8,cover==="dry"?0:6);
    heat.fill(20);
    const report=vector(u,"spot_report",5,6);
    assert.equal(report[8],cover==="deep"?7:cover==="dry"?1:0);
    if(cover==="dark")assert.equal(report[1],0);
    const resources=()=>vector(u,"ecology_stats").slice(25,27);
    const ledger=resources();
    let sprouted=false,tip=false;
    for(let t=0;t<16;t++){
      step(8);
      assert.deepEqual(resources(),ledger);
      sprouted ||= cells()[col+24]===(id===19?11:27);
      tip ||= cells()[col+12]===(id===19?11:28);
    }
    assert.equal(sprouted,cover!=="deep"&&cover!=="dry","sprout "+id+" "+cover);
    if(cover==="earth"||cover==="litter")assert(tip,"no emerged tip "+id+" "+cover);
  });
}
for(const id of [19,25])fixture(12,(cells,heat,step,u)=>{
  const i=(5*12+6)*4;
  w.universe_restore_simulation_ticks(u,30*9600+4800);
  cells().set([id,30,0,0],i);
  for(let j=1;j<=4;j++)cells().set([22,8,6,0],i+4*j);
  const ledger=()=>vector(u,"ecology_stats").slice(25,27);
  const initial=ledger();
  heat.fill(20);
  const probe=vector(u,"spot_report",5,6);
  assert.equal(probe[1],0);
  assert.equal(probe[8],0);
  for(let j=0;j<16&&cells()[i]===id;j++)step(8);
  assert.equal(cells()[i],id===19?11:27);
  assert.deepEqual(ledger(),initial);
  // A warm winter night can give way to a lethal frost. The seedling
  // must return its real stored water and minerals to litter.
  new Int16Array(w.memory.buffer,w.universe_temperatures(u),144).fill(-32);
  step(8);
  assert.equal(cells()[i],23);
  assert.deepEqual(ledger(),initial);
  console.log("WASM_WINTER",id,"warm germination then frost, ledger",initial);
});
// In a wide bed, water can move and grains may be displaced. Checking
// only the seed cell misses saplings that never unfold their first leaf.
for(const cover of ["earth","litter","mixed","water"])fixture(12,(cells,heat,step,u)=>{
  const at=(x,y)=>(x*12+y)*4;
  const put=(y,id,a=0,b=0)=>cells().set([id,a,b,0],at(5,y));
  for(let x=2;x<9;x++)for(let y=0;y<11;y++){
    cells().set(y<7?[0,0,0,0]:[22,8,6,0],at(x,y));
  }
  for(let y=3;y<=5;y++){
    if(cover==="earth")put(y,22,7,5);
    if(cover==="litter")put(y,23,0x43);
    if(cover==="water")put(y,3,110);
  }
  if(cover==="mixed"){put(5,23,0x43);put(4,3,110);put(3,22,7,4);}
  put(6,25,30);
  heat.fill(20);
  const stats=()=>vector(u,"ecology_stats");
  const ledger=stats().slice(25,27);
  let firstLeaf=0;
  for(let tick=8;tick<=9600;tick+=8){
    step(8);
    if(tick>768&&tick%120!==0)continue;
    const sample=stats();
    assert.deepEqual(sample.slice(25,27),ledger);
    const data=cells();
    const leaves=sample[30];
    if(!firstLeaf&&leaves)firstLeaf=tick;
    if(tick===9600){
      assert(firstLeaf>0&&leaves>0&&data[at(5,6)]===27&&data[at(5,7)]===26,
        "rooted sapling lost its crown in "+cover+" first leaf at "+firstLeaf);
      console.log("WASM_SAPLING",cover,"first leaf",firstLeaf,"day one leaves",leaves);
    }
  }
});
for(const fluid of [3,20])fixture(12,(cells,heat,step,u)=>{
  const col=4*12*4;
  const path=fluid===3?[3,11,27,26,23,28,0]:[0,11,27,26,23,28,20];
  path.forEach((kind,y)=>cells().set([kind,kind===23?0x34:60,kind===20?128:0,0],col+4*y));
  const resources=()=>vector(u,"ecology_stats").slice(25,27);
  const initial=resources();
  if(fluid===3){
    step(4);
    assert.equal(cells()[col],3);
    w.universe_push_undo(u);
    step(1);
    assert.equal(cells()[col+24],3);
    assert(w.universe_pop_undo(u));
    assert.equal(cells()[col],3);
  }
  step(1);
  assert.equal(cells()[col+(fluid===3?24:0)],fluid);
  assert.deepEqual(resources(),initial);
});
console.log("WASM_HABITAT dark and shallow emergence, mixed pore passage, undo and resources matched");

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

// Cell 5 conserves water at 128 and 256, and vents at the sunlit
// wrap at 17536. Start one tick earlier to exercise a second uptake.
for(const [start,energy,water] of [
  [127,63,2],[128,56,1],[255,63,2],[256,56,1],
  [17535,77,1],[17536,78,0]
]){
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
  assert.deepEqual(results[0].slice(0,3),[11,energy,water],"grass exchange at "+start);
}
const drift=[];
for(const [x,y,d,t,expected] of cases) {
  const actual=replay(x,y,d,t);
  if(actual!==expected)drift.push({x,y,d,t,expected,actual});
  else console.log("WASM_REPLAY",x,y,"matched reviewed dispatch and resource ledger at",t/8,"checkpoints");
}
assert.deepEqual(drift,[],"simulation drift; review all changed fixtures before updating a baseline");
