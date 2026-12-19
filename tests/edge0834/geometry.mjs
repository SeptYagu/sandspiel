import fs from 'node:fs';import assert from 'node:assert/strict';import {createHash} from 'node:crypto';
import {VERSION,generateWorld} from '../../js/worldgen.mjs';
import {optIn,scan,qualified} from './edge.mjs';
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const digest=b=>createHash('sha256').update(Buffer.from(b.buffer,b.byteOffset,b.byteLength)).digest('hex');
function audit(c,n){const hist=new Map();const ledger={liquid:0,soilWater:0,minerals:0,seeds:0};
 for(let i=0;i<c.length;i+=4){let bits=c[i]*0x1000000+c[i+1]*0x10000+c[i+2]*256+c[i+3];hist.set(bits,(hist.get(bits)||0)+1);if(c[i]===S.Water)ledger.liquid++;if(c[i]===S.Soil){ledger.soilWater+=c[i+2];ledger.minerals+=c[i+1];}if(c[i]===S.Seed)ledger.seeds++;}
 return {hist,ledger};
}
function edgeSet(c,n){const v=scan(c,n);return qualified(c,n,v.h,v.wet,v.seeds);}
const rows=[], events={};
assert.equal(VERSION,1);
for(const env of ['grassland','wetland','mountain','desert'])for(const n of [300,450]){
 const seed='ordinary-buffer-0804/'+env+'/'+n;
 const gen=()=>generateWorld(n,seed,env,S),base=gen(),baseSHA=digest(base.cells),v1=gen();
 const a=optIn(base.cells,n),b=optIn(v1.cells,n);
 assert.equal(digest(base.cells),baseSHA);assert.equal(digest(v1.cells),baseSHA);
 assert.deepEqual(a.cells,b.cells);assert.deepEqual(a.events,b.events);assert.deepEqual(a.fail,b.fail);
 assert.deepEqual(base.heat,v1.heat);assert.equal(base.terrain.simulationSeed,v1.terrain.simulationSeed);
 // Opt-in produces a cell overlay only; the v1 heat, hydrology and simulation seed are retained.
 const before=scan(base.cells,n),after=scan(a.cells,n),old=audit(base.cells,n),now=audit(a.cells,n);
 assert.deepEqual(before.h,base.height);assert.deepEqual(after.h,a.height);
 assert.deepEqual(before.seeds,after.seeds);assert.deepEqual(before.wet,after.wet);
 assert.deepEqual(old.hist,now.hist);assert.deepEqual(old.ledger,base.ledger);assert.deepEqual(now.ledger,base.ledger);
 const touched=new Set();let changed=0;
 for(const ev of a.events){
   assert.equal(ev.cut.length,ev.deposit.length);
   for(const xy of [...ev.cut,...ev.deposit]){const i=xy[0]*n+xy[1];assert.ok(!touched.has(i));touched.add(i);}
 }
 for(let i=0;i<base.cells.length;i+=4){const x=Math.floor((i/4)/n);
   const diff=base.cells[i]!==a.cells[i]||base.cells[i+1]!==a.cells[i+1]||base.cells[i+2]!==a.cells[i+2]||base.cells[i+3]!==a.cells[i+3];
   if(!diff){assert.ok(!touched.has(i/4));continue;}changed++;assert.ok(touched.has(i/4));
   assert.ok((base.cells[i]===0&&a.cells[i]===22)||(base.cells[i]===22&&a.cells[i]===0));
   assert.ok(!before.seeds.has(x)&&!before.wet.has(x)&&x>0&&x<n-1);
 }
 assert.equal(touched.size,changed);
 const q0=edgeSet(base.cells,n),q1=edgeSet(a.cells,n),added=[...q1].filter(k=>!q0.has(k)),lost=[...q0].filter(k=>!q1.has(k)),founders=new Set(added.map(k=>k.split(':')[0])).size;
 assert.deepEqual(lost,[]);if(env==='desert')assert.deepEqual(a.cells,base.cells);
 const pass=env==='desert'?changed===0:added.length>=2&&founders>=2;
 const row={env,n,seed,pass,founderCount:before.seeds.size,qualifiedBefore:q0.size,qualifiedAfter:q1.size,addedSides:added.length,gainingFounders:founders,lostSides:lost.length,movedCells:changed/2,refusals:a.fail,baseline:digest(base.cells),candidate:digest(a.cells),heat:digest(base.heat),simulationSeed:base.terrain.simulationSeed,budgets:now.ledger};
 rows.push(row);events[env+'-'+n]={added,events:a.events};console.log('EDGE_ROW '+JSON.stringify(row));
}
const pass=rows.every(r=>r.pass);fs.writeFileSync('edge-geometry.json',JSON.stringify({preregistered:'965561124765890b81e2027d81423287b902b05d',base:'f37829912585c0b737ce0f62fd0c9e63bdd4b584',pass,rows,events},null,2));
console.log('EDGE_GATE '+(pass?'PASS':'HOLD_NO_NATIVE'));if(process.env.GITHUB_OUTPUT)fs.appendFileSync(process.env.GITHUB_OUTPUT,'geometry='+String(pass)+'\n');
