import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';import {readFileSync,mkdirSync,writeFileSync} from 'node:fs';import {join} from 'node:path';
import {generateWorld} from '../../js/worldgen.mjs';import {openingSeason} from '../../js/opening-season.mjs';
import {terraceCandidate} from '../../.prior275/experiments/map-two-basins-r275/topology.mjs';import {balancedPair} from './topology.mjs';
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const hash=b=>createHash('sha256').update(b).digest('hex');
const raw=readFileSync(new URL('../../js/worldgen.mjs',import.meta.url));assert.equal(createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex'),'f8feedfafe529603e31d99b0ed96e5418f8b8136');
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
function actual(old,rem){
 const n=old.size,{tick:start,heatOffset}=openingSeason(old.season),natural=generateWorld(n,old.seed,'grassland',S),pair=terraceCandidate(natural,n,S).world;
 const temp=Buffer.alloc(n*n*2);natural.heat.forEach((v,i)=>temp.writeInt16LE(v+heatOffset,2*i));
 assert.equal(old.cells,hash(pair.cells));assert.equal(old.temperature,hash(temp));assert.equal(old.rngSeed,natural.terrain.simulationSeed);assert.equal(old.start,start);
 assert.deepEqual(measure(pair,n),Object.fromEntries(['stock','list','lakeColumns','frozenBasin','frozenBasins','basins','initialConnected','initialDepth'].map(k=>[k,old[k]])));
 const remote={...pair,cells:pair.cells.slice(),ledger:{...pair.ledger}};
 for(const [i,a,b]of rem.allocation.paid){assert.equal(remote.cells[4*i],S.Soil);assert.equal(remote.cells[4*i+2],a);remote.cells[4*i+2]=b;remote.ledger.soilWater+=b-a;}
 assert.equal(rem.cells,hash(remote.cells));assert.equal(rem.temperature,hash(temp));assert.equal(rem.rngSeed,old.rngSeed);assert.equal(rem.start,start);
 assert.deepEqual(measure(remote,n),Object.fromEntries(['stock','list','lakeColumns','frozenBasin','frozenBasins','basins','initialConnected','initialDepth'].map(k=>[k,rem[k]])));
 const r=balancedPair(natural,n,S,old,rem,heatOffset);
 if(r.oldRisk)assert.deepEqual(r.oldRisk.pores.map(v=>v[0]),rem.allocation.shore.map(v=>v.dose));
 const oldOut={meta:old,cells:pair.cells,temp},remoteOut={meta:rem,cells:remote.cells,temp};
 if(r.alias){
  const meta={...rem,arm:'balanced',allocation:{alias:'remote',reason:r.reason,oldRisk:r.oldRisk,newRisk:r.newRisk,eligible:r.eligible??0}};
  return [oldOut,remoteOut,{meta,cells:remote.cells,temp}];
 }
 const w=r.world;assert.deepEqual(natural.height,w.height);assert.deepEqual(natural.terrain,w.terrain);assert.deepEqual(natural.heat,w.heat);
 const mm=measure(w,n);assert.equal(mm.stock.water,rem.stock.water);assert.equal(mm.stock.mineral,old.stock.mineral);assert.equal(mm.stock.grass,old.stock.grass);assert.ok(mm.stock.liquid>=old.stock.liquid);
 assert.equal(mm.basins.length,2);assert.ok(mm.basins[0].x1+Math.ceil(n*.06)<mm.basins[1].x0);
 for(let i=0;i<2;i++){const q=mm.basins[i],t=r.pair[i];assert.deepEqual([q.x0,q.x1,q.level,q.depth,q.area],[t.a,t.b,t.y,t.d,t.vol]);}
 const oldSeed=[...natural.height.keys()].filter(x=>natural.cells[4*(x*n+natural.height[x]-1)]===S.Seed);
 const newSeed=mm.list.map(v=>v.x);assert.deepEqual(oldSeed.filter(x=>!newSeed.includes(x)).sort((a,b)=>a-b),r.moves.map(v=>v[0]).sort((a,b)=>a-b));assert.deepEqual(newSeed.filter(x=>!oldSeed.includes(x)).sort((a,b)=>a-b),r.moves.map(v=>v[1]).sort((a,b)=>a-b));
 for(let i=0;i<n*n;i++){
  const k=4*i,a=natural.cells[k],b=w.cells[k],xx=Math.floor(i/n);if(a===S.Soil||b===S.Soil){assert.equal(a,b);assert.equal(natural.cells[k+1],w.cells[k+1]);if(w.waterMask[xx])assert.equal(w.cells[k+2],6);}
  if([S.Wall,S.Sand,S.Stone].includes(a)||[S.Wall,S.Sand,S.Stone].includes(b))assert.equal(a,b);
 }
 assert.equal(r.paid.reduce((s,p)=>s+p[2]-p[1],0),r.dose);assert.equal(r.raw+r.dose,mm.stock.water);assert.equal(new Set(r.paid.map(p=>p[0])).size,r.paid.length);for(const [i,a,b]of r.paid){assert.ok(!w.waterMask[Math.floor(i/n)]&&w.cells[4*i]===S.Soil&&w.cells[4*i+2]===b&&0<=a&&a<b&&b<=6&&i%n>=w.height[Math.floor(i/n)]+4);}
 const meta={...old,arm:'balanced',cells:hash(w.cells),...mm,allocation:{alias:null,oldRisk:r.oldRisk,newRisk:r.newRisk,eligible:r.eligible,raw:r.raw,dose:r.dose,paid:r.paid,seedMoves:r.moves}};
 return [oldOut,remoteOut,{meta,cells:w.cells,temp}];
}
function dataset(a,b,f){
 const old=JSON.parse(readFileSync(join(a,f+'.json'),'utf8')).filter(m=>m.arm==='pair'),rem=JSON.parse(readFileSync(join(b,f+'.json'),'utf8')).filter(m=>m.arm==='remote');assert.equal(old.length,rem.length);
 return old.flatMap(m=>actual(m,rem.find(q=>q.caseNumber===m.caseNumber)).map(x=>x.meta));
}
const [op,a,b,c,d,e]=process.argv.slice(2);
if(op==='structure'){
 const all=dataset(a,b,'structural'),pilot=dataset(a,b,'openings');assert.equal(all.length,144);assert.equal(pilot.length,24);mkdirSync(c,{recursive:true});writeFileSync(join(c,'structural.json'),JSON.stringify(all,null,2)+'\n');writeFileSync(join(c,'openings.json'),JSON.stringify(pilot,null,2)+'\n');
 const out=pilot.filter(m=>m.arm==='balanced');assert.deepEqual(out.filter(m=>m.allocation.alias).map(m=>m.caseNumber),['450-t1']);console.log(out.map(m=>[m.caseNumber,m.allocation.alias,m.stock.liquid,m.allocation.oldRisk,m.allocation.newRisk]));
}else if(op==='materialize'){
 const old=JSON.parse(readFileSync(join(a,'openings.json'),'utf8')).find(m=>m.arm==='pair'&&m.caseNumber===c),rem=JSON.parse(readFileSync(join(b,'openings.json'),'utf8')).find(m=>m.arm==='remote'&&m.caseNumber===c);const v=actual(old,rem),exp=JSON.parse(readFileSync(join(d,'openings.json'),'utf8')).filter(m=>m.caseNumber===c);assert.deepEqual(v.map(x=>x.meta),exp);mkdirSync(e,{recursive:true});
 for(const p of v){if(p.meta.arm==='pair'||(p.meta.arm==='remote'&&c!=='300-s1')||(p.meta.arm==='balanced'&&p.meta.allocation.alias))continue;const w=join(e,p.meta.arm);mkdirSync(w,{recursive:true});writeFileSync(join(w,'cells.bin'),p.cells);writeFileSync(join(w,'heat.bin'),p.temp);writeFileSync(join(w,'meta.json'),JSON.stringify(p.meta)+'\n');}
}else throw Error('structure/materialize');
