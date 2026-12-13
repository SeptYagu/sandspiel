const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const path = require("node:path");
const source = readFileSync(path.join(__dirname,"../js/windReadback.js"),"utf8");
const create = new Function(source.replace(/^export /m, "") + "\nreturn createWindReadback;")();
const winds = new Uint8Array(16);
function fixture(asynchronous = true, deliver, bindOutput) {
  const fences = new Set();
  const calls = [];
  const gl = {
    PIXEL_PACK_BUFFER: 1, STREAM_READ: 2, RGBA: 3, UNSIGNED_BYTE: 4,
    SYNC_GPU_COMMANDS_COMPLETE: 5, TIMEOUT_EXPIRED: 6,
    ALREADY_SIGNALED: 7, CONDITION_SATISFIED: 8, WAIT_FAILED: 9,
    createBuffer: () => ({}), bindBuffer: (_,b) => { gl.buffer = b; },
    bufferData: (_,size) => assert.equal(size,16),
    deleteBuffer: b => calls.push(["deleteBuffer",b]),
    isContextLost: () => gl.lost,
    readPixels: (x,y,w,h,format,type,dest) => {
      assert.deepEqual([x,y,w,h,format,type],[0,0,2,2,3,4]);
      assert.equal(Boolean(gl.buffer),dest===0);
      calls.push(["read",dest]);
      if (dest!==0) dest.fill(17);
    },
    fenceSync: () => {
      if(gl.rejectFence)return null;
      const f = {};
      fences.add(f);
      return f;
    },
    flush: () => {gl.flushes=(gl.flushes||0)+1;},
    clientWaitSync: (f,flags,timeout) => {
      assert(fences.has(f));assert.equal(flags,0);assert.equal(timeout,0);
      gl.polls=(gl.polls||0)+1;
      return gl.status;
    },
    getBufferSubData: (_,start,dest) => {
      assert.equal(start,0);assert.equal(dest,winds);
      calls.push(["copy"]);dest.fill(19);
    },
    deleteSync: f => {assert(fences.delete(f));calls.push(["deleteSync"]);},
    status: 7,
  };
  return {gl,calls,fences,read:create(gl,2,2,asynchronous,deliver,bindOutput)};
}
for(const signal of ["ALREADY_SIGNALED","CONDITION_SATISFIED"]){
  const checked=fixture();
  checked.gl.status=checked.gl[signal];
  checked.read(winds);
  assert(checked.read.ready());
  assert(checked.read.take(winds));
  assert.equal(checked.gl.polls,1,"do not recheck the same signalled fence before copying");
  checked.read(winds);
  checked.gl.status=checked.gl.TIMEOUT_EXPIRED;
  assert(!checked.read.take(winds),"next fence must be checked independently");
  checked.gl.status=checked.gl[signal];
  assert(checked.read.ready());
  checked.read.discard();
  checked.read(winds);
  checked.gl.status=checked.gl.TIMEOUT_EXPIRED;
  assert(!checked.read.take(winds),"undo must discard the old signal");
  assert.equal(checked.gl.polls,4);
  checked.read.discard();
}
const early=fixture();
early.read(winds);
assert.equal(early.read.ready(),true);
assert(!early.gl.flushes);
early.gl.status=early.gl.TIMEOUT_EXPIRED;
for(let i=0;i<20;i++)assert.equal(early.read.ready(),false);
assert.equal(early.gl.flushes,1);
early.read.discard();
assert.equal(early.read.ready(),true);
early.read(winds);
assert.equal(early.read.ready(),false);
assert.equal(early.gl.flushes,2);
early.gl.lost=true;
assert.equal(early.read.ready(),true);
assert.equal(early.gl.flushes,2);
// A cropped PBO preserves neutral rows with the driver's real quantization.
// A different destination view models a growing WASM memory between ticks.
const rows=fixture();
const disk=new Uint8Array(4*5*4), storage=new Uint8Array(disk.length);
const copies=[];
let stride=0;
Object.assign(rows.gl,{
  PACK_ROW_LENGTH:10,
  bufferData:(_,bytes)=>assert.equal(bytes,disk.length),
  pixelStorei:(cap,w)=>{assert.equal(cap,10);stride=w;},
  readPixels:(x,y,w,h,_fmt,_type,offset)=>{
    const pitch=stride||w;
    assert.equal(offset,4*(y*4+x));
    for(let k=0;k<h;k++){
      const pos=4*((y+k)*4+x);
      storage.set(disk.subarray(pos,pos+4*w),offset+4*k*pitch);
    }
  },
  getBufferSubData:(_,src,out,dst=0,bytes=out.length)=>{
    copies.push([src,dst,bytes]);
    out.set(storage.subarray(src,src+bytes),dst);
  }
});
const cropped=create(rows.gl,4,5,true);
const rectangle=[1,2,2,3];
for(let i=0;i<disk.length;i++)disk[i]=i;
let view=new Uint8Array(disk.length);
cropped(view,null,rectangle);
assert(cropped.take(view));
assert.deepEqual(view,disk);
disk.fill(200,36,44);
disk.fill(220,68,76);
cropped(view,null,rectangle);
assert.equal(stride,0);
view=view.slice();
assert(cropped.take(view));
assert.deepEqual(view,disk);
cropped(view,null,rectangle);
cropped.discard();
disk.fill(126);
cropped(view,null,rectangle);
assert(cropped.take(view));
assert.deepEqual(view,disk);
assert.deepEqual(copies,[[0,0,80],[36,36,40],[0,0,80]]);
for(const failed of ["create","poll","copy"]){
  const log=[];
  const fallback=fixture(true,(_bytes,step)=>log.push(step),()=>log.push("bound"));
  fallback.gl.rejectFence=failed==="create";
  assert(!fallback.read(winds,1));
  assert(fallback.read.pending());
  fallback.gl.status=fallback.gl.WAIT_FAILED;
  if(failed==="poll"){
    assert(fallback.read.ready());
    fallback.gl.status=fallback.gl.TIMEOUT_EXPIRED;
  }
  assert.deepEqual(log,[]);
  assert(fallback.read.take(winds));
  assert(!fallback.read.pending());
  assert.deepEqual(log,["bound",1]);
  assert(!fallback.read(winds,2));
  assert(fallback.read.take(winds));
  assert(!fallback.read(winds,3));
  fallback.read.discard();
  assert(!fallback.read.pending());
  assert(!fallback.read.take(winds));
  assert.deepEqual(log,["bound",1,"bound",2]);
  assert.equal(fallback.fences.size,0);
}
const events=[];
const split=fixture(true,(bytes,tag)=>events.push([bytes[0],tag]));
split.read(winds,1);
split.gl.status=split.gl.TIMEOUT_EXPIRED;
assert.equal(split.read.take(winds),false);
assert.deepEqual(events,[]);
split.gl.status=split.gl.ALREADY_SIGNALED;
assert.equal(split.read.take(winds),true);
assert.equal(split.read.take(winds),false);
split.read(winds,2);
split.read.discard();
split.read(winds,3);
split.gl.status=split.gl.WAIT_FAILED;
assert.equal(split.read.take(winds),false);
split.read(winds,4);
assert.deepEqual(events,[[19,1],[17,4]]);
assert.equal(split.fences.size,0);

const reset = fixture();
assert.equal(reset.read(winds),false);
reset.read.discard();
assert.equal(reset.fences.size,0);
assert.equal(reset.read(winds),false);
assert.equal(reset.calls.filter(([op])=>op==="copy").length,0);
assert.equal(reset.read(winds),true);
reset.read.discard();
const a = fixture();
a.read(winds);
a.gl.status=a.gl.TIMEOUT_EXPIRED;
assert.equal(a.read.ready(),false);
for(let i=0;i<12;i++)a.read(winds);
assert.deepEqual(a.calls,[["read",0]]);
assert.equal(a.fences.size,1);
a.gl.status=a.gl.CONDITION_SATISFIED;
assert.equal(a.read.ready(),true);
for(let i=0;i<500;i++){
  a.read(winds);
  assert.equal(a.fences.size,1);
}
assert.equal(winds[0],19);
assert.equal(a.calls.filter(([op])=>op==="deleteSync").length,500);
a.gl.status=a.gl.WAIT_FAILED;
a.read(winds);
assert.equal(a.fences.size,0);
assert.equal(a.gl.buffer,null);
assert.equal(a.calls.filter(([op])=>op==="deleteBuffer").length,1);
a.read(winds);
assert.equal(winds[0],17);
assert.deepEqual(a.calls.at(-1),["read",winds]);

const b = fixture();
b.gl.rejectFence=true;
b.read(winds);
assert.equal(b.gl.buffer,null);
assert.equal(b.fences.size,0);
b.read(winds);
assert.deepEqual(b.calls.at(-1),["read",winds]);
b.gl.lost=true;
const callCount=b.calls.length;
b.read(winds);
assert.equal(b.calls.length,callCount);
const synchronous=fixture(false);
synchronous.read(winds);
assert.deepEqual(synchronous.calls,[["read",winds]]);
{
  const received=[], regions=[], calls=[];
  const gl={isContextLost:()=>false,RGBA:1,UNSIGNED_BYTE:2,readPixels(...args){
    calls.push(args);
    const [,,w,h,,,dest,start=0]=args;
    dest.fill(0,start,start+4*w*h);
  }};
  const read=create(gl,7,8,false,(...args)=>received.push(args),null,(...args)=>regions.push(args));
  const dest=new Uint8Array(7*8*4);
  read(dest,1,[2,3,3,4]);
  read(dest,2,[0,2,7,5]);
  read(dest,3,null);
  assert.deepEqual(calls,[[2,3,3,4,1,2,dest],[0,2,7,5,1,2,dest,56],[0,0,7,8,1,2,dest]]);
  assert.deepEqual(regions,[[3,4,2,3],[2,5],[0,8]]);
  assert.deepEqual(received,[[dest,1,[2,3,3,4],true],[dest,2,[0,2,7,5]],[dest,3]]);
}
for(const box of [null,[2,3,3,4],[0,2,7,5],[3,1,1,1]]){
  for(const fault of ["miss","middle","tail","permanent","lost"]){
    const dest=new Uint8Array(7*8*4).fill(53),events=[],calls=[];
    let lost=false;
    const gl={isContextLost:()=>lost,RGBA:1,UNSIGNED_BYTE:2,
      readPixels(x,y,w,h,format,type,out,start=0){
        calls.push([x,y,w,h,start]);
        if(fault==="lost"){lost=true;return;}
        if(fault==="permanent" || (calls.length===1 && fault==="miss"))return;
        const size=4*w*h;
        const skip=fault==="middle"?4*Math.floor(w*h/2)+3:size-1;
        for(let i=0;i<size;i++)if(calls.length>1 || i!==skip)out[start+i]=i%4===3?255:83;
      }};
    const read=create(gl,7,8,false,()=>events.push("deliver"),null,()=>events.push("rows"));
    if(fault==="permanent" || fault==="lost"){
      assert.throws(()=>read(dest,1,box),/Wind readback failed/);
      assert.equal(calls.length,lost?1:2);
      assert.deepEqual(events,[]);
    }else{
      assert(read(dest,1,box));
      assert.deepEqual(events,["rows","deliver"]);
      assert.equal(calls.length,2);
      assert.deepEqual(calls[1],calls[0]);
      const [,,w,h,start]=calls[0];
      for(let i=0;i<dest.length;i++)assert.equal(dest[i],
        i<start || i>=start+w*h*4?53:i%4===3?255:83);
    }
  }
}
console.log("Pass: one live fence over 500 transfers; no blocking on timeout; failed fence falls back; synchronous route unchanged.");
