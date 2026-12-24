import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {readFileSync,mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {generateWorld} from '../../js/worldgen.mjs';
import {openingSeason} from '../../js/opening-season.mjs';
import {terraceCandidate} from '../../.prior275/experiments/map-two-basins-r275/topology.mjs';
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const sha=b=>createHash('sha256').update(b).digest('hex');
const original=readFileSync(new URL('../../js/worldgen.mjs',import.meta.url));
assert.equal(createHash('sha1').update('blob '+original.length+'\0').update(original).digest('hex'),'f8feedfafe529603e31d99b0ed96e5418f8b8136');
function oldActual(meta){
 const n=meta.size,{tick,heatOffset}=openingSeason(meta.season);
 const natural=generateWorld(n,meta.seed,'grassland',S),pair=terraceCandidate(natural,n,S).world;
 const cells=pair.cells,heat=Buffer.alloc(n*n*2);pair.heat.forEach((v,i)=>heat.writeInt16LE(v+heatOffset,2*i));
 assert.equal(sha(cells),meta.cells);assert.equal(sha(heat),meta.temperature);assert.equal(natural.terrain.simulationSeed,meta.rngSeed);assert.equal(tick,meta.start);
 assert.deepEqual([...pair.waterMask.keys()].filter(x=>pair.waterMask[x]),meta.lakeColumns);
 return {cells,heat,height:pair.height,waterMask:pair.waterMask};
}
function scan(cells,n){
 const stock={water:0,mineral:0,soilWater:0,soilMineral:0,liquid:0,grass:0,tree:0,fungi:0,organic:0},list=[];
 for(let i=0;i<n*n;i++){
  const k=4*i,id=cells[k],a=cells[k+1],b=cells[k+2];assert.equal(cells[k+3],0);
  if(id===S.Water){assert.equal(a+b,0);stock.liquid++;stock.water++;}
  else if(id===S.Soil){assert.ok(a<=15&&b<=6);stock.soilWater+=b;stock.soilMineral+=a;stock.water+=b;stock.mineral+=a;}
  else if(id===S.Seed){assert.equal(a,30);assert.equal(b,0);assert.equal(cells[k+4],S.Soil);stock.grass++;stock.mineral++;list.push({x:Math.floor(i/n),y:i%n,kind:'grass',water:cells[k+6],mineral:cells[k+5]});}
  else assert.ok([S.Empty,S.Sand,S.Stone,S.Wall].includes(id)&&a===0&&b===0);
 }return {stock,list};
}
function allocations(meta,base){
 const n=meta.size,{cells,heat,height,waterMask}=base,wet=new Set(meta.lakeColumns),active=meta.basins.length===2&&!meta.allocation.fallback,targets=new Map(),measure=[];
 const warm=i=>heat.readInt16LE(2*i)>0,soil=i=>i>=0&&i<n*n&&cells[4*i]===S.Soil;
 if(active)for(const b of meta.basins){
  const first=new Set(),waterFace=new Set();
  for(let x=b.x0;x<=b.x1;x++)for(let y=0;y<n;y++){
   const i=x*n+y,id=cells[4*i];
   if(id!==S.Water&&!(id===S.Soil&&cells[4*i+2]===6&&warm(i)))continue;
   for(const xx of [x-1,x+1])if(xx>=0&&xx<n&&!wet.has(xx)){
    const j=xx*n+y;if(!soil(j)||!warm(j))continue;
    first.add(j);if(id===S.Water)waterFace.add(j);
   }
  }
  const outer=new Set();for(const i of first){
   const x=Math.floor(i/n),y=i%n;
   for(const [xx,yy]of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(xx>=0&&xx<n&&yy>=0&&yy<n&&!wet.has(xx)){
    const j=xx*n+yy;if(soil(j)&&warm(j)&&!first.has(j))outer.add(j);
   }
  }
  assert.ok([...first,...outer].every(i=>!targets.has(i))); // the two separated banks must not share one funded site
  for(const i of first)targets.set(i,5);for(const i of outer)targets.set(i,4);
  measure.push({area:b.area,first:[...first].sort((a,b)=>a-b),outer:[...outer].sort((a,b)=>a-b),waterFace:[...waterFace].sort((a,b)=>a-b),sideDeficit:[...first].filter(i=>cells[4*i+2]<5).length,dose:[...first].reduce((s,i)=>s+Math.max(0,5-cells[4*i+2]),0)+[...outer].reduce((s,i)=>s+Math.max(0,4-cells[4*i+2]),0)});
 }
 const rim=cells.slice(),remote=cells.slice(),payments=[],far=[];
 let dose=0;for(const [i,t]of [...targets].sort((a,b)=>a[0]-b[0])){
  assert.ok(soil(i)&&!wet.has(Math.floor(i/n))&&warm(i));const old=rim[4*i+2],v=Math.max(old,t);if(v>old){rim[4*i+2]=v;dose+=v-old;payments.push([i,old,v]);}
 }
 assert.equal(measure.reduce((s,b)=>s+b.dose,0),dose);
 const dist=x=>wet.size?Math.min(...[...wet].map(y=>Math.abs(y-x))):n;
 const xs=[...height.keys()].filter(x=>!waterMask[x]).sort((a,b)=>dist(b)-dist(a)||a-b);
 let left=dose;for(const x of xs){if(!left)break;for(let y=n-2;y>=height[x]+4;y--){
  const i=x*n+y;if(!soil(i)||!warm(i)||targets.has(i))continue;
  const old=remote[4*i+2],add=Math.min(left,6-old);if(add){remote[4*i+2]+=add;left-=add;far.push([i,old,old+add]);}if(!left)break;
 }}
 assert.equal(left,0);assert.equal(far.reduce((s,p)=>s+p[2]-p[1],0),dose);
 const lists=[payments,far],worlds=[rim,remote],paidSets=lists.map(arr=>new Map(arr.map(([i,o,v])=>[i,[o,v]])));
 assert.equal(paidSets[0].size,payments.length);assert.equal(paidSets[1].size,far.length);
 for(let i=0;i<n*n;i++)for(let t=0;t<2;t++){
  const k=4*i,v=worlds[t];assert.equal(v[k],cells[k]);assert.equal(v[k+1],cells[k+1]);assert.equal(v[k+3],cells[k+3]);if(v[k+2]!==cells[k+2]){assert.ok(soil(i)&&v[k+2]<=6&&v[k+2]>cells[k+2]&&!wet.has(Math.floor(i/n)));assert.deepEqual(paidSets[t].get(i),[cells[k+2],v[k+2]]);}else assert.ok(!paidSets[t].has(i));
  if(wet.has(Math.floor(i/n))&&soil(i))assert.equal(v[k+2],6);
 }
 const g=scan(cells,n);assert.deepEqual(g.stock,meta.stock);assert.deepEqual(g.list,meta.list);
 const originalOut={meta,cells,heat};
 const out=['rim','remote'].map((arm,t)=>{
  const c=worlds[t],q=scan(c,n);assert.equal(q.stock.water,meta.stock.water+dose);assert.equal(q.stock.mineral,meta.stock.mineral);assert.equal(q.stock.liquid,meta.stock.liquid);
  assert.deepEqual(q.list.map(v=>[v.x,v.y,v.kind,v.mineral]),meta.list.map(v=>[v.x,v.y,v.kind,v.mineral]));
  const m={...meta,arm,cells:sha(c),stock:q.stock,list:q.list,allocation:{base:meta.allocation,active,dose,paid:lists[t],shore:measure}};
  if(!active){assert.equal(dose,0);assert.equal(m.cells,meta.cells);}
  return {meta:m,cells:c,heat};
 });
 assert.equal(out[0].meta.stock.water,out[1].meta.stock.water);assert.equal(out[0].meta.stock.mineral,out[1].meta.stock.mineral);
 assert.ok(!dose||out[0].meta.cells!==out[1].meta.cells);
 return [originalOut,...out];
}
const [act,a,b,c]=process.argv.slice(2);
if(act==='structure'){
 // Every actual prior structure and its fallback is reused; no searching by the result.
 const old=JSON.parse(readFileSync(join(a,'structural.json'),'utf8')).filter(m=>m.arm==='pair');
 assert.equal(old.length,48);
 const all=old.flatMap(m=>allocations(m,oldActual(m)).map(x=>x.meta));
 const prior=JSON.parse(readFileSync(join(a,'openings.json'),'utf8')).filter(m=>m.arm==='pair');assert.equal(prior.length,8);
 const pilots=prior.flatMap(m=>allocations(m,oldActual(m)).map(x=>x.meta));
 assert.equal(all.length,144);assert.equal(pilots.length,24);assert.ok(pilots.filter(m=>m.arm!=='pair').every(m=>m.allocation.active&&m.allocation.dose>0));
 mkdirSync(b,{recursive:true});writeFileSync(join(b,'structural.json'),JSON.stringify(all,null,2)+'\n');writeFileSync(join(b,'openings.json'),JSON.stringify(pilots,null,2)+'\n');
 console.log('48 geometry cases incl unchanged fallbacks; eight exact pilots',pilots.filter(m=>m.arm==='rim').map(m=>[m.caseNumber,m.allocation.dose]));
}else if(act==='materialize'){
 const old=JSON.parse(readFileSync(join(a,'openings.json'),'utf8')).find(m=>m.arm==='pair'&&m.caseNumber===b);assert.ok(old);
 const got=allocations(old,oldActual(old)),expect=JSON.parse(readFileSync(join(c,'openings.json'),'utf8')).filter(m=>m.caseNumber===b);assert.deepEqual(got.map(x=>x.meta),expect);
 const dest=process.argv[6];mkdirSync(dest,{recursive:true});
 for(const p of got){if(p.meta.arm==='pair'&&b!=='300-s1')continue;const d=join(dest,p.meta.arm);mkdirSync(d,{recursive:true});writeFileSync(join(d,'cells.bin'),p.cells);writeFileSync(join(d,'heat.bin'),p.heat);writeFileSync(join(d,'meta.json'),JSON.stringify(p.meta)+'\n');}
}else throw Error('structure or materialize');
