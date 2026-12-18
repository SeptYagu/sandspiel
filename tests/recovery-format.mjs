import assert from "node:assert/strict";
import {recoveryFormat as version} from "../js/recovery-format.mjs";
assert.equal(version(undefined,false,1),1);
assert.equal(version(undefined,true,1),2);
assert.equal(version(1,false,1),1);
for(const fmt of [2,3,4,5,6]){
  assert.equal(version(fmt,true,1),fmt);
  assert.equal(version(fmt,true,fmt),fmt);
  assert.throws(()=>version(fmt,false,1),/thermal state/);
}
assert.throws(()=>version(undefined,false,5),/thermal state/);
for(const fmt of [null,"5",0,7,99,3.5,{},NaN]){
  assert.throws(()=>version(fmt,true,5),/Unsupported/);
}
assert.throws(()=>version(undefined,true,3),/older than the committed world/);
assert.equal(version(undefined,true,2),2);
for(let committed=2;committed<=6;committed++){
  for(let incoming=1;incoming<committed;incoming++){
    assert.throws(()=>version(incoming,true,committed),/older than the committed world/);
  }
}
console.log("Legacy format inference, thermal requirements and non-downgrading recovery passed");
