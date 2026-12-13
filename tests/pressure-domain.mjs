import assert from "node:assert/strict";
import {pressureDomain} from "../js/pressure-domain.mjs";

const w=300, h=450;
const domain=pressureDomain(w,h,25);
const sources=new Uint8Array(w*h*4);
const winds=new Uint8Array(w*h*4);
const at=(x,y)=>4*(y*w+x);
function complete(request,x,y){
  if(x!==undefined) {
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
complete(cold);
sources[at(40,200)+2]=1;
const fire=domain.begin(sources,null);
assert.deepEqual(fire.scissor,[14,174,53,53]);
complete(fire,43,198);
// Include both a non-zero raw texel and the previous source after
// projection, even if no new CPU source was injected.
const wake=domain.begin(null,null);
assert.deepEqual(wake.scissor,[10,168,64,63]);
complete(wake,299,0);
const border=domain.begin(null,null);
assert.deepEqual(border.scissor,[269,0,31,31]);
complete(border,0,449);
const other=domain.begin(null,null);
assert.deepEqual(other.scissor,[0,419,31,31]);
complete(other,33,180);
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
sources.fill(0);
sources[at(0,0)]=1;
sources[at(w-1,h-1)+3]=1;
assert.equal(domain.begin(sources,null).scissor,null);
console.log("Pressure bounds: corners, sources, wake, brush, stale mask and reset passed");
