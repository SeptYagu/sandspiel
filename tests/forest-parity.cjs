// Compare the native regression fixture to the actual wasm32 release.
const fs = require("node:fs");
const assert = require("node:assert/strict");
const wasm = new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const imports = {};
for (const { module, name } of WebAssembly.Module.imports(wasm)) {
  (imports[module] ??= {})[name] = () => { throw Error(name); };
}
const w = new WebAssembly.Instance(wasm, imports).exports;
const lines = fs.readFileSync(process.argv[3], "utf8").split(/\r?\n/)
  .filter(line => line.startsWith("FOREST_PARITY "));
assert.equal(lines.length, 36, "missing native forest samples");

function vector(u, name) {
  const [ptr, n] = w["universe_" + name](u);
  const values = Array.from(new Uint32Array(w.memory.buffer, ptr, n));
  w.__wbindgen_free(ptr, n * 4, 4);
  return values;
}

function peak(grazers) {
  const u = w.universe_new(64, 64);
  try {
    const cells = () => new Uint8Array(w.memory.buffer, w.universe_cells(u), 64 * 64 * 4);
    const set = (x,y,id,ra=110,rb=0) => cells().set([id,ra,rb,0], 4*(x*64+y));
    for (let x=0; x<64; x++) {
      set(x,63,1);
      for (let y=52; y<63; y++) set(x,y,22,4,2);
      if (x>0 && x<63) set(x,51,23,64);
    }
    for (let k=0; k<8; k++) {
      for (let y=48; y<51; y++) {
        set(6+k*7,y,7);
        set(7+k*7,y,7);
      }
      if (k<4) set(5+k*7,51,18,55);
    }
    if (grazers) for (let k=0; k<6; k++) set(4+k*9,51,15,65);

    let tick=0, maximum=0;
    for (const target of [0,7,8,16,32,64,127,128,136,256,1200,2400,3600,4800,6000,7200,8400,9600]) {
      while (tick<target) { w.universe_tick(u); tick++; }
      let hash=2166136261, fungus=0, mites=0;
      const data=cells();
      for (let i=0; i<data.length; i++) {
        hash=Math.imul(hash^data[i],16777619)>>>0;
        if (i%4===0) {
          if (data[i]===18) fungus++;
          if (data[i]===15) mites++;
        }
      }
      const rng=vector(u,"simulation_random_state");
      const ledger=vector(u,"ecology_stats").slice(25,27);
      const sample=["FOREST_PARITY",grazers,tick,fungus,mites,hash,
        "["+rng.join(", ")+"]","["+ledger.join(", ")+"]"].join(" ");
      assert.equal(sample, lines.shift(), "native/WASM mismatch at tick "+tick+" grazers="+grazers);
      if (tick && tick%1200===0) maximum=Math.max(maximum,fungus);
    }
    return maximum;
  } finally { w.__wbg_universe_free(u,0); }
}
const ungrazed=peak(0), grazed=peak(1);
assert(grazed*2<ungrazed);
console.log("FOREST_PARITY matched all 36 snapshots, peaks",ungrazed,grazed);
