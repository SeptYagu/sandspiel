import assert from 'node:assert/strict';import {createHash} from 'node:crypto';import {readFileSync,mkdirSync,writeFileSync} from 'node:fs';import {join} from 'node:path';
import {generateWorld} from '../../js/worldgen.mjs';import {openingSeason} from '../../js/opening-season.mjs';import {planFiniteBasinOpenings} from '../../js/worldgen-basin-plans.mjs';
import {prioritizeSeedbedsFromReference} from './seedbed-water-plan.mjs';
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const hash=b=>createHash('sha256').update(b).digest('hex');
const source=(p,expected)=>{const b=readFileSync(new URL(p,import.meta.url));assert.equal(createHash('sha1').update('blob '+b.length+'\0').update(b).digest('hex'),expected);};
source('../../js/worldgen.mjs','f8feedfafe529603e31d99b0ed96e5418f8b8136');
source('../../js/worldgen-basin-plans.mjs','472142a8b446dc196b63cc2adc9f862b82aa8270');
function measure(w,n){
 const stock={water:0,mineral:0,soilWater:0,soilMineral:0,liquid:0,grass:0,tree:0,fungi:0,organic:0};
 const lakeColumns=[],list=[],all=[];const at=(x,y)=>w.cells[4*(x*n+y)];
 for(let x=0;x<n;x++){
  let has=false;
  for(let y=0;y<n;y++){
   const i=x*n+y,k=4*i,id=w.cells[k],a=w.cells[k+1],b=w.cells[k+2];assert.equal(w.cells[k+3],0);
   if(id===S.Water){assert.ok(y<w.height[x]&&a===0&&b===0);has=true;stock.liquid++;stock.water++;all.push(i);}
   else if(id===S.Soil){assert.ok(a<=15&&b<=6);stock.soilWater+=b;stock.soilMineral+=a;stock.water+=b;stock.mineral+=a;}
   else if(id===S.Seed){assert.ok(y===w.height[x]-1&&at(x,y+1)===S.Soil&&w.cells[k+5]>0&&w.cells[k+6]>0&&w.heat[i+1]>0);assert.ok(a===30&&b===0);stock.grass++;stock.mineral++;list.push({x,y,kind:'grass',water:w.cells[k+6],mineral:w.cells[k+5]});}
   else assert.ok([S.Empty,S.Sand,S.Stone,S.Wall].includes(id)&&a===0&&b===0);
  }
  if(has){lakeColumns.push(x);assert.equal(at(x,w.height[x]-1),S.Water);assert.equal(at(x,w.height[x]),S.Soil);}
 }
 assert.equal(stock.liquid,w.ledger.liquid);assert.equal(stock.grass,w.ledger.seeds);assert.equal(stock.mineral,w.ledger.minerals+w.ledger.seeds);assert.equal(stock.water,w.ledger.liquid+w.ledger.soilWater);
 assert.deepEqual(lakeColumns,[...w.waterMask.keys()].filter(x=>w.waterMask[x]));
 let rest=new Set(all);const comps=[];
 while(rest.size){
  const first=rest.values().next().value;rest.delete(first);const queue=[first];
  for(let i=0;i<queue.length;i++){const k=queue[i],y=k%n;for(const j of [y>0?k-1:-1,y+1<n?k+1:-1,k-n,k+n])if(rest.delete(j))queue.push(j);}
  const X=queue.map(k=>Math.floor(k/n)),Y=queue.map(k=>k%n),x0=Math.min(...X),x1=Math.max(...X),level=Math.min(...Y),y1=Math.max(...Y),depth=Math.max(...w.height.slice(x0,x1+1))-level;
  assert.ok(x0>0&&x1<n-1&&w.height[x0-1]<=level&&w.height[x1+1]<=level);
  let area=0;for(let x=x0;x<=x1;x++){assert.ok(w.height[x]>level);area+=w.height[x]-level;for(let y=level;y<w.height[x];y++)assert.equal(at(x,y),S.Water);assert.equal(at(x,level-1),S.Empty);}
  assert.equal(area,queue.length);const bounds=[Math.max(0,x0-2),Math.min(n-1,x1+2),Math.max(0,level-2),Math.min(n-1,y1+2)];
  comps.push({x0,x1,level,y1,depth,area,bounds});
 }
 comps.sort((a,b)=>a.x0-b.x0);const largest=[...comps].sort((a,b)=>b.area-a.area||a.x0-b.x0)[0];
 const frozenBasin=comps.length?[Math.min(...comps.map(p=>p.bounds[0])),Math.max(...comps.map(p=>p.bounds[1])),Math.min(...comps.map(p=>p.bounds[2])),Math.max(...comps.map(p=>p.bounds[3]))]:[0,n-1,0,n-1];
 return {stock,list,lakeColumns,frozenBasin,frozenBasins:comps.map(p=>p.bounds),basins:comps,initialConnected:{largest:largest?.area??0},initialDepth:largest?.depth??0};
}

const measuredKeys=['stock','list','lakeColumns','frozenBasin','frozenBasins','basins','initialConnected','initialDepth'];
function actual(old,remote){
 const n=old.size,{tick:start,heatOffset}=openingSeason(old.season),natural=generateWorld(n,old.seed,'grassland',S),plan=planFiniteBasinOpenings(natural,n,S,{temperatureOffset:heatOffset});
 const ref=plan.openings.balanced;const temp=Buffer.alloc(n*n*2);ref.heat.forEach((v,i)=>temp.writeInt16LE(v+heatOffset,2*i));
 assert.equal(old.arm,'balanced');assert.equal(remote.arm,'remote');assert.equal(old.caseNumber,remote.caseNumber);
 assert.equal(old.cells,hash(ref.cells));assert.equal(old.temperature,hash(temp));assert.equal(old.rngSeed,natural.terrain.simulationSeed);assert.equal(old.start,start);
 assert.deepEqual(measure(ref,n),Object.fromEntries(measuredKeys.map(k=>[k,old[k]])));
 assert.equal(plan.metrics.balancedAlias,old.allocation.alias);assert.deepEqual(plan.metrics.balancedRiskBefore,old.allocation.oldRisk);assert.deepEqual(plan.metrics.balancedRiskAfter,old.allocation.newRisk);
 assert.equal(hash(plan.openings.remote.cells),remote.cells);
 const donors=old.allocation.alias?remote.allocation.paid:old.allocation.paid;
 const priorWater=old.allocation.alias?remote.allocation.dose:old.allocation.dose;
 assert.equal(donors.reduce((a,[i,x,y])=>a+y-x,0),priorWater);
 const result=prioritizeSeedbedsFromReference(ref,donors,n,S,heatOffset),w=result.opening;
 assert.equal(hash(ref.cells),old.cells);
 const mm=measure(w,n),m=result.metrics;assert.deepEqual(mm.stock,old.stock);
 for(const k of measuredKeys.filter(k=>k!=='list'&&k!=='stock'))assert.deepEqual(mm[k],old[k]);
 assert.deepEqual(mm.list.map(({water,...q})=>q),old.list.map(({water,...q})=>q));
 const receipts=new Map(m.donorReceipts.map(q=>[q[0],[q[1],q[2]]]));
 for(const [i,a,b]of m.seedbedReceipts){assert.ok(!receipts.has(i));receipts.set(i,[a,b]);}
 let changed=0;for(let i=0;i<n*n;i++){const k=4*i;for(const j of [0,1,3])assert.equal(ref.cells[k+j],w.cells[k+j]);
  if(ref.cells[k+2]!==w.cells[k+2]){assert.equal(w.cells[k],S.Soil);assert.deepEqual(receipts.get(i),[ref.cells[k+2],w.cells[k+2]]);changed++;}
 }
 assert.equal(changed,receipts.size);const meta={...old,arm:'seedbed',cells:hash(w.cells),...mm,allocation:{sourceBalanced:old.cells,originalRemoteBurden:m.originalRemoteBurden,waterTransferred:m.waterTransferred,donorReceipts:m.donorReceipts,seedbedReceipts:m.seedbedReceipts}};
 return [{meta:old,cells:ref.cells,temp},{meta,cells:w.cells,temp}];
}
function dataset(a,f){
 const rows=JSON.parse(readFileSync(join(a,f+'.json'),'utf8'));const olds=rows.filter(m=>m.arm==='balanced'),rem=rows.filter(m=>m.arm==='remote');assert.equal(olds.length,rem.length);
 return olds.flatMap(m=>actual(m,rem.find(q=>q.caseNumber===m.caseNumber)).map(x=>x.meta));
}
const lock=JSON.parse(readFileSync(new URL('./old-lock.json',import.meta.url),'utf8'));
const [op,a,b,c,d]=process.argv.slice(2);
for(const [file,key]of [['openings.json','oldOpeningsSha'],['structural.json','oldStructuralSha']])assert.equal(hash(readFileSync(join(a,file))),lock[key]);
if(op==='structure'){
 const all=dataset(a,'structural'),pilot=dataset(a,'openings');assert.equal(all.length,96);assert.equal(pilot.length,16);
 mkdirSync(b,{recursive:true});writeFileSync(join(b,'structural.json'),JSON.stringify(all,null,2)+'\n');writeFileSync(join(b,'openings.json'),JSON.stringify(pilot,null,2)+'\n');
 for(const f of ['openings.json','structural.json'])assert.equal(hash(readFileSync(join(b,f))),lock.expectedCandidateFiles[f]);
 const news=[...all,...pilot].filter(m=>m.arm==='seedbed'),changed=news.filter(x=>x.allocation.waterTransferred>0);assert.equal(news.length,56);
 console.log(JSON.stringify({measured:news.length,nonzero:changed.length,spent:news.reduce((s,x)=>s+x.allocation.waterTransferred,0),allWet:news.filter(x=>x.allocation.waterTransferred>0&&x.list.every(q=>q.water>=5)).length,pilot:pilot.filter(m=>m.arm==='seedbed').map(x=>[x.caseNumber,x.allocation.waterTransferred,x.list.length,x.cells])},null,2));
}else if(op==='materialize'){
 const rows=JSON.parse(readFileSync(join(a,'openings.json'),'utf8'));const old=rows.find(m=>m.arm==='balanced'&&m.caseNumber===b),rem=rows.find(m=>m.arm==='remote'&&m.caseNumber===b),x=actual(old,rem);
 assert.equal(hash(readFileSync(join(c,'openings.json'))),lock.expectedCandidateFiles['openings.json']);const exp=JSON.parse(readFileSync(join(c,'openings.json'),'utf8')).filter(m=>m.caseNumber===b);assert.deepEqual(x.map(v=>v.meta),exp);
 mkdirSync(d,{recursive:true});for(const i of x){if(i.meta.arm==='balanced'&&b!=='300-s1')continue;const o=join(d,i.meta.arm);mkdirSync(o,{recursive:true});writeFileSync(join(o,'cells.bin'),i.cells);writeFileSync(join(o,'heat.bin'),i.temp);writeFileSync(join(o,'meta.json'),JSON.stringify(i.meta)+'\n');}
}else throw Error('structure/materialize');
