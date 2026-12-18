import assert from "node:assert/strict";
import {readSharedBed,captureSharedBed,restoreSharedBed} from "../js/shared-bed-checkpoint.mjs";
const seed=19|(80<<8)|(0xc4<<16),litter=23|(0xf4<<8)|(96<<16);
const packedTemperature=(birth,temp)=>((birth<<16)|(temp&65535))>>>0;
const ok=[1,seed,packedTemperature(65535,-100),300*299+298,litter,1400];
assert.equal(readSharedBed(5,undefined,300),undefined);
assert.deepEqual(readSharedBed(6,ok,300),ok);
assert.deepEqual(readSharedBed(6,[],450),[]);
for(const bad of [null,undefined,{},[1],[1,seed,0],[1,litter,65536],[1,seed,packedTemperature(1,-101)],
  [1,seed,packedTemperature(1,1401)],[300,seed,65536],[299,seed,65536],[90000,seed,65536],
  [1,seed,65536,1,seed,65536],[2,seed,65536,1,seed,65536],
  [1,25,65536],[1,19|(101<<8),65536],[1,19|(7<<16),65536],[1,19|(0xf0<<16),65536],
  [1,23|(97<<16),0],[1,23|(7<<8),0],[1.5,seed,65536],[1,-1,65536],[1,seed,0x100000000],
  Array(3*8192+3).fill(0)])assert.throws(()=>readSharedBed(6,bad,300));
for(const v of [1,2,3,4,5]) assert.throws(()=>readSharedBed(v,ok,300));
let state=Uint32Array.from(ok);
const u={shared_bed_checkpoint:()=>state, restore_shared_bed_checkpoint:words=>{state=words;return true;}};
assert.deepEqual(captureSharedBed(u,300),{sharedBed:ok});restoreSharedBed(u,undefined);
assert.deepEqual(captureSharedBed(u,300),{});
console.log("Shared-bed snapshots: finite, typed, ordered, versioned, exact words and fallback.");
