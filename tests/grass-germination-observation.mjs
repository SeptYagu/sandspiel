import assert from 'node:assert/strict';
import { validateGrassGerminations as read } from '../js/birth-observation.mjs';
const t=9650, a=[77,0,0,0,1,3,2];
assert.equal(read(undefined,t),undefined);
assert.deepEqual(read(a,t),a);
const b=read(a,t);b[5]=9;assert.equal(a[5],3);
for(const wrong of [[t+1,1,0,0],[77,0,0,0,3,3,2],[77,0,0,0,1,3,-1],[77,0,0,0],[77,0,0,0,1,3,2,2,0,0]]){
  assert.throws(()=>read(wrong,t),/Invalid grass germination observation/);
}
console.log('Grass germination history codec: missing, local/backup bytes and atomic validation');
