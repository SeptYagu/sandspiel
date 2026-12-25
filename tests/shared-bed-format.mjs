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

// Internal candidate codec only. The exact real historical physical state
// was produced by normal native ecology, not synthesized from an assumed save.
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {checkQuarterRows,packQuarterCombined,unpackQuarterCombined} from "../js/quarter-checkpoint.mjs";
const receipt=JSON.parse(readFileSync(new URL("./quarter-storage-receipt.json",import.meta.url),"utf8"));
const q=receipt.actualQuarterWords,l=receipt.actualLegacySharedBed,size=receipt.size;
const raw=Buffer.alloc(4*q.length);
q.forEach((word,i)=>raw.writeUInt32LE(word,i*4));
assert.equal(createHash("sha256").update(raw).digest("hex"),receipt.actualPhysicalCheckpointSHA);
assert.deepEqual(checkQuarterRows(q,size),q);
let grain=0,huskQ=0,water=0;
for(let i=0;i<q.length;i+=5){
  const [,meta,,shellQ,shellWater]=q.slice(i,i+5);
  if(meta){grain++;water+=(meta>>>8)&255;}
  huskQ+=shellQ;water+=shellWater;
}
assert.deepEqual([water,grain+huskQ],receipt.actualWQ);
const readLegacy=(words,s)=>readSharedBed(6,words,s);
const combined=packQuarterCombined(l,q,size,readLegacy);
assert.deepEqual(unpackQuarterCombined(combined,size,readLegacy),{legacy:l,quarter:q});
assert.deepEqual(readSharedBed(6,l,size),l);
assert.throws(()=>readSharedBed(6,combined,size));
const invalidKey=[...q];invalidKey[0]=4*size*size;
const duplicate=[...q];duplicate[5]=duplicate[0];
const invalidMaterial=[...q];invalidMaterial[3]++;
for(const broken of [invalidKey,duplicate,invalidMaterial,q.slice(1)])assert.throws(()=>checkQuarterRows(broken,size));
assert.throws(()=>unpackQuarterCombined([0xffffffff,1],size,readLegacy));
console.log("Internal quarter codec: exact official physical receipt, Rust/JS words, original legacy format and malformed rejection.");
