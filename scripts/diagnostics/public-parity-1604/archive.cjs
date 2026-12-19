'use strict';
const fs=require('node:fs'), assert=require('node:assert/strict'),crypto=require('node:crypto');
const bytes=fs.readFileSync(process.argv[2]);
assert.equal(crypto.createHash('sha256').update(bytes).digest('hex'),'427c459ce48eed5063d35858b99366e505d39c06fcaeb324c8978922aedd3c5f');
// Stage 3: collect unmodified-model control snapshots before preparing the observation-only twin (Actions only).
require('node:child_process').execFileSync('python3',[require('node:path').join(__dirname,'first-meal','prepare.py')],{stdio:['ignore',2,2]});
const mod=new WebAssembly.Module(bytes), imports={};
for(const {module:m,name,kind} of WebAssembly.Module.imports(mod)){assert.equal(kind,'function');(imports[m]??={})[name]=()=>{throw Error('unexpected import '+name);};}
const w=new WebAssembly.Instance(mod,imports).exports;
function vec(name,u){let [p,n]=w['universe_'+name](u);let out=Array.from(new Uint32Array(w.memory.buffer,p,n));w.__wbindgen_free(p,4*n,4);return out;}
function restore(u,data){let p=w.__wbindgen_malloc(data.length*4,4);new Uint32Array(w.memory.buffer,p,data.length).set(data);return w.universe_restore_shared_bed_checkpoint(u,p,data.length);}
const WIDTH=5,HEIGHT=7,N=35,SRC=15,HOST=16;
function setup(){const u=w.universe_new(WIDTH,HEIGHT);w.universe_seed_initial_simulation(u,115);
const grid=new Uint8Array(w.memory.buffer,w.universe_cells(u),N*4);
for(let x=0;x<WIDTH;x++){for(let y=3;y<6;y++)grid.set([22,6,5,0],(x*HEIGHT+y)*4);grid.set([1,0,0,0],(x*HEIGHT+6)*4);}
grid.set([19,29,50,0],SRC*4);grid.set([11,57,17,0],HOST*4);
new Int16Array(w.memory.buffer,w.universe_temperatures(u),N).fill(18);
const stamps=new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),N);stamps[SRC]=1;stamps[HOST]=1;
return u;}
function snapshot(u){return {t:w.universe_simulation_ticks(u),words:vec('shared_bed_checkpoint',u),cells:Array.from(new Uint8Array(w.memory.buffer,w.universe_cells(u)+SRC*4,12)),births:Array.from(new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u)+SRC*2,3)),temps:Array.from(new Int16Array(w.memory.buffer,w.universe_temperatures(u)+SRC*2,3)),resources:vec('ecology_stats',u).slice(25,27)};}
const u=setup(),initial=snapshot(u),rows=[initial];let witness=null,emergence=null;
for(let i=1;i<=256;i++){w.universe_tick(u);let r=snapshot(u);assert.deepEqual(r.resources,initial.resources);rows.push(r);
if(!witness&&r.words.length){witness=r;assert.equal(r.words.length,3);assert.equal(r.words[0],HOST);assert.equal(r.words[1]&255,19);assert.equal(r.cells[0],0);assert.equal(r.cells[4],11);
let other=setup();assert.equal(restore(other,r.words),1);assert.deepEqual(vec('shared_bed_checkpoint',other),r.words);w.__wbg_universe_free(other,0);}
if(witness&&!emergence&&r.words.length===0&&r.cells[0]===11)emergence=r.t;}
assert.ok(witness,'released WASM did not naturally park');console.log(JSON.stringify({initial,witness,emergence,rows}));
