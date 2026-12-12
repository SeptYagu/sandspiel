import assert from "node:assert/strict";
import {ageBytes,birthStamps} from "../js/age-checkpoint.mjs";
for(const size of [300,450]) {
  const ages=new Uint16Array(size*size);
  for(let i=0;i<ages.length;i++) ages[i]=(i*2439)%65536;
  const raw=ageBytes(ages);
  assert.deepEqual(birthStamps(raw,size),ages);
  assert.deepEqual([...raw.slice(0,4)],[0,0,135,9]);
  assert.throws(()=>birthStamps(raw.slice(0,-1),size));
}
console.log("Birth stamps preserve all values at 300 and 450 and reject bad length.");
