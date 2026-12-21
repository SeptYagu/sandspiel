import assert from "node:assert/strict";
import {DAY_TICKS as D} from "../js/observation-history.mjs";
import {validateBirthObservation,validateGrassGerminations,validateGrassSeedBirths as read} from "../js/birth-observation.mjs";

const first=12, until=(first+55)*D, since=first*D+1200;
const full=[since];
for(let i=0;i<56;i++)full.push(first+i,i+3,59-i);
assert.equal(read(undefined,until),undefined);
assert.deepEqual(read(full,until),full);
const copy=read(full,until);
copy[2]=42;
assert.equal(full[2],3);
assert.throws(()=>validateGrassGerminations(full,until),/Invalid grass germination/);
assert.throws(()=>validateBirthObservation(full,until),/Invalid animal birth/);
assert.deepEqual(read([until,67,0,0],until),[until,67,0,0]);
for(const wrong of [
  full.slice(0,-3),[...full,68,0,0], [until+1,67,0,0], [until,66,0,0],
  [until,67,0,-1],[until,67,1.2,0],[until,67,0,2**32],null,undefined,
]){
  if(wrong===undefined)continue;
  assert.throws(()=>read(wrong,until),/Invalid grass seed birth observation/);
}
const expired=[since,...full.slice(4),68,0,0];
assert.deepEqual(read(expired,until+D),expired);
console.log("Grass seed birth codec: exact 56-day window, optional older data, strict atomic input validation");
