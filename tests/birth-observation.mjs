import assert from "node:assert/strict";
import {DAY_TICKS as D} from "../js/observation-history.mjs";
import {validateBirthObservation as read, observationDay} from "../js/birth-observation.mjs";

assert.equal(read(undefined,D),undefined);
assert.equal(observationDay(D/2-1),0);
assert.equal(observationDay(D/2),1);
const crossing=[D/2-1,0,12,0,1,0,3];
assert.deepEqual(read(crossing,D/2),crossing);
assert.notEqual(read(crossing,D/2),crossing);
assert.deepEqual(read([D,1,0,0],D),[D,1,0,0]);
const bounded=[0,...Array.from({length:28},(_,i)=>[i+2,0,0]).flat()];
assert.deepEqual(read(bounded,29*D),bounded);
for(const [invalid,tick] of [
  [[],0], [crossing,D/2-1], [[D,0,0,0],D-1],
  [[0,0,12,0,2,0,3],D/2], [[0,0,-1,3],0], [[0,0,2**32,0],0],
  [[0,0,1.5,3],0], [[0,0,"1",3],0], [[0,0,undefined,3],0], [[0,0,1,2],2**32],
  [[0,...Array.from({length:29},(_,i)=>[i,0,0]).flat()],28*D],
])assert.throws(()=>read(invalid,tick),/Invalid animal birth observation/);
console.log("PASS bounded animal birth observations, midnight, optional old saves and invalid data");
