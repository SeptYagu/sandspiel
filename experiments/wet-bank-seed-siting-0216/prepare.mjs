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
  ["300-h1",300,"rw2-holdout-02","spring",false],["450-h1",450,"rw2-holdout-03","spring",false],
  ["300-s1",300,"map01-siting-20261222-300-fresh-spring","spring",true],
  ["300-s2",300,"map01-siting-20261222-300-fresh-autumn","autumn",true],
  ["450-s1",450,"map01-siting-20261222-450-fresh-summer","summer",true],
  ["450-s2",450,"map01-siting-20261222-450-fresh-autumn","autumn",true],
];
const ARMS=["v1","rich","seed-siting"];
const prior=JSON.parse(readFileSync(new URL("./replay-lock.json",import.meta.url)));
assert.equal(prior.archivedHead,"a0adc9f7bae1da1479e475d9ba1ec69732e466b8");
// Change only the opening coordinate of an actual Seed. Keep every
// existing ground, litter, water, thermal and other living cell untouched.
function useSeedSiting(rich,n){
  const w={...rich,cells:rich.cells.slice(),ledger:{...rich.ledger}};
  const c=rich.cells,d=w.cells,h=rich.height,t=rich.heat;
  const first=rich.waterMask.indexOf(1),last=rich.waterMask.lastIndexOf(1);
  const bank=Math.round(.06*n),shoulder=Math.round(.09*n),moves=[];
  const at=(x,y)=>x*n+y,sp=(x,y)=>c[4*at(x,y)],current=(x,y)=>d[4*at(x,y)];
  const protectedStarts=[];
  for(let x=0;x<n;x++){
    const y=h[x]-1;
    if([S.Fungus,S.TreeSeed].includes(sp(x,y)))protectedStarts.push([x,y]);
  }
  const protectedSite=(x,y)=>protectedStarts.some(([a,b])=>Math.abs(a-x)+Math.abs(b-y)<=4);
  const used=new Set();
  for(const [shore,sign,edge] of [[0,-1,first-1],[1,1,last+1]]){
    const closes=x=>x>0&&x<n-1&&(x-edge)*sign>=0&&(x-edge)*sign<shoulder;
    for(let k=0;k<bank;k++){
      const x=edge+sign*k,y=h[x]-1,i=at(x,y);
      if(!closes(x)||used.has(x)||protectedSite(x,y)||sp(x,y)!==S.Seed||sp(x,y+1)!==S.Organic)continue;
      const choice=[1,2,3,4,5,6,7,8].flatMap(j=>[x+sign*j,x-sign*j]).find(xx=>{
        if(!closes(xx)||used.has(xx)||rich.waterMask[xx])return false;
        const yy=h[xx]-1,j=at(xx,yy);
        if(protectedSite(xx,yy)||sp(xx,yy)!==S.Empty||current(xx,yy)!==S.Empty||t[j]<=0)return false;
        if(sp(xx,yy+1)!==S.Soil||t[j+1]<=0||d[4*(j+1)+1]===0||d[4*(j+1)+2]===0)return false;
        if(yy+2>=n||sp(xx,yy+2)!==S.Soil||t[j+2]<=0||
           [xx-1,xx+1].some(col=>![S.Soil,S.Organic].includes(sp(col,yy+2))))return false;
        return [xx-1,xx+1].every(col=>col===x||current(col,h[col]-1)!==S.Seed);
      });
      if(choice===undefined)continue;
      const yy=h[choice]-1,j=at(choice,yy);
      assert.ok(c.subarray(i*4,i*4+4).every((v,k)=>v===[S.Seed,30,0,0][k]));
      assert.ok(c.subarray(j*4,j*4+4).every(v=>v===0));
      d.set(c.subarray(i*4,i*4+4),j*4);d.fill(0,i*4,i*4+4);
      moves.push({shore,x,y,toX:choice,toY:yy,water:d[4*(j+1)+2],mineral:d[4*(j+1)+1]});
      used.add(x);used.add(choice);
    }
  }
  w.moves=moves;return w;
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
 const rich=stockMeadow(generateWetMeadow(n,seed,S),n,S);
 const candidate=useSeedSiting(rich,n);
 assert.equal(rich.terrain.simulationSeed,natural.terrain.simulationSeed);
 assert.deepEqual(rich.height,candidate.height);assert.deepEqual(rich.waterMask,candidate.waterMask);assert.deepEqual(rich.heat,candidate.heat);
 const changed=new Set();
 for(const {x,y,toX,toY} of candidate.moves){
  for(const i of [x*n+y,toX*n+toY]){
   assert.ok(!changed.has(i));changed.add(i);
   assert.deepEqual(Array.from(rich.cells.subarray((i+1)*4,(i+2)*4)),Array.from(candidate.cells.subarray((i+1)*4,(i+2)*4)));
  }
  assert.deepEqual(Array.from(rich.cells.subarray((x*n+y)*4,(x*n+y+1)*4)),Array.from(candidate.cells.subarray((toX*n+toY)*4,(toX*n+toY+1)*4)));
 }
 for(let k=0;k<rich.cells.length;k++)if(rich.cells[k]!==candidate.cells[k])assert.ok(changed.has(Math.floor(k/4)));
 const ret=[];
 for(const [i,w] of [natural,rich,candidate].entries()){
  const a=ARMS[i],bytes=Buffer.alloc(n*n*2);
  w.heat=Int16Array.from(w.heat,t=>t+heatOffset);
  w.heat.forEach((t,k)=>bytes.writeInt16LE(t,2*k));
  const meta={caseNumber,arm:a,size:n,seed,season,fresh,start,rngSeed:natural.terrain.simulationSeed,
   cells:hash(w.cells),temperature:hash(bytes),...measure(w,n),moves:w.moves??[]};
  if(i>0)assert.ok(meta.stock.liquid>0&&meta.initialDepth>=5&&meta.bankSeedCounts.every(p=>p>=2));
  ret.push({meta,bytes,cells:w.cells});
 }
 const [,r,b]=ret.map(w=>w.meta);
 assert.equal(r.temperature,b.temperature);assert.deepEqual(r.frozenBasin,b.frozenBasin);
 assert.deepEqual(r.stock,b.stock);
 const byKey=list=>new Map(list.map(q=>[[q.x,q.y].join('/'),q]));
 const oldBy=byKey(r.list),newBy=byKey(b.list);
 for(const q of b.moves){
  const from=[q.x,q.y].join('/'),to=[q.toX,q.toY].join('/');
  assert.equal(oldBy.get(from)?.kind,"grass");assert.equal(newBy.get(to)?.kind,"grass");
  assert.equal(newBy.get(to)?.water,q.water);assert.equal(newBy.get(to)?.mineral,q.mineral);
  assert.ok(!oldBy.has(to)&&!newBy.has(from));
  oldBy.delete(from);newBy.delete(to);
 }
 assert.deepEqual(oldBy,newBy);
 assert.equal(r.stock.fungi,2);assert.deepEqual(r.lakeColumns,b.lakeColumns);
 assert.ok(r.moves.length===0 && b.moves.length===changed.size/2);
 if(!fresh)for(const q of ret.slice(0,2).map(x=>x.meta)) {
   const lock=prior.inputs[caseNumber][q.arm];
   assert.equal(q.cells,lock.cells);assert.equal(q.temperature,lock.temperature);assert.equal(q.rngSeed,lock.rngSeed);
 }
 return ret;
}
const [action,a,b,c]=process.argv.slice(2);
if(action==="structure"){
 const m=cases.flatMap(x=>{
  const A=triplet(x).map(w=>w.meta);assert.deepEqual(A,triplet(x).map(w=>w.meta));
  return A;
 });
 assert.equal(m.length,18);
 // Frozen opportunity guard: never swap test seeds after seeing these counts.
 const candidates=m.filter(r=>r.arm==="seed-siting");
 const exposure=candidates.map(r=>[r.caseNumber,[0,1].map(side=>r.moves.filter(z=>z.shore===side).length)]);
 writeFileSync(a,JSON.stringify(m,null,2)+"\n");
 console.log("WET_BANK_SEED_SITING_GEOMETRY "+JSON.stringify(exposure));
 assert.ok(exposure.every(([,sides])=>sides.every(count=>count>=1)),
   "Every frozen natural world must have an actual new seed spot on each shore");
 assert.ok(candidates.filter(r=>r.fresh).reduce((a,r)=>a+r.moves.length,0)>=20,
   "Fresh actual wet seeded-soil placement exposure below 20 total; no matrix");
 console.log("WET_BANK_OPENINGS_LOCKED "+JSON.stringify(m.map(({caseNumber,arm,stock,cells,temperature,bankSeedCounts,moves})=>({caseNumber,arm,stock,cells,temperature,bankSeedCounts,moves}))));
}else if(action==="materialize"){
 const spec=cases.find(q=>q[0]===a);assert.ok(spec);
 const lock=JSON.parse(readFileSync(b,"utf8")).filter(x=>x.caseNumber===a);
 const e=triplet(spec);assert.deepEqual(e.map(x=>x.meta),lock);
 for(const {meta,bytes,cells} of e){
  const d=join(c,meta.arm);mkdirSync(d,{recursive:true});
  writeFileSync(join(d,"cells.bin"),cells);writeFileSync(join(d,"heat.bin"),bytes);writeFileSync(join(d,"meta.json"),JSON.stringify(meta)+"\n");
 }
}else throw RangeError("Use structure or materialize");
