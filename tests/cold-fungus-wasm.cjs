"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs");
const m=new WebAssembly.Module(fs.readFileSync(process.argv[2]));
const imports={};
for(const {module:ns,name,kind} of WebAssembly.Module.imports(m)){
  assert.equal(kind,"function");
  (imports[ns]??={})[name]=()=>{throw new Error("Unexpected host call "+name)};
}
const w=new WebAssembly.Instance(m,imports).exports;
const cells=25,x=2,y=2,i=12;
const Fungus=18,Wood=7,Organic=23,Empty=0,Plant=11;
const cases=[
  {n:"near-freezing wet wood",t:1,f:Fungus,reserve:1,food:Wood,tt:1,rb:0,ra:0,expected:0},
  {n:"near-freezing wet leaf",t:2,f:Fungus,reserve:0,food:Organic,tt:1,rb:0,ra:33,expected:0},
  {n:"no water source",t:1,f:Fungus,reserve:0,food:Wood,tt:1,rb:0,ra:0,expected:1},
  {n:"no substrate",t:1,f:Fungus,reserve:1,food:Empty,tt:1,rb:0,ra:0,expected:6},
  {n:"frozen leaf",t:1,f:Fungus,reserve:1,food:Organic,tt:0,rb:0,ra:33,expected:6},
  {n:"colony at freezing",t:0,f:Fungus,reserve:1,food:Wood,tt:1,rb:0,ra:0,expected:4},
  {n:"other living elements unchanged",t:1,f:Plant,reserve:1,food:Wood,tt:1,rb:0,ra:0,expected:4},
  {n:"warm fungus unchanged",t:4,f:Fungus,reserve:1,food:Wood,tt:4,rb:0,ra:0,expected:0},
];
for(const c of cases){
  const u=w.universe_new(5,5);
  const a=new Uint8Array(w.memory.buffer,w.universe_cells(u),4*cells);
  a.set([c.f,18,c.reserve,0],4*i);
  a.set([c.food,c.ra,c.rb,0],4*(i+1));
  const heat=new Int16Array(w.memory.buffer,w.universe_temperatures(u),cells);
  heat[i]=c.t;heat[i+1]=c.tt;
  const [p,l]=w.universe_spot_report(u,x,y);
  const r=new Int32Array(w.memory.buffer,p,l).slice();
  assert.equal(r.length,12);
  assert.deepEqual([r[0],r[2],r[5],r[8]],[c.f,c.t,c.reserve,c.expected],c.n);
  console.log(JSON.stringify({case:c.n,temperature:r[2],water:r[5],blocker:r[8]}));
}
