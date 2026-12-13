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
// Advection may start before the precise mask is known. Try shrinking,
// expanding, moving edged regions and a distant new source, and ensure
// the early upload covers every texel needed by the eventual projection.
function encloses(early,exact) {
  if(!early)return;
  assert(exact);
  for(let axis=0;axis<2;axis++){
    assert(early[axis]<=exact[axis]);
    assert(early[axis]+early[axis+2]>=exact[axis]+exact[axis+2]);
  }
}
for(const [x,y] of [[0,0],[1,h-1],[w-1,1],[150,225],[w-1,h-1]]){
  for(const next of [null,[18,10,20,14],[247,400,248,401],[x,y,x+1,y+1]]){
    domain.reset();
    assert.equal(domain.preview(next,false),null);
    complete(domain.begin(null,null));
    const last=domain.begin([x,y,x+1,y+1],false);
    const early=domain.preview(next,false);
    if(!next)assert(early);
    assert.equal(domain.preview(next,true),null);
    const [a,b,c,d]=last.scissor;
    winds[at(a,b)+3]=255;
    complete(last,a+c-1,b+d-1);
    assert.equal(winds[at(a,b)+3],0);
    encloses(early,domain.begin(next,false).work);
  }
}
// Padded input and compact output must identify the same nonzero support.
for(const [x,y,cols,rows] of [[0,0,1,1],[23,36,101,37],[299,449,1,1],[0,201,99,17]]){
  const packed=pressureDomain(w,h,25), full=pressureDomain(w,h,25);
  const buf=new Uint8Array(w*h*4).fill(255);
  buf.fill(0,0,cols*rows*4);
  winds.fill(0);
  for(const i of [0,Math.floor(cols*rows/2),cols*rows-1]){
    buf[i*4+3]=255;
    winds[at(x+i%cols,y+Math.floor(i/cols))+3]=255;
  }
  packed.receive(buf,packed.begin(null,false),[x,y,cols,rows],true);
  full.receive(winds,full.begin(null,false));
  assert.deepEqual(packed.begin(null,false),full.begin(null,false));
  assert.equal(buf[cols*rows*4+3],255);
  for(let i=3;i<cols*rows*4;i+=4)assert.equal(buf[i],0);
}
console.log("Pressure bounds: sources, preview coverage, stale mask, dense fallback, reprobe, reset passed");
