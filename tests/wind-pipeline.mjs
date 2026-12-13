import assert from "node:assert/strict";
import {windPipeline,sourceBox,copySources} from "../js/wind-pipeline.mjs";
import {makeFrameStepper,makePlaybackBatch} from "../js/simulation-speed.mjs";

// Alternate reusable packets, moving, shrinking and extinguishing a
// thin source. Check every byte, including the row gaps and the last cell.
assert.equal(sourceBox(null,null),null);
assert.deepEqual(sourceBox([14,4,16,12],[13,2,15,7]),[13,2,3,10]);
for(const narrow of [true,false])for(const offset of [0,1,8]){
  const width=32,height=19,bytes=width*height*4;
  const input=new Uint8Array(new ArrayBuffer(bytes+offset),offset);
  const slots=[0,1].map(()=>({target:new Uint8Array(bytes),prior:null}));
  for(let i=0;i<200;i++){
    const slot=slots[i%2];
    const x=i%11===0?0:28+i%3;
    const source=i%7===0?null:[x,i%5,x+2,height];
    input.fill(0);
    if(source)for(let row=source[1];row<height;row++){
      input.fill(i+1,4*(row*width+x),4*(row*width+x+2));
    }
    const box=sourceBox(source,slot.prior);
    if(box)copySources(slot.target,source && input,width,box,narrow);
    assert.deepEqual(slot.target,input);
    slot.prior=source;
  }
}

// A newly allocated species cache may grow WASM on the first snapshot.
// Reacquire views, retain the captured source and fully refresh after undo.
{
  let bounds=new Uint32Array([0,0,1,1]);
  const packets=[];
  const pipeline=windPipeline({
    width:2,height:2,source:()=>bounds,burns:()=>new Uint8Array(16).fill(7),
    winds:()=>new Uint8Array(16),cells:()=>assert.fail("unexpected RGBA copy"),
    packSpecies(target,first){
      structuredClone(bounds,{transfer:[bounds.buffer]});
      bounds=new Uint32Array([0,0,1,1]);
      target.set([4,3,2,1]);
      return first?[0,0,2,2]:null;
    }
  },(msg,transfer)=>packets.push(structuredClone(msg,{transfer})),()=>{});
  for(const reset of [false,false,true]){
    if(reset){pipeline.reset();assert.equal(packets.shift().type,"reset");}
    pipeline.update();
    const p=packets.shift();
    assert.deepEqual(p.source,[0,0,1,1]);
    assert.deepEqual(p.cellBox,p.step===1?[0,0,2,2]:null);
    assert.deepEqual([...new Uint8Array(p.buffer,0,4)],[4,3,2,1]);
    assert.equal(new Uint8Array(p.buffer)[16],7);
    pipeline.receive(p);
  }
}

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
ms=54;
batch.wake();
assert.equal(ticks,1,"late reply cannot spend expired grant");
batch.start();
assert.equal(ticks,2);
batch.cancel();
open=true;
batch.wake();
assert.equal(ticks,2);
// Simulate a slow worker delivering one result every 3 ms. Its wait is
// excluded only at high speed, and never gives a second grant.
function workerBatch(speed,cost=0,excludeWorkerWait=true){
  const s={time:0,ticks:0,playing:true,ready:false};
  const clock=makeFrameStepper(speed);
  const batch=makePlaybackBatch(clock,{now:()=>s.time,eventDriven:true,excludeWorkerWait,
    running:()=>s.playing,ready:()=>s.ready,
    tick:()=>{s.ticks++;s.time+=cost;s.ready=false;},
    schedule:()=>assert.fail("worker polled")});
  batch.start();
  s.time=20;
  batch.start();
  s.reply=delay=>{s.time+=delay;s.ready=true;batch.wake();};
  return {s,clock,batch};
}
for(const speed of [1,2,5,10]){
  const {s}=workerBatch(speed);
  s.reply(14);
  assert.equal(s.ticks,speed>=5?1:0,"only fast worker replies exclude wait");
}
{
  const {s}=workerBatch(10,0,false);
  s.reply(14);
  assert.equal(s.ticks,0,"wall-time comparison path");
}
{
  const {s}=workerBatch(10);
  for(let i=0;i<12;i++)s.reply(3);
  assert.equal(s.ticks,11,"absolute expiration still applies");
}
{
  const {s}=workerBatch(10,5);
  for(let i=0;i<5;i++)s.reply(1);
  assert.equal(s.ticks,3,"never refund time spent in synchronous work");
}
{
  const {s,clock}=workerBatch(5);
  for(let i=0;i<12;i++)s.reply(1);
  assert.equal(s.ticks,6,"cannot exceed the initial frame grant");
  assert.equal(clock.behind,false);
}
for(const action of ["cancel","pause","speed"]){
  const {s,batch,clock}=workerBatch(10);
  if(action==="cancel")batch.cancel();
  if(action==="pause")s.playing=false;
  if(action==="speed")clock.set(5);
  s.reply(18);
  assert.equal(s.ticks,0);
}
console.log("Wind pipeline: early and late replies, reset, copied inputs, WASM growth, calm, deadline and cancellation passed.");
