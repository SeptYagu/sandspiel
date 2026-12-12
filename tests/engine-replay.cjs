const bytes=require("node:fs").readFileSync(process.argv[2]);
// Golden checkpoints from v0.1.104 (8a65aae). Update only when an
// intentional change to physics, ecology or snapshot layout is reviewed.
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
  const hash=createHash("sha256");
  function checkpoint(){
    // Rebind after every allocation, including calls returning vectors.
    function digest(ptr,len){hash.update(new Uint8Array(w.memory.buffer,ptr,len));}
    for(const [name,stride] of [["cells",4],["temperatures",2],["birth_stamps",2],["burns",4]]) {
      digest(w["universe_"+name](u),count*stride);
    }
    for(const name of ["weather_checkpoint","simulation_random_state","ecology_stats"]) {
      const [ptr,len]=w["universe_"+name](u);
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
      w.universe_tick(u);
      if(i%8===0)checkpoint();
    }
    return hash.digest("hex");
  } finally {w.__wbg_universe_free(u,0);}
}
for(const [x,y,d,t,expected] of [
  [93,79,0,512,"a7895abd64f55463a560c3bd90c158b12d971e0eab91356905de700d3f3a221a"],
  [300,300,30,160,"00f0a8518d984518eca7b8475b1e6a5be8fdbe8fa428ee78023b19ac089a5a57"],
  [450,450,12,160,"8d0b26558ef36e96612869fadade096ad0838153d2024637affe0096c1e7e50e"]
]) {
  assert.equal(replay(x,y,d,t),expected,"simulation drift at "+x+"x"+y);
  console.log("WASM_REPLAY",x,y,"matched v0.1.104 at",t/8,"checkpoints");
}
