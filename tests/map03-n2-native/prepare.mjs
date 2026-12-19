// CI-only. Sign the fixture against the independent byte-for-byte static scanner.
import {makeBenches} from '../fixtures/map03-n2-benches.mjs';
import {readFileSync as read,writeFileSync as write,mkdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const sha=x=>createHash('sha256').update(x).digest('hex');
const rows=JSON.parse(read('evidence/boards.json')).rows;
for(const n of [300,450])for(const id of [1,7])for(const arm of ['A','B','C']){
const seed='rw2-N2-dev-'+String(id).padStart(2,'0'),r=rows.find(row=>row.n===n&&row.seed===seed),s=r.arm[arm];assert(r.pass);
const {cells,heat}=makeBenches(n,seed,arm);const hb=Buffer.from(heat.buffer);
assert.equal(sha(cells),s.array);assert.equal(sha(hb),s.heat);assert.equal(s.stock.grassSeeds,18);
const meta=r.arm.C.benches.map(q=>[q.c,q.y,q.signed.every(v=>v<=0)?1:-1]);
const dir='cases/'+n+'-'+id+'-'+arm;mkdirSync(dir,{recursive:true});
write(dir+'/cells',cells);write(dir+'/heat',hb);write(dir+'/meta.json',JSON.stringify(meta));
}
