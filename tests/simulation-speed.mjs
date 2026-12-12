import assert from "node:assert/strict";
import {makeFrameStepper} from "../js/simulation-speed.mjs";
const p=makeFrameStepper();
assert.deepEqual([p.next(true),p.next(true),p.next(false)],[1,1,0]);
p.set(.5);
assert.deepEqual([p.next(true),p.next(true),p.next(true),p.next(false),p.next(true),p.next(true)],[0,1,0,0,0,1]);
p.set(2);
assert.deepEqual([p.next(true),p.next(false),p.next(true)],[2,0,2]);
assert.equal(p.set(99),1);
assert.equal(p.next(true),1);
for (const rate of [5,10]) {
  p.set(.5);
  assert.equal(p.next(true),0);
  assert.equal(p.set(rate),rate);
  assert.equal(p.next(false),0);
  assert.equal(Array.from({length:96},()=>p.next(true)).reduce((a,b)=>a+b),rate*96);
  assert.equal(makeFrameStepper(rate).next(true),rate);
}
console.log("Speed switching through 10x, pause, fractional reset and restoration passed");
