import assert from "node:assert/strict";
import {makeFrameStepper,SPEEDS,BASE_TPS} from "../js/simulation-speed.mjs";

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
assert.equal(frame(p,51),2,"recover only unspent credit");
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
console.log("Clock: 30-144 Hz, all speeds, budget, pause, background and reset passed");
