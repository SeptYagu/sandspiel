import assert from "node:assert/strict";
import {makeFrameStepper,makePresentationClock,makeDisplayRate,SPEEDS,BASE_TPS} from "../js/simulation-speed.mjs";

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
console.log("Clock: 30-144 Hz, all speeds, pacing, submitted frames, budget, pause and reset passed");
