import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';import {readFileSync,mkdirSync,writeFileSync} from 'node:fs';import {join} from 'node:path';
import {generateWorld} from '../../js/worldgen.mjs';import {openingSeason} from '../../js/opening-season.mjs';
import {prewetPool} from './pool.mjs';import {terraceCandidate} from './topology.mjs';
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const hash=b=>createHash('sha256').update(b).digest('hex');const raw=readFileSync(new URL('../../js/worldgen.mjs',import.meta.url));assert.equal(createHash('sha1').update('blob '+raw.length+'\0').update(raw).digest('hex'),'f8feedfafe529603e31d99b0ed96e5418f8b8136');
const cases=[['300-s1',300,'seed-hydration-20261224-g-300-spring','spring',false],['300-s2',300,'seed-hydration-20261224-h-300-summer','summer',false],['450-s1',450,'seed-hydration-20261224-g-450-spring','spring',false],['450-s2',450,'seed-hydration-20261224-h-450-autumn','autumn',false],
 ['300-t1',300,'terrace-native-20261224-i-300-spring','spring',true],['300-t2',300,'terrace-native-20261224-j-300-summer','summer',true],['450-t1',450,'terrace-native-20261224-i-450-spring','spring',true],['450-t2',450,'terrace-native-20261224-j-450-autumn','autumn',true]];
const arms=['v1','bed','equal','pair'];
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
function openings(spec){
 const [caseNumber,n,seed,season,fresh]=spec,{tick:start,heatOffset}=openingSeason(season),natural=generateWorld(n,seed,'grassland',S),bas=prewetPool(natural,n,S,'bed').world,c=terraceCandidate(natural,n,S),worlds=[natural,bas,c.equal,c.world];const out=[];
 const allSeedX=w=>[...w.height.keys()].filter(x=>w.cells[4*(x*n+w.height[x]-1)]===S.Seed);const oldSeeds=allSeedX(natural),newSeeds=allSeedX(c.world),removed=oldSeeds.filter(x=>!newSeeds.includes(x)),added=newSeeds.filter(x=>!oldSeeds.includes(x));
 assert.deepEqual([...removed].sort((a,b)=>a-b),c.seedMoves.map(v=>v[0]).sort((a,b)=>a-b));assert.deepEqual([...added].sort((a,b)=>a-b),c.seedMoves.map(v=>v[1]).sort((a,b)=>a-b));assert.equal(removed.length,added.length);
 for(let t=0;t<arms.length;t++){
  const arm=arms[t],w=worlds[t],temp=Buffer.alloc(n*n*2);assert.deepEqual(w.height,natural.height);assert.deepEqual(w.heat,natural.heat);assert.deepEqual(w.terrain,natural.terrain);w.heat.forEach((v,i)=>temp.writeInt16LE(v+heatOffset,2*i));
  const paid=arm==='equal'?c.equalPaid:arm==='pair'?c.candidatePaid:[],dose=arm==='equal'?c.equalWater:arm==='pair'?c.candidateWater:0;assert.equal(paid.reduce((s,p)=>s+p[2]-p[1],0),dose);assert.equal(new Set(paid.map(p=>p[0])).size,paid.length);
  for(const [i,o,v]of paid){const x=Math.floor(i/n),y=i%n;assert.equal(w.cells[4*i],S.Soil);assert.ok(!w.waterMask[x]&&y>=w.height[x]+4&&0<o&&o<v&&v<=6&&w.cells[4*i+2]===v);}
  for(let i=0;i<n*n;i++){
   const k=4*i,id=natural.cells[k],v=w.cells[k],x=Math.floor(i/n),y=i%n;
   if(id===S.Soil||v===S.Soil){assert.equal(id,v);assert.equal(natural.cells[k+1],w.cells[k+1]);if(arm!=='v1'&&w.waterMask[x])assert.equal(w.cells[k+2],6);}
   if([S.Wall,S.Sand,S.Stone].includes(id)||[S.Wall,S.Sand,S.Stone].includes(v))assert.equal(id,v);
   if(arm==='equal'){assert.equal(v,bas.cells[k]);assert.equal(w.cells[k+1],bas.cells[k+1]);if(w.cells[k+2]!==bas.cells[k+2])assert.ok(paid.some(p=>p[0]===i&&p[1]===bas.cells[k+2]&&p[2]===w.cells[k+2]));}
  }
  const m={caseNumber,arm,size:n,seed,season,start,fresh,rngSeed:natural.terrain.simulationSeed,cells:hash(w.cells),temperature:hash(temp),...measure(w,n),allocation:{dose,paid,seedMoves:arm==='pair'?c.seedMoves:[],fallback:arm==='pair'?c.fallback:false}};
  out.push({meta:m,cells:w.cells,temp});
 }
 const [v0,b,e,p]=out.map(q=>q.meta);for(const q of [b,e,p]){assert.equal(q.stock.mineral,v0.stock.mineral);assert.equal(q.stock.grass,v0.stock.grass);assert.equal(q.temperature,v0.temperature);assert.equal(q.rngSeed,v0.rngSeed);}
 assert.equal(e.stock.water,p.stock.water);assert.equal(e.stock.water,b.stock.water+c.equalWater);assert.equal(p.stock.water,(c.rawPairWater??b.stock.water)+c.candidateWater);
 assert.equal(e.stock.liquid,b.stock.liquid);assert.deepEqual(e.lakeColumns,b.lakeColumns);assert.deepEqual(e.basins,b.basins);assert.deepEqual(e.list,b.list);
 if(c.fallback)assert.equal(p.cells,b.cells);else{
  assert.equal(p.basins.length,2);for(const [i,q]of p.basins.entries()){const t=c.pair[i];assert.deepEqual([q.x0,q.x1,q.level,q.area,q.depth],[t.a,t.b,t.y,t.vol,t.d]);assert.ok(q.x1-q.x0+1>=Math.ceil(n*.025)&&q.depth>=Math.ceil(n*.008));}assert.ok(p.basins[0].x1+Math.ceil(n*.06)<p.basins[1].x0);
 }
 return out;
}
function plan(row,actual){
 const [caseNumber,,,season,fresh]=row,aliases={},run=[];
 for(const {meta:m}of actual){const old=actual.find(q=>arms.indexOf(q.meta.arm)<arms.indexOf(m.arm)&&q.meta.cells===m.cells&&q.meta.temperature===m.temperature&&q.meta.rngSeed===m.rngSeed&&JSON.stringify(q.meta.frozenBasins)===JSON.stringify(m.frozenBasins));
  if(old)aliases[m.arm]=aliases[old.meta.arm]??old.meta.arm;else if(fresh||!['v1','bed'].includes(m.arm))run.push(m.arm);
 }
 return {caseNumber,season,fresh,aliases,run};
}
const [action,a,b,c]=process.argv.slice(2);
if(action==='structure'){
 const structural=[];for(const n of [300,450])for(const [group,count]of [['baseline',16],['holdout',8]])for(let j=1;j<=count;j++){
  const name='rw2-'+group+'-'+String(j).padStart(2,'0'),p=[`${n}-structure-${group}${j}`,n,name,'spring',false],w=openings(p).map(q=>q.meta);assert.deepEqual(w,openings(p).map(q=>q.meta));structural.push(...w);
 }
 assert.equal(structural.length,192);writeFileSync(a+'/structural.json',JSON.stringify(structural,null,2)+'\n');
 const all=cases.flatMap(row=>{const w=openings(row);assert.deepEqual(w.map(q=>q.meta),openings(row).map(q=>q.meta));return w.map(q=>q.meta);});assert.equal(all.length,32);writeFileSync(a+'/openings.json',JSON.stringify(all,null,2)+'\n');
 const plans=cases.map(row=>plan(row,openings(row)));writeFileSync(a+'/plans.json',JSON.stringify(plans,null,2)+'\n');console.log(JSON.stringify(plans));
}else if(action==='materialize'){
 const spec=cases.find(q=>q[0]===a);assert.ok(spec);const lock=JSON.parse(readFileSync(join(b,'openings.json'),'utf8')).filter(x=>x.caseNumber===a),p=JSON.parse(readFileSync(join(b,'plans.json'),'utf8')).find(x=>x.caseNumber===a),actual=openings(spec);assert.deepEqual(actual.map(q=>q.meta),lock);assert.deepEqual(plan(spec,actual),p);mkdirSync(c,{recursive:true});writeFileSync(join(c,'plan.json'),JSON.stringify(p)+'\n');
 for(const {meta,cells,temp}of actual)if(p.run.includes(meta.arm)){const d=join(c,meta.arm);mkdirSync(d,{recursive:true});writeFileSync(join(d,'cells.bin'),cells);writeFileSync(join(d,'heat.bin'),temp);writeFileSync(join(d,'meta.json'),JSON.stringify(meta)+'\n');}
}else throw RangeError('Use structure or materialize');
