import assert from "node:assert/strict";
import {validateRandomCheckpoint as validate} from "../js/random-checkpoint.mjs";
const state=[0xffffffff,0x80000000,252];
assert.deepEqual(validate(state),state);
assert.notEqual(validate(state),state);
for(const invalid of [[0,0,255],[0,0,1],[0,-1,0],[0,0,"0"],{},null,[0,0],[0,0,0,0]]) {
  assert.throws(()=>validate(invalid));
}
console.log("Random checkpoint validates exact 32-bit halves and even dispatch phase.");
