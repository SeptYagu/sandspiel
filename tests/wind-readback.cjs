const assert = require("node:assert/strict");
const { readFileSync } = require("node:fs");
const path = require("node:path");
const source = readFileSync(path.join(__dirname,"../js/windReadback.js"),"utf8");
const create = new Function(source.replace(/^export /m, "") + "\nreturn createWindReadback;")();
const winds = new Uint8Array(16);
function fixture(asynchronous = true, deliver) {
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
      return gl.status;
    },
    getBufferSubData: (_,start,dest) => {
      assert.equal(start,0);assert.equal(dest,winds);
      calls.push(["copy"]);dest.fill(19);
    },
    deleteSync: f => {assert(fences.delete(f));calls.push(["deleteSync"]);},
    status: 7,
  };
  return {gl,calls,fences,read:create(gl,2,2,asynchronous,deliver)};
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
console.log("Pass: one live fence over 500 transfers; no blocking on timeout; failed fence falls back; synchronous route unchanged.");
