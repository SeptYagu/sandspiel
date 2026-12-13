import assert from "node:assert/strict";
import {pressureDomain} from "../js/pressure-domain.mjs";

const w=300, h=450;
const domain=pressureDomain(w,h,25);
const sources=new Uint32Array([40,200,41,201]);
const winds=new Uint8Array(w*h*4);
const at=(x,y)=>4*(y*w+x);
function complete(request,x,y){
  if(x!==undefined) {
    assert.equal(request.probe,true);
    winds[at(x,y)]=128;
    winds[at(x,y)+3]=255;
  }
  domain.receive(winds,request);
  if(x!==undefined){
    assert.equal(winds[at(x,y)],128);
    assert.equal(winds[at(x,y)+3],0);
  }
}
const cold=domain.begin(null,null);
assert.equal(cold.scissor,null);
assert.equal(cold.probe,true);
complete(cold);
const fire=domain.begin(sources,null);
sources.fill(0); // the next WASM tick reuses the box before delivery
assert.deepEqual(fire.scissor,[14,174,53,53]);
assert.equal(fire.work,null); // overwrite both full-sized targets once
complete(fire,43,198);
// Include both a non-zero raw texel and the previous source after
// projection, even if no new CPU source was injected.
const wake=domain.begin(null,null);
assert.deepEqual(wake.scissor,[10,168,64,63]);
assert.deepEqual(wake.work,[8,166,68,67]);
complete(wake,299,0);
const border=domain.begin(null,null);
assert.deepEqual(border.scissor,[269,0,31,31]);
assert.deepEqual(border.work,[8,0,292,233]);
complete(border,0,449);
const other=domain.begin(null,null);
assert.deepEqual(other.scissor,[0,419,31,31]);
assert.equal(other.work,null); // union reaches both far corners
complete(other,33,180);
domain.reset();
const brush=domain.begin(null,{x:2,y:7});
assert.equal(brush.scissor,null);
const late=domain.begin(null,null);
assert.equal(late.scissor,null);
complete(brush,10,10);
assert.equal(domain.begin(null,null).scissor,null);
domain.reset();
complete(late,12,14);
assert.equal(domain.begin(null,null).scissor,null);
const clean=domain.begin(null,null);
complete(clean);
sources.set([0,0,w,h]);
const dense=domain.begin(sources,null);
assert.equal(dense.scissor,null);
assert.equal(dense.probe,false);
complete(dense);
for(let i=0;i<6;i++){
  const full=domain.begin(null,null);
  assert.equal(full.probe,false);
  assert.equal(full.scissor,null);
  assert.equal(full.work,null);
  complete(full);
}
const retry=domain.begin(null,null);
assert.equal(retry.probe,true);
assert.equal(retry.scissor,null);
complete(retry,25,30);
const sparse=domain.begin(null,null);
assert.deepEqual(sparse.scissor,[0,0,56,61]);
assert.equal(sparse.work,null);
complete(sparse,25,30);
const denseAgain=domain.begin(sources,null);
assert.equal(denseAgain.probe,false);
domain.reset();
assert.equal(domain.begin(null,null).probe,true);
console.log("Pressure bounds: source and gradient extents, stale mask, dense fallback, reprobe, reset passed");
