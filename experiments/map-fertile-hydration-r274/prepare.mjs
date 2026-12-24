import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
import {prewetPool} from "./pool.mjs";
import {fertileSeedPockets} from "./fertile.mjs";
import {hydratedFertilePockets} from "./hydrate.mjs";
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const hash=b=>createHash("sha256").update(b).digest("hex");
const raw=readFileSync(new URL("../../js/worldgen.mjs",import.meta.url));assert.equal(createHash("sha1").update("blob "+raw.length+"\0").update(raw).digest("hex"),"f8feedfafe529603e31d99b0ed96e5418f8b8136");
const cases=[
 ["300-q1",300,"shore-prewet-20261224-c-300-spring","spring",false],["300-q2",300,"shore-prewet-20261224-d-300-summer","summer",false],
 ["450-q1",450,"shore-prewet-20261224-c-450-spring","spring",false],["450-q2",450,"shore-prewet-20261224-d-450-autumn","autumn",false],
 ["300-r1",300,"surface-mineral-20261224-e-300-spring","spring",true],["300-r2",300,"surface-mineral-20261224-f-300-summer","summer",true],
 ["450-r1",450,"surface-mineral-20261224-e-450-spring","spring",true],["450-r2",450,"surface-mineral-20261224-f-450-autumn","autumn",true],
];
const ARMS=["bed","near","v1","nearwet","remotewet"];
const historical=new Set(cases.map(p=>p[0]));
cases.push(["300-s1",300,"seed-hydration-20261224-g-300-spring","spring",true],["300-s2",300,"seed-hydration-20261224-h-300-summer","summer",true],["450-s1",450,"seed-hydration-20261224-g-450-spring","spring",true],["450-s2",450,"seed-hydration-20261224-h-450-autumn","autumn",true]);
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
 const natural=generateWorld(n,seed,"grassland",S),pre=prewetPool(natural,n,S,"bed"),bed=pre.world;
 const nutrit= fertileSeedPockets(bed,n,S,"near");
 const ret=[];
 for(const arm of ARMS){
  const addedWet=arm==="nearwet"||arm==="remotewet";
  const a=arm==="v1"?{world:natural,added:0,required:0,paid:[],near:[],seeds:[]}:arm==="bed"?fertileSeedPockets(bed,n,S,"bed"):nutrit;
  const h=addedWet?hydratedFertilePockets(nutrit,n,S,arm):{world:a.world,added:0,required:0,paid:[]};
  const w=h.world,bytes=Buffer.alloc(n*n*2),bas=arm==="v1"?natural:bed;let added=0,waterAdded=0;const actual=[],actualW=[];
  for(let i=0;i<n*n;i++){
   const k=i*4,xx=Math.floor(i/n),yy=i%n,wet=natural.waterMask[xx]===1;
   for(const j of [0,3])assert.equal(w.cells[k+j],bas.cells[k+j]);
   if(w.cells[k+1]!==bas.cells[k+1]){
    assert.equal(w.cells[k],S.Soil);assert.ok(w.cells[k+2]>0&&!wet&&w.cells[k+1]<=9&&w.cells[k+1]>bas.cells[k+1]);
    assert.ok(yy>=natural.height[xx]&&yy<natural.height[xx]+3);
    assert.ok(a.near.includes(xx)&&a.seeds.some(x=>Math.abs(x-xx)<=1));
    added+=w.cells[k+1]-bas.cells[k+1];actual.push([i,bas.cells[k+1],w.cells[k+1]]);
   }
   if(w.cells[k+2]!==a.world.cells[k+2]){
    assert.ok(addedWet&&w.cells[k]===S.Soil&&!wet&&a.world.cells[k+2]>0&&w.cells[k+2]<=6&&w.cells[k+2]>a.world.cells[k+2]);
    assert.ok(yy>=natural.height[xx]&&yy<natural.height[xx]+3);
    assert.equal(a.near.includes(xx),arm==="nearwet");
    assert.equal(a.seeds.some(x=>Math.abs(x-xx)<=1),arm==="nearwet");
    waterAdded+=w.cells[k+2]-a.world.cells[k+2];actualW.push([i,a.world.cells[k+2],w.cells[k+2]]);
   }
   if(arm!=="v1"&&wet&&w.cells[k]===S.Soil)assert.equal(w.cells[k+2],6);
  }
  assert.equal(added,a.added);assert.deepEqual(actual,[...a.paid].sort((x,y)=>x[0]-y[0]));
  assert.equal(waterAdded,h.added);assert.deepEqual(actualW,[...h.paid].sort((x,y)=>x[0]-y[0]));
  if(arm==="nearwet")assert.ok(h.paid.every(p=>a.paid.some(q=>q[0]===p[0])));
  if(!addedWet)assert.equal(h.added,0);
  w.heat.forEach((t,k)=>bytes.writeInt16LE(t+heatOffset,2*k));
  const meta={caseNumber,arm,size:n,seed,season,fresh,start,rngSeed:natural.terrain.simulationSeed,cells:hash(w.cells),temperature:hash(bytes),...measure(w,n),allocation:{bedAddedW:arm==="v1"?0:pre.added,addedN:a.added,requiredN:a.required,paidCells:a.paid,seedPocketColumns:a.near}};
  if(addedWet)Object.assign(meta.allocation,{addedPocketWater:h.added,requiredPocketWater:h.required,waterPaid:h.paid});
  ret.push({meta,bytes,cells:w.cells});
 }
 const [b,s,v0,local,remote]=ret.map(x=>x.meta);
 assert.equal(s.stock.mineral,b.stock.mineral+s.allocation.addedN);assert.equal(s.allocation.addedN,s.allocation.requiredN);
 for(const q of [v0,local,remote]){
  for(const k of ["temperature","rngSeed","initialDepth","lakeColumns","frozenBasin"])assert.deepEqual(q[k],s[k]);
  assert.equal(q.stock.liquid,s.stock.liquid);
  assert.deepEqual(q.list.map(({water,mineral,...v})=>v),s.list.map(({water,mineral,...v})=>v));
 }
 assert.equal(v0.stock.water+b.allocation.bedAddedW,b.stock.water);assert.equal(v0.stock.mineral,b.stock.mineral);
 assert.equal(s.stock.water,b.stock.water);
 assert.equal(local.stock.water,remote.stock.water);assert.equal(local.stock.water,s.stock.water+local.allocation.addedPocketWater);
 assert.equal(local.allocation.addedPocketWater,remote.allocation.addedPocketWater);
 for(const q of [local,remote]){
  assert.deepEqual(q.allocation.paidCells,s.allocation.paidCells);
  assert.equal(q.stock.mineral,s.stock.mineral);
  assert.equal(q.allocation.addedPocketWater,q.allocation.requiredPocketWater);
  assert.deepEqual(q.list.map(({water,...v})=>v),s.list.map(({water,...v})=>v));
 }
 if(!b.stock.liquid)assert.ok(ret.every(q=>q.meta.cells===v0.cells));
 return ret;
}
const [action,a,b,c]=process.argv.slice(2);
if(action==="structure"){
 const structural=[];
 for(const n of [300,450])for(const [group,count] of [["baseline",16],["holdout",8]])for(let i=1;i<=count;i++){
  const label="rw2-"+group+"-"+String(i).padStart(2,"0"),x=[n+"-structure-"+group+i,n,label,"spring",false];
  const v=triplet(x).map(w=>w.meta);assert.deepEqual(v,triplet(x).map(w=>w.meta));structural.push(...v);
 }
 assert.equal(structural.length,240);writeFileSync(a+"/structural.json",JSON.stringify(structural,null,2)+"\n");
 const m=cases.flatMap(x=>{const A=triplet(x).map(w=>w.meta);assert.deepEqual(A,triplet(x).map(w=>w.meta));return A;});
 assert.equal(m.length,60);
 writeFileSync(a+"/openings.json",JSON.stringify(m,null,2)+"\n");
 console.log("POOL_OPENINGS_LOCKED "+JSON.stringify(m.map(({caseNumber,arm,stock,cells,temperature,allocation})=>({caseNumber,arm,stock,cells,temperature,allocation}))));
}else if(action==="materialize"){
 const spec=cases.find(q=>q[0]===a);assert.ok(spec);
 const lock=JSON.parse(readFileSync(b,"utf8")).filter(x=>x.caseNumber===a);
 const actual=triplet(spec);assert.deepEqual(actual.map(x=>x.meta),lock);
 for(const {meta,bytes,cells} of actual){
  if(historical.has(a)&&!["nearwet","remotewet"].includes(meta.arm))continue;
  const d=join(c,meta.arm);mkdirSync(d,{recursive:true});writeFileSync(join(d,"cells.bin"),cells);writeFileSync(join(d,"heat.bin"),bytes);writeFileSync(join(d,"meta.json"),JSON.stringify(meta)+"\n");
 }
}else throw RangeError("Use structure or materialize");
