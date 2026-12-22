import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
import {generateWetMeadow} from "./historical-meadow.mjs";
import {stockMeadow} from "./historical-resources.mjs";
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const hash=b=>createHash("sha256").update(b).digest("hex");
for(const [file,blob] of [["historical-meadow.mjs","a15363f5ad836eb058bcc04ddbe28dafa94cb728"],["historical-resources.mjs","4169608bba0259db3ffbb175199f8ed6caa68761"],["../../js/worldgen.mjs","f8feedfafe529603e31d99b0ed96e5418f8b8136"]]){
  const b=readFileSync(new URL(file,import.meta.url));
  assert.equal(createHash("sha1").update("blob "+b.length+"\0").update(b).digest("hex"),blob);
}
const cases=[
 ["300-h1",300,"rw2-holdout-02","spring",false],
 ["300-u1",300,"map01-upland-300-prospective-20261222-A1","spring",false],
 ["300-a1",300,"terrace-300-bounded-20261222-pilot-spring-a","spring",true],
 ["300-a2",300,"terrace-300-bounded-20261222-pilot-spring-b","spring",true],
 ["300-a3",300,"terrace-300-bounded-20261222-pilot-summer-a","summer",true],
 ["300-a4",300,"terrace-300-bounded-20261222-pilot-summer-b","summer",true],
 ["300-a5",300,"terrace-300-bounded-20261222-pilot-autumn-a","autumn",true],
 ["300-a6",300,"terrace-300-bounded-20261222-pilot-autumn-b","autumn",true],
];
const ARMS=["v1","rich","terrace"];
const prior=JSON.parse(readFileSync(new URL("./replay-lock.json",import.meta.url)));
assert.equal(prior.archivedHead,"a0adc9f7bae1da1479e475d9ba1ec69732e466b8");
function makeTerraces(rich,n,heatOffset){
 const old=rich.cells,c=old.slice(),height=rich.height.slice(),temp=rich.heat;
 const a=rich.waterMask.indexOf(1),b=rich.waterMask.lastIndexOf(1);
 const margin=Math.round(n*.06)+5,width=Math.ceil(n*.08),minReady=Math.ceil(width/3);
 const lo=a-margin,hi=b+margin,h=rich.height;
 const at=(x,y)=>(x*n+y)*4,id=(b,x,y)=>b[at(x,y)];
 const rawReady=x=>id(old,x,h[x])===S.Soil&&old[at(x,h[x])+2]>=2&&old[at(x,h[x])+1]>0&&
   temp[x*n+h[x]-1]+heatOffset>=3&&temp[x*n+h[x]]+heatOffset>0;
 const full=[];
 const candidates=[];
 for(const [side,ll,rr] of [[0,5,lo-1],[1,hi+1,n-6]]){
  const choose=[];
  const seeds=[];
  for(let x=ll;x<=rr;x++)if(id(old,x,h[x]-1)===S.Seed)seeds.push(x);
  for(let from=ll+4;from+width-1<=rr-4;from++){
   const xx=Array.from({length:width},(_,i)=>from+i),end=from+width-1;
   const sum=xx.reduce((a,x)=>a+h[x],0),level=Math.floor(sum/width),remainder=sum-level*width;
   const ascending=h[from]<=h[end];
   const heights=xx.map((x,i)=>level+Number(ascending?i>=width-remainder:i<remainder));
   if(Math.abs(h[from-1]-heights[0])>4||Math.abs(h[end+1]-heights.at(-1))>4)continue;
   const work=xx.reduce((a,x,i)=>a+Math.abs(h[x]-heights[i]),0);
   if(work<Math.ceil(width/3))continue;
   const runs=[];let start;
   for(let i=0;i<=width;i++){
    if(i<width&&rawReady(xx[i])){
     if(start===undefined)start=i;
    }else if(start!==undefined){
     if(i-start>=minReady)runs.push([xx[start],xx[i-1]]);
     start=undefined;
    }
   }
   if(!runs.length||!seeds.length)continue;
   runs.sort((a,b)=>(b[1]-b[0])-(a[1]-a[0])||Math.abs(a[0]+a[1]-from-end)-Math.abs(b[0]+b[1]-from-end)||a[0]-b[0]);
   const [l,r]=runs[0],holds=seeds.filter(x=>x>=l&&x<=r);
   choose.push({side,from,end,xx,heights,sum,work,ready:[l,r],holds,seeds});
  }
  choose.sort((a,b)=>Number(b.holds.length>0)-Number(a.holds.length>0)|| a.work-b.work || a.from-b.from);
  if(!choose.length)return {...rich,terraces:[],openingSeedShifts:[],protectedColumns:[lo,hi],reason:"absent-continuous-realizable-bed"};
  candidates.push(choose[0]);
 }
 const shift=[];
 for(const p of candidates){
  const priorMass=p.xx.reduce((sum,x)=>sum+h[x],0);
  assert.equal(priorMass,p.heights.reduce((a,x)=>a+x,0));
  for(const [i,x] of p.xx.entries()){
   const top=h[x], next=p.heights[i]; height[x]=next;
   const seed=id(old,x,top-1)===S.Seed;
   for(let y=0;y<top;y++)assert.ok(id(old,x,y)===S.Empty||(y===top-1&&id(old,x,y)===S.Seed));
   let bottom=top;
   while(bottom<n-1&&[S.Soil,S.Organic].includes(id(old,x,bottom)))bottom++;
   const thick=bottom-top;
   assert.ok(thick>=4&&next>0&&next+thick<n-1);
   for(let y=bottom;y<n-1;y++)assert.deepEqual(Array.from(old.subarray(at(x,y),at(x,y)+4)),[S.Stone,0,0,0]);
   assert.equal(id(old,x,n-1),S.Wall);
   c.fill(0,at(x,0),at(x,n-1));
   c.set(old.subarray(at(x,top),at(x,bottom)),at(x,next));
   for(let y=next+thick;y<n-1;y++)c[at(x,y)]=S.Stone;
   if(seed){c.set(old.subarray(at(x,top-1),at(x,top-1)+4),at(x,next-1));
    if(top!==next)shift.push({fromX:x,fromY:top-1,toX:x,toY:next-1});}
  }
 }
 for(const p of candidates){
  let anchor=p.holds[0];const [rl,rr]=p.ready;
  if(anchor===undefined){
   const tgt=Math.floor((rl+rr)/2),place=at(tgt,height[tgt]-1);
   assert.equal(c[place],S.Empty);
   anchor=tgt;
   const source=p.seeds.slice().sort((a,b)=>Math.abs(a-tgt)-Math.abs(b-tgt)||a-b)[0];
   const oldSeed=at(source,height[source]-1);
   assert.equal(c[oldSeed],S.Seed);
   c.set(c.subarray(oldSeed,oldSeed+4),place);c.fill(0,oldSeed,oldSeed+4);
   const prior=shift.find(z=>z.fromX===source);
   if(prior){prior.toX=tgt;prior.toY=height[tgt]-1;}
   else shift.push({fromX:source,fromY:h[source]-1,toX:tgt,toY:height[tgt]-1});
  }
  assert.equal(id(c,anchor,height[anchor]-1),S.Seed);
  full.push({side:p.side,from:p.from,end:p.end,levels:p.heights,waterReadyInterval:p.ready,anchor:[anchor,height[anchor]-1],
    volume:p.sum,movedHeightUnits:p.work});
 }
 assert.equal(full.length,2);
 for(let x=lo;x<=hi;x++)assert.deepEqual(c.subarray(at(x,0),at(x,0)+4*n),old.subarray(at(x,0),at(x,0)+4*n));
 const histogram=b=>{
  const out=new Uint32Array(256);for(let i=0;i<b.length;i+=4)out[b[i]]++;return out;
 };
 assert.deepEqual(histogram(c),histogram(old));
 assert.equal(height.reduce((a,b)=>a+b,0),h.reduce((a,b)=>a+b,0));
 return {...rich,cells:c,height,terraces:full,openingSeedShifts:shift,protectedColumns:[lo,hi],reason:null};
}
// A bounded recipe sampler selects by actual constructed opening geometry
// only. Never inspect any ecology result, or substitute an old classic world.
export function sampleTerraceRecipe(seed,n,heatOffset) {
 assert.equal(n,300);
 assert.ok(typeof seed==="string"&&seed.trim()&&seed.length<=80);
 const attempts=[];
 let base,terrace;
 for(let i=0;i<3;i++){
   const internal=i===0?seed:"terrace-alt-300:"+hash(Buffer.from(JSON.stringify(["terrace-300-sampler-1",seed,i]),"utf8"));
   assert.ok(internal.length<=80);
   base=stockMeadow(generateWetMeadow(n,internal,S),n,S);
   terrace=makeTerraces(base,n,heatOffset);
   const ready=terrace.terraces.length===2;
   attempts.push({i,internal,ready,reason:terrace.reason});
   if(ready)return {base,terrace,receipt:{attempts,requestedSeed:seed,selected:i,effectiveSeed:internal}};
 }
 return {base,terrace,receipt:{attempts,requestedSeed:seed,selected:null,effectiveSeed:null}};
}
function measure(w,n){
 const stock={water:0,mineral:0,soilWater:0,soilMineral:0,liquid:0,grass:0,tree:0,fungi:0,organic:0};
 const columns=[],list=[],water=[];
 let x0=n,x1=-1,y0=n,y1=-1,depth=0;
 const species=(x,y)=>w.cells[(x*n+y)*4];
 for(let x=0;x<n;x++){
  let dep=0;
  for(let y=0;y<n;y++){
   const i=x*n+y,k=i*4,id=w.cells[k],a=w.cells[k+1],b=w.cells[k+2];
   assert.equal(w.cells[k+3],0);
   if(id===S.Water){dep++;stock.liquid++;stock.water++;water.push(i);x0=Math.min(x,x0);x1=Math.max(x,x1);y0=Math.min(y,y0);y1=Math.max(y,y1);}
   else if(id===S.Soil){assert.ok(a<=15&&b<=6);stock.soilWater+=b;stock.soilMineral+=a;stock.water+=b;stock.mineral+=a;}
   else if(id===S.Organic){assert.ok((a&15)<=6&&b===0);stock.organic++;stock.water+=a&15;stock.mineral+=a>>4;}
   else if([S.Seed,S.TreeSeed,S.Fungus].includes(id)){
    const kind=id===S.Seed?"grass":id===S.TreeSeed?"tree":"fungi";
    const base=w.cells[k+4],W=base===S.Soil?w.cells[k+6]:w.cells[k+5]&15,N=base===S.Soil?w.cells[k+5]:w.cells[k+5]>>4;
    assert.ok(y===w.height[x]-1&&[S.Soil,S.Organic].includes(base)&&W>0&&N>0&&w.heat[i+1]>0);
    assert.ok(b===0&&a===(id===S.Fungus?55:30));
    stock[kind]++;stock.mineral++;list.push({x,y,kind,water:W,mineral:N});
   }else assert.ok([S.Empty,S.Sand,S.Wall,S.Stone].includes(id)&&a===0&&b===0);
  }
  if(dep){columns.push(x);depth=Math.max(depth,dep);assert.equal(species(x,w.height[x]-1),S.Water);assert.equal(species(x,w.height[x]),S.Soil);}
 }
 assert.equal(stock.liquid,w.ledger.liquid);assert.equal(stock.grass,w.ledger.seeds);
 assert.equal(stock.tree,w.ledger.treeSeeds??0);assert.equal(stock.fungi,w.ledger.fungi??0);
 assert.equal(stock.mineral,w.ledger.minerals+(w.ledger.organicMinerals??0)+(w.ledger.biologicalMinerals??w.ledger.seeds));
 assert.equal(stock.water,w.ledger.liquid+w.ledger.soilWater+(w.ledger.organicWater??0)+(w.ledger.biologicalWater??0));
 const pool=new Set(water);
 if(water.length){
  const queue=[water[0]];pool.delete(water[0]);
  for(let i=0;i<queue.length;i++){
   const k=queue[i],y=k%n;
   for(const j of [y>0?k-1:-1,y+1<n?k+1:-1,k-n,k+n])if(pool.delete(j))queue.push(j);
  }assert.equal(queue.length,stock.liquid);
 }
 assert.deepEqual(columns,[...w.waterMask.keys()].filter(x=>w.waterMask[x]));
 const band=Math.round(n*.060),bankSeedCounts=[list.filter(r=>r.kind==="grass"&&r.x<x0&&x0-r.x<=band).length,list.filter(r=>r.kind==="grass"&&r.x>x1&&r.x-x1<=band).length];
 const frozenBasin=water.length?[Math.max(0,x0-2),Math.min(n-1,x1+2),Math.max(0,y0-2),Math.min(n-1,y1+2)]:[0,n-1,0,n-1];
 return {stock,list,bankSeedCounts,lakeColumns:columns,frozenBasin,initialConnected:{largest:stock.liquid},initialDepth:depth};
}
function triplet(x){
 const [caseNumber,n,seed,season,fresh]=x,{tick:start,heatOffset}=openingSeason(season);
 const natural=generateWorld(n,seed,"grassland",S);
 const {base:rich,terrace:candidate,receipt}=sampleTerraceRecipe(seed,n,heatOffset);
 assert.equal(rich.terrain.simulationSeed,candidate.terrain.simulationSeed);
 assert.deepEqual(rich.waterMask,candidate.waterMask);assert.deepEqual(rich.heat,candidate.heat);
 const ret=[];
 for(const [i,w] of [natural,rich,candidate].entries()){
  const a=ARMS[i],bytes=Buffer.alloc(n*n*2);
  w.heat=Int16Array.from(w.heat,t=>t+heatOffset);
  w.heat.forEach((t,k)=>bytes.writeInt16LE(t,2*k));
  const meta={caseNumber,arm:a,size:n,seed,season,fresh,start,rngSeed:natural.terrain.simulationSeed,
   cells:hash(w.cells),temperature:hash(bytes),...measure(w,n),sampler:i===0?null:receipt,terraces:w.terraces??[],openingSeedShifts:w.openingSeedShifts??[],protectedColumns:w.protectedColumns??null,reason:w.reason??null};
  if(i>0)assert.ok(meta.stock.liquid>0&&meta.initialDepth>=5&&meta.bankSeedCounts.every(p=>p>=2));
  ret.push({meta,bytes,cells:w.cells});
 }
 const [,r,b]=ret.map(w=>w.meta);
 assert.equal(r.temperature,b.temperature);assert.deepEqual(r.frozenBasin,b.frozenBasin);
 assert.deepEqual(r.stock,b.stock);
 const other=list=>list.filter(s=>s.kind!=="grass");
 assert.deepEqual(other(r.list),other(b.list));
 assert.equal(r.stock.fungi,2);assert.deepEqual(r.lakeColumns,b.lakeColumns);
 assert.ok(r.terraces.length===0&&[0,2].includes(b.terraces.length));
 if(!fresh)for(const q of ret.slice(0,2).map(x=>x.meta)) {
   const lock=prior.inputs[caseNumber]?.[q.arm];
   if(lock){assert.equal(q.cells,lock.cells);assert.equal(q.temperature,lock.temperature);assert.equal(q.rngSeed,lock.rngSeed);}
 }
 return ret;
}
const [action,a,b,c]=process.argv.slice(2);
if(action==="structure"){
 const m=cases.flatMap(x=>{
  const A=triplet(x).map(w=>w.meta);assert.deepEqual(A,triplet(x).map(w=>w.meta));
  return A;
 });
 assert.equal(m.length,24);
 // Frozen opportunity guard: never swap test seeds after seeing these counts.
 const candidates=m.filter(r=>r.arm==="terrace");
 writeFileSync(a,JSON.stringify(m,null,2)+"\n");
 const exposure=candidates.map(r=>[r.caseNumber,r.terraces,r.sampler]);
 console.log("WET_BANK_TERRACE_CORE "+JSON.stringify(exposure));
 assert.ok(candidates.every(r=>r.terraces.length===2&&r.sampler.selected!==null),"Frozen native panel needs a legally generated two-terrace map for each actual request");
 for(const name of ["300-h1","300-u1"]){
   const row=candidates.find(q=>q.caseNumber===name);
   assert.ok(row.sampler.selected>0&&!row.sampler.attempts[0].ready,"Previous hard shape failure must be represented unrevised at attempt zero");
 }
 }else if(action==="panel"){
 const season=["spring","summer","autumn"],seen=[];
 for(const n of [300]){
  const sizes=[];
  for(let i=0;i<8;i++){
   const cohort="new-frozen-300";
   const sourceLabel=["terrace-300-bounded-panel-20261222",n,cohort,i].join("/");
   const seed=sourceLabel;
   assert.ok(seed.length<=80);
   const name=season[i%season.length],offset=openingSeason(name).heatOffset;
   const p=sampleTerraceRecipe(seed,n,offset),q=sampleTerraceRecipe(seed,n,offset);
   const {base,terrace:one,receipt}=p,{terrace:two}=q;
   assert.deepEqual(receipt,q.receipt);
   assert.deepEqual(one.cells,two.cells);assert.deepEqual(one.height,two.height);
   assert.deepEqual(one.heat,two.heat);assert.deepEqual(one.waterMask,two.waterMask);
   assert.deepEqual(one.terraces,two.terraces);assert.deepEqual(one.openingSeedShifts,two.openingSeedShifts);
   assert.deepEqual(measure(one,n).stock,measure(base,n).stock);
   const r={seed,sourceLabel,sampler:receipt,n,cohort,season:name,terrainSha:hash(Buffer.from(one.height.buffer)),cellsSha:hash(one.cells),
    terraceWidths:one.terraces.map(s=>s.end-s.from+1),
    trueOpenSoilLengths:one.terraces.map(s=>s.waterReadyInterval[1]-s.waterReadyInterval[0]+1),
    heights:one.terraces.map(s=>[s.from,s.end,s.levels[0],s.levels.at(-1)]),
    literalWater:base.ledger.liquid,reason:one.reason};
   sizes.push(r);
  }
  seen.push(...sizes);
 }
 writeFileSync(a,JSON.stringify(seen,null,2)+"\n");
 for(const n of [300]){
  const held=seen.filter(s=>s.n===n&&s.cohort==="new-frozen-300"),ready=held.filter(s=>s.heights.length===2);
  console.log("WET_BANK_TERRACE_PANEL "+JSON.stringify([n,ready.length,held.length,new Set(ready.map(s=>JSON.stringify(s.heights))).size]));
  assert.ok(held.length===8&&ready.length>=7&&new Set(ready.map(s=>JSON.stringify(s.heights))).size>=5,"Frozen native-landform/actual producer-terrain scope not established");
 }
}else if(action==="materialize"){
 const spec=cases.find(q=>q[0]===a);assert.ok(spec);
 const lock=JSON.parse(readFileSync(b,"utf8")).filter(x=>x.caseNumber===a);
 const e=triplet(spec);assert.deepEqual(e.map(x=>x.meta),lock);
 for(const {meta,bytes,cells} of e){
  const d=join(c,meta.arm);mkdirSync(d,{recursive:true});
  writeFileSync(join(d,"cells.bin"),cells);writeFileSync(join(d,"heat.bin"),bytes);writeFileSync(join(d,"meta.json"),JSON.stringify(meta)+"\n");
 }
}else throw RangeError("Use structure or materialize");
