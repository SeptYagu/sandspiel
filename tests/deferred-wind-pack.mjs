import assert from "node:assert/strict";
import {createDeferredWindPack} from "../js/deferred-wind-pack.mjs";

async function test(mode){
  let storage, bound=null, gets=0, waited=0, deleted=0, now=0, fallback=0;
  const tasks=[],buffer={},fence={};
  const gl={
    PIXEL_PACK_BUFFER:1,STREAM_READ:2,RGBA:3,UNSIGNED_BYTE:4,SYNC_GPU_COMMANDS_COMPLETE:5,
    ALREADY_SIGNALED:6,CONDITION_SATISFIED:7,TIMEOUT_EXPIRED:8,WAIT_FAILED:9,
    createBuffer:()=>buffer,
    bindBuffer(target,value){assert.equal(target,1);bound=value;},
    bufferData(_target,size){assert.equal(bound,buffer);storage=new Uint8Array(size);},
    bufferSubData(_target,offset,bytes){assert.equal(bound,buffer);storage.set(bytes,offset);},
    readPixels(x,y,w,h,format,type,offset){
      assert.deepEqual([x,y,w,h,format,type,offset],[5,7,2,1,3,4,0]);
      assert.equal(bound,buffer);
      if(mode!=="missed")storage.set([126,126,7,255,128,130,9,0]);
    },
    fenceSync(){return mode==="missing-fence"?null:fence;},
    flush(){assert.equal(bound,null);},
    clientWaitSync(id,flags,timeout){
      assert.deepEqual([id,flags,timeout],[fence,0,0]);
      if(mode==="wait-failed")return 9;
      if(mode==="timeout" || waited++===0)return 8;
      return 7;
    },
    deleteSync(id){assert.equal(id,fence);deleted++;},
    getBufferSubData(_target,src,out,dst,length){
      assert.equal(bound,buffer);gets++;
      out.set(storage.subarray(src,src+length),dst);
    },
    isContextLost(){return mode==="lost";},
  };
  const capture=createDeferredWindPack(gl,16,{schedule:f=>tasks.push(f),now:()=>now});
  const out=new Uint8Array(12).fill(65);
  const finish=capture(out,5,7,2,1,2,()=>{
    assert.equal(bound,null);
    fallback++;
    out.set([126,126,7,255,128,130,9,0],2);
  });
  if(mode==="lost")finish.catch(()=>{});
  if(tasks.length)assert.throws(()=>capture(out,5,7,2,1,2,()=>{}),/already in use/);
  while(tasks.length){
    now+=100;
    tasks.shift()();
  }
  if(mode==="lost"){
    await assert.rejects(finish,/Lost deferred wind readback/);
    assert.equal(gets+fallback,0);
    assert.equal(deleted,1);
    return;
  }
  await finish;
  assert.deepEqual(Array.from(out),[65,65,126,126,7,255,128,130,9,0,65,65]);
  assert.equal(bound,null);
  assert.equal(fallback,mode==="ready"?0:1);
  assert.equal(deleted,mode==="missing-fence"?0:1);
  assert.equal(gets,mode==="ready" || mode==="missed"?1:0);
}
for(const m of ["ready","wait-failed","timeout","missing-fence","missed","lost"])await test(m);
console.log("Ordered deferred wind capture, offsets, failed DMA/fence, timeout and context loss passed");
