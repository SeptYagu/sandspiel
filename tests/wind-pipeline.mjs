import assert from "node:assert/strict";
import {windPipeline} from "../js/wind-pipeline.mjs";
import {makeFrameStepper,makePlaybackBatch} from "../js/simulation-speed.mjs";

const sent=[];
let winds=new Uint8Array(16), source=[0,0,2,2], calm=0;
const cells=new Uint8Array(16).fill(3), burns=new Uint8Array(16).fill(9);
const grids={width:2,height:2,winds:()=>winds,cells:()=>cells,burns:()=>burns,
  source:()=>source,calm:()=>calm++};
const pipe=windPipeline(grids,(msg,transfer)=>sent.push(structuredClone(msg,{transfer})),()=>{});
function answer(value) {
  const p=sent.shift();
  assert.equal(p.type,"step");
  new Uint8Array(p.buffer,0,16).fill(value);
  pipe.receive(p);
}
pipe.setWind({size:6,x:3});
pipe.update();
cells.fill(7);
burns.fill(8);
source[0]=1;
assert.equal(sent[0].source[0],0);
assert.equal(sent[0].gesture.size,6);
assert.deepEqual([...new Uint8Array(sent[0].buffer)],[...Array(16).fill(3),...Array(16).fill(9)]);
assert(!pipe.ready());
assert(pipe.ready(true));
pipe.update();
assert(!pipe.ready(true));
answer(1);
assert.equal(winds[0],1);
assert(!pipe.ready());
answer(2);
assert(pipe.ready());
assert.equal(winds[0],1,"early return must wait until after next CPU step");
const old=winds;
winds=new Uint8Array(16);
source=null;
pipe.update();
assert.equal(winds[0],2);
assert.equal(old[0],1);
assert(new Uint8Array(sent[0].buffer,16).every(x=>x===0));
pipe.update();
pipe.reset();
assert(!pipe.ready(true));
answer(3);
assert(pipe.ready(true));
answer(4);
assert.equal(winds[0],2,"stale replies after reset");
assert.equal(sent.shift().type,"reset");
pipe.update();
answer(128);
pipe.update();
assert.equal(calm,1);
assert.equal(winds[0],128);
for(let i=0;i<200;i++)pipe.update();
pipe.present();
pipe.present();
assert.deepEqual(sent.splice(0),[{type:"present"}]);
pipe.setWind({size:2});
pipe.update();
answer(99);
pipe.reset();
assert.equal(sent.shift().type,"reset");
pipe.update();
answer(128);
pipe.update();
assert.equal(winds[0],128,"held reply discarded on undo");

// Poison rows outside a partial result. They still contain an input
// snapshot and must never overwrite the previously confirmed wind.
source=[0,1,2,2];
burns.fill(0);
burns.fill(4,8);
pipe.update();
const sparse=sent.shift();
assert.deepEqual([...new Uint8Array(sparse.buffer,16)],[...burns]);
new Uint8Array(sparse.buffer,0,8).fill(255);
new Uint8Array(sparse.buffer,8,8).fill(31);
pipe.receive({...sparse,y:1,rows:1});
source=[0,0,2,1];
burns.fill(0);
burns.fill(5,0,8);
pipe.update();
assert.deepEqual([...winds],[...Array(8).fill(128),...Array(8).fill(31)]);
assert.deepEqual([...new Uint8Array(sent[0].buffer,16)],[...burns]);

// Narrow results are packed at zero. Neither side of the rectangle
// nor any row outside it may inherit the overlaid particle snapshot.
const narrow=sent.shift();
new Uint8Array(narrow.buffer,0,16).fill(251);
new Uint8Array(narrow.buffer,0,4).fill(42);
new Uint8Array(narrow.buffer,4,4).fill(43);
pipe.receive({...narrow,x:1,y:0,cols:1,rows:2});
const previous=winds;
winds=winds.slice();
pipe.update();
assert.deepEqual([...winds],[128,128,128,128,42,42,42,42,31,31,31,31,43,43,43,43]);
assert.equal(previous[4],128);
const invalid=sent.shift();
pipe.receive({...invalid,x:1,y:0,cols:2,rows:1});
assert.throws(()=>pipe.update(),/Invalid wind columns/);

let ms=0, open=false, ticks=0, run=true;
const stepper=makeFrameStepper(10);
const batch=makePlaybackBatch(stepper,{now:()=>ms,running:()=>run,eventDriven:true,
  ready:()=>open,tick:()=>{ticks++;open=false;},schedule:()=>assert.fail("worker polled")});
batch.start();
ms=20;
batch.start();
open=true;
batch.wake();
assert.equal(ticks,1);
open=true;
ms=34;
batch.wake();
assert.equal(ticks,1,"late reply cannot spend expired grant");
batch.start();
assert.equal(ticks,2);
batch.cancel();
open=true;
batch.wake();
assert.equal(ticks,2);
console.log("Wind pipeline: early and late replies, reset, copied inputs, WASM growth, calm, deadline and cancellation passed.");
