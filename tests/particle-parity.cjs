// Run only in release CI. Comparison modules stay in the runner's temporary
// directory. Time just the simulation and hash full state outside each batch.
const assert = require("node:assert/strict");
const fs = require("node:fs");
const { createHash } = require("node:crypto");
const { performance } = require("node:perf_hooks");

function load(file) {
  const module = new WebAssembly.Module(fs.readFileSync(file));
  const imports = {};
  for (const { module: ns, name, kind } of WebAssembly.Module.imports(module)) {
    assert.equal(kind,"function");
    (imports[ns] ??= {})[name] = () => { throw Error("unexpected host call "+name); };
  }
  return new WebAssembly.Instance(module,imports).exports;
}

const scalar = load(process.argv[2]);
const release = load(process.argv[3]);
const unfiltered = load(process.argv[4]);
const scalarWind = load(process.argv[5]);
const scalarThermal = load(process.argv[6]);
const scalarSettled = load(process.argv[7]);
const scalarEnclosed = load(process.argv[8]);
const scalarTransfers = load(process.argv[9]);
const scalarFall = load(process.argv[10]);
const scalarMinerals = load(process.argv[11]);
const scalarDepth = load(process.argv[12]);
const scalarBanks = load(process.argv[13]);
const scalarAir = load(process.argv[14]);

const windCases=["gust","storm","fire","sky","mixed-wind","dense-wind"];

// Isolate texture packing from simulation and GL. Exercise writes that
// bypass the particle pass, including erased interior cells and row tails.
function packProbe(w,n,scene){
  const u=w.universe_new(n,n);
  const pack=()=>w.universe_pack_wind_species(u);
  pack(); // allocate before taking any views
  const grid=new Uint8Array(w.memory.buffer,w.universe_cells(u),4*n*n);
  for(let i=0;i<n*n;i++){
    const band=scene==="band" && Math.abs(i%n-n/2)<32;
    grid[4*i]=scene==="mixed" || band ? i%4 : scene==="water" ? 3 : 0;
    grid[4*i+1]=i;
    grid[4*i+2]=i>>4;
    grid[4*i+3]=i>>8;
  }
  const samples=[];
  return {
    edit(i){
      const x=[n-1,i%32,n-1-i%32,n/2+i%32][i%4];
      const pos=i%4===0 ? n*n-1 : n*Math.floor(n/2)+x;
      grid[pos*4]=grid[pos*4]===6 ? 0 : 6;
      const ids=new Uint8Array(w.memory.buffer,pack(),n*n);
      const ptr=w.universe_wind_species_rect(u);
      assert(ptr);
      const rect=Array.from(new Uint32Array(w.memory.buffer,ptr,4));
      for(let j=0;j<ids.length;j++)if(ids[j]!==grid[4*j])assert.fail("species at "+j);
      pack();
      assert.equal(w.universe_wind_species_rect(u),0);
      return rect;
    },
    batch(i){
      const t=performance.now();
      for(let j=0;j<64;j++)pack();
      if(i>=0)samples.push((performance.now()-t)*1000/64);
    },
    median(){return +samples.sort((a,b)=>a-b)[4].toFixed(2);},
    close(){w.__wbg_universe_free(u,0);}
  };
}
for(const n of [300,450])for(const scene of ["air","water","mixed","band"]){
  const a=packProbe(scalarWind,n,scene),b=packProbe(release,n,scene);
  try{
    for(let i=0;i<64;i++)assert.deepEqual(b.edit(i),a.edit(i));
    for(let i=-3;i<9;i++){
      if(i%2){a.batch(i);b.batch(i);}
      else {b.batch(i);a.batch(i);}
    }
    console.log("WIND_PACK_WASM",n,scene,"scalar/release us per pack",a.median(),b.median());
  } finally {a.close();b.close();}
}

function world(w,n,scene) {
  const u=w.universe_new(n,n);
  w.universe_reset(u);
  // Cross the winter boundary during the phase-change replay.
  w.universe_restore_simulation_ticks(u,scene==="phase-edge" ? 30*9600-4800-96 : 112);
  w.universe_restore_simulation_random_state(u,16,0,224);
  w.universe_confirm_calm_wind(u);
  const driven=windCases.includes(scene);
  function drive(){
    // Invalidate the calm shortcut. Keep the same input on both paths.
    const wind=new Uint8Array(w.memory.buffer,w.universe_winds(u),4*n*n);
    for(let x=0;x<n;x++)for(let y=0;y<n;y++){
      const i=4*(x*n+y);
      const inside=scene==="storm" || scene==="sky" ||
        (scene==="gust" && Math.abs(x-n/2)<12 && Math.abs(y-n/2)<12);
      wind[i]=inside?48:128;
      wind[i+1]=inside?183:126;
      wind[i+2]=scene==="fire"?0:(x+y)%256;
    }
  }
  if(driven)drive();
  const grid=new Uint8Array(w.memory.buffer,w.universe_cells(u),4*n*n);
  const temps=new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
  for(let x=0;x<n;x++)for(let y=0;y<n;y++){
    const i=4*(x*n+y);
    let kind=0;
    if(scene==="shallow"){
      kind=y===n-1 ? 1 : y>=n-10 ? 3 : 0;
    } else if(scene==="channels"){
      // Water trapped between walls and alternating stone banks. Remove
      // part of the bank during the normal edit and undo replay.
      kind=y===n-1 ? 1 : x%4===0 ? 1 : x%4===2 ? 13 : 3;
    } else if(scene==="shower"){
      // Isolated falling pairs, alternating species and pore delays.
      kind=y===n-1 ? 1 : (y+x)%3===0 ? (x%2 ? 3 : 2) : 0;
      temps[i/4]=kind ? 23 : 12;
    } else if(scene==="falling"){
      kind=y===n-1 ? 1 : y<n/3 ? (x%3===1 ? 3 : 2) : 0;
    } else if(scene==="strata"){
      // Stable bands at changing offsets, including short column tails.
      kind=y===n-1 ? 1 : 2+(Math.floor((y+7)/64)%2);
      if(y%64===56)kind=1;
    } else if(scene==="seams"){
      // A sand front sinks into water. Gaps and counters around word
      // boundaries exercise both marked destinations and scalar fallback.
      kind=y===n-1 ? 1 : y<n/3 ? 0 : y<n/2 ? 2 : 3;
      if(x%17===1 && (y%64===63 || y%64===0) && y<n-1)kind=0;
    } else if(scene==="phase-edge"){
      // Cold water, ice, ordinary and humid vapor, lava and a boiling
      // pocket on both sides of an eight- or sixteen-cell boundary.
      const row=y%32;
      if(x%13===0 && [0,7,8,15,16,31].includes(row)){
        const k=[0,7,8,15,16,31].indexOf(row);
        kind=[3,9,20,20,8,3][k];
        temps[i/4]=[-2,2,85,85,700,100][k];
      } else if(y>n-8)kind=13;
    } else if(scene==="gradient"){
      // Vary nearly every bond. A failed shortcut must remain cheap.
      kind=13;
      temps[i/4]=((127*x+559*y+3*x*y)%1501)-100;
    } else if(scene==="fire"){
      // The native fire benchmark has roughly seven eighths empty sky.
      const surface=n-Math.floor(n/8)-1;
      if(y>surface)kind=7;
      else if(y===surface && x%5<2)kind=6;
    } else if(scene==="sky"){
      // Includes long empty stretches with walls and sparse airborne cells
      // straddling consecutive spans. Strong wind can move them across edges.
      if(y===n-1 || (x%11===0 && y%7===0))kind=1;
      else if(x%23===1 && y%64===15)kind=4;
      else if(x%31===2 && y%32===16)kind=21;
    } else if(scene==="mixed-wind")kind=[0,1,2,3,13,22][(x+5*y)%6];
    else if(scene==="dense-wind")kind=13;
    else if(y===n-1)kind=1;
    else if((scene==="water" || driven) && y>=n/2)kind=3;
    else if(scene==="sand" && y>=n/2)kind=2;
    else if(scene==="ground" && y>=n/2)kind=y>=n*0.75 ? 13 : 22;
    else if(scene==="mixed" && y>=n/4)kind=[0,1,2,3,13,22][(x+5*y)%6];
    grid[i]=kind;
    grid[i+1]=kind===22 ? 8 : kind===7 ? 0 : kind>1 ? 110 : 0;
    grid[i+2]=scene==="shower" && kind===3 ? [0,5,64,128,192][y%5] :
      kind===22 ? 4 : kind===7 ? 90 :
      scene==="phase-edge" && kind===20 && y%32===15 ? 128 : 0;
  }
  if(scene==="seams" || scene==="strata"){
    for(let i=0;i<grid.length;i+=4){
      if(grid[i]!==2 && grid[i]!==3)continue;
      const pos=i/4;
      grid[i+1]=100+pos%50;
      if(scene==="seams" && grid[i]===3 && pos%97===0)grid[i+2]=pos%2?3:128;
      grid[i+3]=pos%256;
    }
  }
  if(scene==="fire")w.universe_initialize_temperatures(u);
  function digest(){
    const hash=createHash("sha256");
    function add(ptr,length){hash.update(new Uint8Array(w.memory.buffer,ptr,length));}
    for(const [key,bytes] of [["cells",4],["temperatures",2],["birth_stamps",2],["burns",4]]){
      add(w["universe_"+key](u),bytes*n*n);
    }
    for(const key of ["ecology_stats","simulation_random_state","weather_checkpoint"]){
      const [ptr,len]=w["universe_"+key](u);
      add(ptr,len*4);
      w.__wbindgen_free(ptr,len*4,4);
    }
    hash.update(String(w.universe_simulation_ticks(u)));
    return hash.digest("hex");
  }
  const samples=[];
  return {
    batch(index){
      // Open a cross-group gap after warmup, then restore and remeasure.
      if(index===3){
        w.universe_push_undo(u);
        w.universe_paint(u,Math.floor(n/2),32*Math.floor(n/40),5,0);
      }
      if(index===4){
        assert(w.universe_pop_undo(u));
        if(driven)drive(); // Undo clears winds independently of particle state.
      }
      const start=performance.now();
      for(let t=0;t<16;t++)w.universe_tick(u);
      if(index>=0)samples.push((performance.now()-start)*1000/16);
    },
    digest,
    median(){return Math.round(samples.sort((a,b)=>a-b)[samples.length>>1]);},
    close(){w.__wbg_universe_free(u,0);}
  };
}

for(const n of [300,450])for(const scene of ["empty","water","sand","ground","mixed","strata","seams","channels","falling",...windCases]){
  const driven=windCases.includes(scene);
  compare(driven?unfiltered:scalar,n,scene,driven?"WIND_MOTION_WASM":"PARTICLE_WASM");
  if(driven)compare(scalarWind,n,scene,"WIND_SPANS_WASM");
}

for(const n of [300,450])for(const scene of ["falling","shower","mixed","seams","ground","water","sand"]){
  compare(scalarFall,n,scene,"FALL_WASM");
  compare(scalarMinerals,n,scene,"MINERAL_WASM");
}

for(const n of [300,450])for(const scene of ["water","channels","shallow","strata","sand","mixed","falling","seams"]){
  compare(scalarDepth,n,scene,"DEPTH_WASM");
  compare(scalarBanks,n,scene,"BANKS_WASM");
}

for(const n of [300,450])for(const scene of ["water","channels","falling","seams","mixed"]){
  compare(scalarEnclosed,n,scene,"ENCLOSED_WASM");
  compare(scalarTransfers,n,scene,"TRANSFER_WASM");
}

for(const n of [300,450])for(const scene of ["water","sand","strata","seams","mixed"]){
  compare(scalarSettled,n,scene,"SETTLED_WASM");
}

for(const n of [300,450])for(const scene of ["empty","water","mixed","fire","ground","phase-edge","gradient"]){
  compare(scalarThermal,n,scene,"THERMAL_WASM");
}

for(const n of [300,450])for(const scene of ["empty","sky","fire","gradient","phase-edge","seams","mixed-wind","dense-wind"]){
  compare(scalarAir,n,scene,"AIR_SPANS_WASM");
}

function compare(reference,n,scene,label){
  const a=world(reference,n,scene), b=world(release,n,scene);
  try {
    assert.equal(a.digest(),b.digest());
    for(let i=-2;i<9;i++){
      if(i%2){b.batch(i);a.batch(i);}
      else {a.batch(i);b.batch(i);}
      assert.equal(a.digest(),b.digest(),"particle divergence "+[n,scene,i]);
    }
    console.log(label,n,scene,
      reference===unfiltered?"unfiltered/release us per tick":"scalar/release us per tick",a.median(),b.median(),
      "12 matching snapshots including edits and undo");
  } finally {a.close();b.close();}
}
