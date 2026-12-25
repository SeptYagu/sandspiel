import fs from 'node:fs';
import assert from 'node:assert/strict';
import crypto from 'node:crypto';
import {checkQuarterRows,packQuarterCombined,unpackQuarterCombined} from './quarter-checkpoint.mjs';
import {readSharedBed} from '../../js/shared-bed-checkpoint.mjs';
const src=JSON.parse(fs.readFileSync(process.argv[2]));
const digest=a=>{const b=Buffer.alloc(a.length*4);a.forEach((x,i)=>b.writeUInt32LE(x,i*4));return crypto.createHash('sha256').update(b).digest('hex');};
const out=[];
const legacy=(a,s)=>readSharedBed(6,a,s);
for(const day of src.r308BankDays){
  const x=day.selectedActualSnapshot;if(!x)continue;
  const s=day.width;assert.equal(s,day.height);
  const q=x.actualQuarterWords,l=x.actualLegacySharedBed;
  assert.equal(digest(q),day.actualPhysicalCheckpointSHA);
  assert.deepEqual(checkQuarterRows(q,s),q);
  const c=packQuarterCombined(l,q,s,legacy);
  assert.deepEqual(unpackQuarterCombined(c,s,legacy),{legacy:l,quarter:q});
  assert.deepEqual(readSharedBed(6,l,s),l);
  assert.throws(()=>readSharedBed(6,c,s));
  // Same actual rows, altered one malformed token; reject atomically.
  if(q.length){
    const bad=[...q];bad[0]=4*s*s;assert.throws(()=>checkQuarterRows(bad,s));
    const missing=q.slice(1);assert.throws(()=>checkQuarterRows(missing,s));
    if(q.length>=10){const duplicate=[...q];duplicate[5]=duplicate[0];assert.throws(()=>checkQuarterRows(duplicate,s));}
    const badtotal=[...q];badtotal[3]++;assert.throws(()=>checkQuarterRows(badtotal,s));
  }
  assert.throws(()=>unpackQuarterCombined([0xffffffff,1],s,legacy));
  out.push({day:day.day,legacyWords:l.length,quarterWords:q.length,combinedWords:c.length,sha:day.actualPhysicalCheckpointSHA});
}
assert.deepEqual(out.map(x=>x.day),[0,7,14,28,56]);
fs.writeFileSync(process.argv[3],JSON.stringify({actualRustAndJSCheckpointAgreement:true,actualCases:out},null,2)+'\n');
