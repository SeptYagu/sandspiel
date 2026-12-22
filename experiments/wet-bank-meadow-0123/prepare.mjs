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
  ["300-h1",300,"rw2-holdout-02","spring",false],["300-h2",300,"rw2-holdout-07","spring",false],
  ["450-h1",450,"rw2-holdout-03","spring",false],["450-h2",450,"rw2-holdout-06","spring",false],
  ["300-n1",300,"map01-wetbank-20261222-300-spring-fresh","spring",true],
  ["300-n2",300,"map01-wetbank-20261222-300-summer-fresh","summer",true],
  ["450-n1",450,"map01-wetbank-20261222-450-spring-fresh","spring",true],
  ["450-n2",450,"map01-wetbank-20261222-450-autumn-fresh","autumn",true],
];
const ARMS=["v1","rich","no-opening-fungi"];
function omit(rich,n){
 const w={...rich,cells:rich.cells.slice(),ledger:{...rich.ledger}},returned=[];
 for(let x=0;x<n;x++){
  const k=(x*n+w.height[x]-1)*4,b=k+4;
  if(w.cells[k]!==S.Fungus)continue;
  const m=w.cells[b+1]>>4,u=w.cells[b+1]&15;
  assert.deepEqual(Array.from(w.cells.subarray(k,k+4)),[S.Fungus,55,0,0]);
  assert.equal(w.cells[b],S.Organic);assert.ok(m>0&&m<15&&u>0&&u<=6);
  w.cells.fill(0,k,k+4);
  w.cells[b+1]=((m+1)<<4)|u;
  w.ledger.fungi--;w.ledger.biologicalMinerals--;w.ledger.organicMinerals++;
  returned.push({slot:k/4,bed:b/4,oldN:m,newN:m+1,water:u});
 }
 assert.equal(returned.length,2);
 return {w,returned};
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
 const natural=generateWorld(n,seed,"grassland",S),rich=stockMeadow(generateWetMeadow(n,seed,S),n,S);
 const {w:bare,returned}=omit(rich,n);
 assert.equal(rich.terrain.simulationSeed,natural.terrain.simulationSeed);
 assert.deepEqual(rich.height,bare.height);assert.deepEqual(rich.waterMask,bare.waterMask);assert.deepEqual(rich.heat,bare.heat);
 const allowed=new Set(returned.flatMap(r=>[r.slot*4,r.slot*4+1,r.bed*4+1]));
 for(let k=0;k<rich.cells.length;k++)if(rich.cells[k]!==bare.cells[k])assert.ok(allowed.delete(k));
 assert.equal(allowed.size,0);
 const ret=[];
 for(const [i,w] of [natural,rich,bare].entries()){
  const a=ARMS[i],bytes=Buffer.alloc(n*n*2);
  w.heat=Int16Array.from(w.heat,t=>t+heatOffset);
  w.heat.forEach((t,k)=>bytes.writeInt16LE(t,2*k));
  const meta={caseNumber,arm:a,size:n,seed,season,fresh,start,rngSeed:natural.terrain.simulationSeed,
   cells:hash(w.cells),temperature:hash(bytes),...measure(w,n),returned:a===ARMS[2]?returned:[]};
  if(i>0)assert.ok(meta.stock.liquid>0&&meta.initialDepth>=5&&meta.bankSeedCounts.every(p=>p>=2));
  ret.push({meta,bytes,cells:w.cells});
 }
 const [,r,b]=ret.map(w=>w.meta);
 assert.equal(r.temperature,b.temperature);assert.deepEqual(r.frozenBasin,b.frozenBasin);
 for(const k of ["water","mineral","soilWater","soilMineral","liquid","organic","grass","tree"])assert.equal(r.stock[k],b.stock[k],k);
 assert.equal(r.stock.fungi,2);assert.equal(b.stock.fungi,0);
 assert.deepEqual(r.list.filter(x=>x.kind!=="fungi"),b.list);
 return ret;
}
const [action,a,b,c]=process.argv.slice(2);
if(action==="structure"){
 const m=cases.flatMap(x=>{
  const A=triplet(x).map(w=>w.meta);assert.deepEqual(A,triplet(x).map(w=>w.meta));
  return A;
 });
 assert.equal(m.length,24);
 writeFileSync(a,JSON.stringify(m,null,2)+"\n");
 console.log("WET_BANK_OPENINGS_LOCKED "+JSON.stringify(m.map(({caseNumber,arm,stock,cells,temperature,bankSeedCounts})=>({caseNumber,arm,stock,cells,temperature,bankSeedCounts}))));
}else if(action==="materialize"){
 const spec=cases.find(q=>q[0]===a);assert.ok(spec);
 const lock=JSON.parse(readFileSync(b,"utf8")).filter(x=>x.caseNumber===a);
 const e=triplet(spec);assert.deepEqual(e.map(x=>x.meta),lock);
 for(const {meta,bytes,cells} of e){
  const d=join(c,meta.arm);mkdirSync(d,{recursive:true});
  writeFileSync(join(d,"cells.bin"),cells);writeFileSync(join(d,"heat.bin"),bytes);writeFileSync(join(d,"meta.json"),JSON.stringify(meta)+"\n");
 }
}else throw RangeError("Use structure or materialize");
