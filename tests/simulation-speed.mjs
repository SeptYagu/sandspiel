import assert from "node:assert/strict";
import {makeFrameStepper,makePlaybackBatch,makePresentationClock,makeDisplayRate,SPEEDS,BASE_TPS} from "../js/simulation-speed.mjs";

function frame(p,time,budget=Infinity){
  const n=Math.min(p.next(true,time),budget);
  for(let i=0;i<n;i++)p.consume();
  return n;
}
for(const rate of SPEEDS) {
  for (const hz of [30,60,90,120,144]) {
    const p=makeFrameStepper(rate);
    let count=0;
    for(let f=0;f<=hz*10;f++)count+=frame(p,f*1000/hz);
    assert.equal(count,600*rate,rate+"x "+hz+"Hz");
    assert.ok(Math.abs(p.rate-BASE_TPS*rate)<=Math.max(1,BASE_TPS*rate*0.05));
    assert.equal(p.lostMs,0);
  }
}
const p=makeFrameStepper();
assert.equal(frame(p,0),0);
assert.equal(frame(p,10),0);
assert.equal(frame(p,50,1),1);
assert.equal(p.behind,true);
assert.equal(frame(p,51),2,"recover only unspent credit");
assert.equal(p.behind,false);
assert.equal(frame(p,1500),4,"bound long frame catch-up");
assert.ok(p.lostMs>1300 && p.rate<5);
assert.equal(p.next(false,1510),0);
assert.equal(frame(p,61510),0,"resume without a hidden minute of debt");
assert.equal(frame(p,61527),1);
assert.equal(p.lostMs,0);
assert.equal(p.rate,null);
assert.equal(p.set(99),1);
assert.equal(frame(p,0),0);
assert.equal(frame(p,15),0);
assert.equal(p.set(10),10);
assert.equal(frame(p,22),0);
assert.equal(frame(p,56),20);
p.reset();
assert.equal(frame(p,56),0);
assert.equal(frame(p,55),0);
for(const hz of [30,60,90,120,144]){
  for(const speed of SPEEDS){
    const present=makePresentationClock();
    let draws=0;
    for(let f=0;f<hz*10;f++)if(present(f*1000/hz,speed,true,false))draws++;
    assert.equal(draws,10*(speed>=5 ? 30 : hz));
  }
}
const show=makePresentationClock();
assert(show(100,10,true,false));
assert(!show(110,10,true,false));
assert(show(111,10,true,true),"edits must display immediately");
assert(show(120,10,true,false));
assert(show(125,10,false,false),"no skipping at target speed");
assert(show(126,10,true,false));
assert(show(1,10,true,false),"restart after clock change");
assert(show(60000,10,true,false));
assert(!show(60008,10,true,false),"no display debt after suspension");
const fps=makeDisplayRate();
assert.equal(fps.record(0,true),null);
for(let i=1;i<60;i++)assert.equal(fps.record(i*1000/120,i%4===0),null);
assert.equal(fps.record(500,true),30);
assert.equal(fps.record(1000,false),0);
fps.reset();
assert.equal(fps.record(61000,true),null);
assert.equal(fps.record(61100,false),null);
assert.equal(fps.record(61500,true),2);
// Exercise the production retry loop with explicit elapsed time. A
// pending timer is one future poll, never another grant of simulation time.
function playback(speed){
  const s={at:0,playing:true,available:false,checks:0,steps:0,cost:0};
  const clock=makeFrameStepper(speed);
  const batch=makePlaybackBatch(clock,{
    now:()=>s.at,
    running:()=>s.playing,
    ready:fast=>{
      assert.equal(fast,speed>=5);
      s.checks++;
      return s.available;
    },
    tick:()=>{s.steps++; s.at+=s.cost;},
    schedule:(fn,delay)=>{
      assert.equal(s.timer,undefined,"only one pending poll");
      s.delay=delay;
      return s.timer=fn;
    },
    cancelTimer:id=>{if(id===s.timer)s.timer=undefined;}
  });
  s.fire=at=>{
    s.at=at;
    const fn=s.timer;
    s.timer=undefined;
    fn();
  };
  s.batch=batch;
  s.clock=clock;
  batch.start();
  s.at=20;
  batch.start();
  return s;
}
for(const speed of [1,2,5,10]){
  const s=playback(speed);
  assert.equal(s.delay,speed>=5 ? 1 : 0);
  s.fire(21);
  assert.equal(s.steps,0);
  s.available=true;
  s.fire(22);
  assert.equal(s.steps,Math.floor(1.2*speed));
  assert.equal(s.timer,undefined);
  assert.equal(s.clock.behind,false);
}
const late=playback(5);
late.available=true;
late.fire(34);
assert.deepEqual([late.checks,late.steps,late.clock.behind],[1,0,true]);
late.batch.start();
assert.equal(late.steps,10,"unspent credit survives late callback");
const edge=playback(5);
edge.fire(33);
assert.equal(edge.timer,undefined,"no one-ms timer with one ms left");
const slow=playback(10);
slow.available=true;
slow.cost=5;
slow.fire(21);
assert.deepEqual([slow.steps,slow.clock.behind],[3,true]);
for(const cancel of ["pause","speed","reset"]){
  const s=playback(10);
  s.available=true;
  if(cancel==="reset"){
    s.batch.cancel();
    assert.equal(s.timer,undefined);
  } else {
    if(cancel==="pause")s.playing=false;
    else s.clock.set(1);
    s.fire(21);
  }
  assert.deepEqual([s.steps,s.checks],[0,1]);
}
console.log("Clock: 30-144 Hz, all speeds, pacing, GPU retry budget, pause and reset passed");
