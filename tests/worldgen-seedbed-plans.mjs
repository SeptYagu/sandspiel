import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';import {createHash} from 'node:crypto';
import {generateWorld} from '../js/worldgen.mjs';import {openingSeason} from '../js/opening-season.mjs';
import {planFiniteBasinOpenings,planFiniteBasinSeedbeds} from '../js/worldgen-basin-plans.mjs';
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};const sha=x=>createHash('sha256').update(x).digest('hex');
const fixtures=JSON.parse(readFileSync(new URL('./worldgen-seedbed-plans-fixtures.json',import.meta.url),'utf8'));assert.equal(fixtures.length,56);assert.equal(new Set(fixtures.map(q=>q.caseNumber)).size,56);
const w4fixtures=JSON.parse(readFileSync(new URL('./worldgen-seedbed-w4-fixtures.json',import.meta.url),'utf8'));assert.deepEqual(Object.keys(w4fixtures).sort(),fixtures.map(f=>f.caseNumber).sort());
let changed=0,spent=0,changed4=0,spent4=0;
function verifyPayments(w,b,m,limit,n,heatOffset,f){
 const receipts=new Map(m.donorReceipts.map(([i,x,y,old])=>{assert.ok(y>=old&&x>y&&i%n>=w.height[Math.floor(i/n)]+4&&!w.waterMask[Math.floor(i/n)]);return[i,[x,y]];}));
 let consumed=0;for(const [i,x,y]of m.seedbedReceipts){assert.ok(!receipts.has(i)&&y>x&&y<=limit&&i%n>0&&w.cells[(i-1)*4]===S.Seed&&w.cells[i*4+1]>0&&w.heat[i]+heatOffset>0);receipts.set(i,[x,y]);consumed+=y-x;}
 let water=0,mineral=0,liquid=0,seeds=0,diffs=0;for(let i=0;i<n*n;i++){const k=4*i;for(const j of [0,1,3])assert.equal(w.cells[k+j],b.cells[k+j]);if(w.cells[k+2]!==b.cells[k+2]){assert.equal(w.cells[k],S.Soil);assert.deepEqual(receipts.get(i),[b.cells[k+2],w.cells[k+2]]);diffs++;}if(w.cells[k]===S.Soil){water+=w.cells[k+2];mineral+=w.cells[k+1];}if(w.cells[k]===S.Water){water++;liquid++;}if(w.cells[k]===S.Seed){mineral++;seeds++;}}
 assert.equal(diffs,receipts.size);assert.equal(consumed,m.waterTransferred);assert.equal(m.donorReceipts.reduce((sum,[,x,y])=>sum+x-y,0),consumed);assert.deepEqual([water,mineral,liquid,seeds],[f.stock.water,f.stock.mineral,f.stock.liquid,f.stock.grass]);
 return consumed;
}

for(const f of fixtures){
 const n=f.size,{heatOffset}=openingSeason(f.season),base=generateWorld(n,f.seed,'grassland',S),before=sha(base.cells);
 const original=planFiniteBasinOpenings(base,n,S,{temperatureOffset:heatOffset}),b=original.openings.balanced;
 const r=planFiniteBasinSeedbeds(base,n,S,{temperatureOffset:heatOffset}),w=r.opening,a=f.allocation,m=r.metrics;
 assert.equal(sha(b.cells),a.sourceBalanced);assert.equal(sha(w.cells),f.cells);assert.equal(r.draftRecipe,'finite-balanced-basins-seedbed-v0');assert.deepEqual(r.baseTerrain,base.terrain);assert.ok(!Object.hasOwn(w,'terrain'));
 assert.deepEqual(w.height,b.height);assert.deepEqual(w.heat,b.heat);assert.deepEqual(w.waterMask,b.waterMask);assert.deepEqual(w.ledger,b.ledger);assert.equal(sha(base.cells),before);
 assert.deepEqual(m,{originalRemoteBurden:a.originalRemoteBurden,waterTransferred:a.waterTransferred,donorReceipts:a.donorReceipts,seedbedReceipts:a.seedbedReceipts});
 const consumed=verifyPayments(w,b,m,5,n,heatOffset,f);
 const partial=planFiniteBasinSeedbeds(base,n,S,{temperatureOffset:heatOffset,targetWater:4}),w4=partial.opening,m4=partial.metrics,record=w4fixtures[f.caseNumber];
 assert.deepEqual(w4.height,b.height);assert.deepEqual(w4.heat,b.heat);assert.deepEqual(w4.waterMask,b.waterMask);assert.deepEqual(w4.ledger,b.ledger);assert.equal(sha(base.cells),before);
 assert.equal(partial.draftRecipe,r.draftRecipe);assert.deepEqual(partial.baseTerrain,r.baseTerrain);assert.ok(!Object.hasOwn(w4,'terrain'));
 assert.equal(sha(w4.cells),record.cells);assert.equal(sha(JSON.stringify(m4)),record.receiptsSha256);assert.equal(m4.originalRemoteBurden,m.originalRemoteBurden);
 const paid4=verifyPayments(w4,b,m4,4,n,heatOffset,f);assert.equal(paid4,record.units);assert.ok(paid4<=consumed);changed4+=Number(paid4>0);spent4+=paid4;
 changed+=Number(consumed>0);spent+=consumed;
}
assert.deepEqual([changed,spent],[54,3043]);
assert.deepEqual([changed4,spent4],[54,1590]);
const grass=generateWorld(300,'v1 untouched','grassland',S),grassHash=sha(grass.cells);for(const v of [0,3,4.5,6,null,'4'])assert.throws(()=>planFiniteBasinSeedbeds(grass,300,S,{targetWater:v}),RangeError);assert.equal(sha(grass.cells),grassHash);
const bad=generateWorld(300,'negative original unchanged','mountain',S);const badHash=sha(bad.cells);assert.throws(()=>planFiniteBasinSeedbeds(bad,300,S),RangeError);assert.equal(sha(bad.cells),badHash);
console.log('56 exact finite seedbed opening hashes and individual original donor receipts; 54 changed, 3043 real units reallocated; V1 and existing geometry, total W/N/seed unchanged');
console.log('56 exact W4 archived opening hashes and receipt hashes; 54 changed, 1590 real units reallocated, no new material, geometry or default changes');
