import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld as v1} from "../../js/worldgen.mjs";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
import {openingSeason} from "../../js/opening-season.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23};
const fixed={
 "g300-s":{n:300,type:"grassland",season:"spring",seed:"R125-fresh-grass-300-spring-litter-pocket"},
 "w300-a":{n:300,type:"wetland",season:"autumn",seed:"R125-fresh-wet-300-autumn-litter-pocket"},
 "g450-a":{n:450,type:"grassland",season:"autumn",seed:"R125-fresh-grass-450-autumn-litter-pocket"},
 "w450-s":{n:450,type:"wetland",season:"spring",seed:"R125-fresh-wet-450-spring-litter-pocket"},
};
const [flag,out,arm]=process.argv.slice(2);
const sha=b=>createHash("sha256").update(b).digest("hex");
const heatBytes=a=>{const v=Buffer.alloc(a.length*2);a.forEach((x,i)=>v.writeInt16LE(x,2*i));return v;};
const write=(path,data)=>writeFileSync(path,JSON.stringify(data,null,2)+"\n");
const W=2, N=3;
function ledger(a){
  const q={liquid:0,soilWater:0,soilMinerals:0,organicCells:0,organicWater:0,organicMinerals:0,seeds:0};
  for(let i=0;i<a.length;i+=4){
    const s=a[i];assert(Object.values(ids).includes(s),"unknown material in opening");
    if(s===ids.Water)q.liquid++;
    if(s===ids.Seed)q.seeds++;
    if(s===ids.Soil){q.soilWater+=a[i+2];q.soilMinerals+=a[i+1];}
    if(s===ids.Organic){q.organicCells++;q.organicWater+=a[i+1]&15;q.organicMinerals+=a[i+1]>>4;}
  }
  return {...q,W:q.liquid+q.soilWater+q.organicWater,N:q.seeds+q.soilMinerals+q.organicMinerals};
}
function opening(label){
  const k=fixed[label],{n,type,season,seed}=k;
  const raw=v1(n,seed,type,ids);
  const prepared=generateNewWorld(n,seed,type,ids,season);
  const {cells,heat,height,waterMask}=prepared;
  assert.deepEqual(cells,raw.cells);assert.deepEqual(prepared.ledger,raw.ledger);
  assert.deepEqual(v1(n,seed,type,ids),raw);
  assert.deepEqual(generateNewWorld(n,seed,type,ids,season),prepared);
  assert.equal(prepared.terrain.simulationSeed,raw.terrain.simulationSeed);
  const phase=openingSeason(season),tick=prepared.openingTicks??0;
  assert.equal(phase.tick,tick);assert(heat.every((t,i)=>t-raw.heat[i]===phase.heatOffset));
  const start=ledger(cells);assert.deepEqual([start.liquid,start.soilWater,start.soilMinerals,start.seeds,start.organicCells],
    [raw.ledger.liquid,raw.ledger.soilWater,raw.ledger.minerals,raw.ledger.seeds,0]);
  const at=(x,y)=>(x*n+y)*4;
  const seeds=[];
  for(let x=0;x<n;x++)if(cells[at(x,height[x]-1)]===ids.Seed)seeds.push([x,height[x]-1]);
  assert.equal(seeds.length,start.seeds);
  if(seeds.length===0)throw Error("frozen ordinary seed-living case did not really open with Seed");
  const range=(cx)=>{
     const near=[cx-2,cx-1,cx,cx+1,cx+2];
     if(near.some(x=>x<2||x>=n-2||waterMask[x]))return null;
     const points=[];
     for(const x of [cx-1,cx,cx+1]){
        const y=height[x]-1,i=at(x,y),j=i+4;
        if(y<3||y+3>=n||Math.abs(height[cx]-height[x])>1||
         cells[i]!==ids.Empty||cells[i-4]!==ids.Empty||cells[j]!==ids.Soil||cells[j+4]!==ids.Soil||
         cells[j+2]<2||cells[j+1]<1||heat[j/4]<=0||heat[i/4]<5||heat[i/4]>37)return null;
        if(seeds.some(([sx,sy])=>Math.abs(sx-x)+Math.abs(sy-y)<=4))return null;
        points.push({x,y,i,height:height[x],temp:heat[i/4],actualSoilW:cells[j+2],actualSoilN:cells[j+1]});
     }
     if(points.some(p=>Math.abs(p.x-cx)+Math.abs(p.y-points[1].y)>4))return null;
     if(!seeds.some(([x,y])=>Math.abs(x-cx)+Math.abs(y-points[1].y)<=20))return null;
     return points;
  };
  const pockets=[];
  for (const [lo,hi,mid] of [[.12,.42,.26],[.58,.88,.74]]){
      const cols=Array.from({length:n},(_,x)=>x).filter(x=>x>=n*lo&&x<=n*hi)
        .sort((x,y)=>Math.abs(x-n*mid)-Math.abs(y-n*mid)||x-y);
      const x=cols.find(z=>range(z)!==null);
      if(x!==undefined)pockets.push(range(x));
  }
  if(pockets.length===2)assert(pockets[1][1].x-pockets[0][1].x>=n*.15);
  const out={label,...k,evolution:raw.terrain.simulationSeed,tick,material:start,openedSeeds:seeds.length,
      valid:pockets.length===2,pockets,originalCells:sha(cells),sameHeat:sha(heatBytes(heat)),waterMask:sha(waterMask)};
  return {out,cells,heat};
}
function apply(data,arm){
 const {out,cells,heat}=data;assert(["v1","litter","soil"].includes(arm));
 assert(out.valid,"predeclared pockets unavailable: no substitution");
 const b=cells.slice();
 const changed=out.pockets.flatMap(x=>x).map(x=>x.i);
 if(arm!=="v1")for(const i of changed){
   assert.deepEqual(Array.from(b.slice(i,i+4)),[0,0,0,0]);
   b.set(arm==="litter"?[ids.Organic,(N<<4)|W,0,0]:[ids.Soil,N,W,0],i);
 }
 const actual=[];
 for(let i=0;i<b.length;i+=4)if(!b.subarray(i,i+4).every((v,j)=>v===cells[i+j]))actual.push(i);
 assert.deepEqual(actual,arm==="v1"?[]:changed.slice().sort((x,y)=>x-y));
 const resource=ledger(b);
 assert.equal(resource.liquid,out.material.liquid);assert.equal(resource.seeds,out.material.seeds);
 assert.equal(resource.W,out.material.W+(arm==="v1"?0:changed.length*W));
 assert.equal(resource.N,out.material.N+(arm==="v1"?0:changed.length*N));
 if(arm==="litter"){
   assert.equal(resource.soilWater,out.material.soilWater);assert.equal(resource.soilMinerals,out.material.soilMinerals);
   assert.equal(resource.organicCells,changed.length);
 }
 const packed=heatBytes(heat);
 assert.equal(sha(packed),out.sameHeat);
 return {b,packed,meta:{...out,arm,start:resource,cells:sha(b)}};
}
if(flag==="geometry"){
  const items=Object.keys(fixed).map(label=>opening(label));
  const outdata=items.map(x=>({layout:x.out,initial:x.out.valid?["v1","litter","soil"].map(arm=>apply(x,arm).meta):[]}));
  const complete=outdata.every(x=>x.layout.valid);
  mkdirSync(out,{recursive:true});write(join(out,"geometry.json"),{complete,items:outdata});
  console.log("R125_GEOMETRY "+JSON.stringify(outdata.map(x=>[x.layout.label,x.layout.pockets.length,x.layout.openedSeeds])));
  if(!complete)process.exitCode=3;
}else{
  const x=opening(flag),q=apply(x,arm);
  mkdirSync(out,{recursive:true});writeFileSync(join(out,"cells.bin"),q.b);writeFileSync(join(out,"heat.bin"),q.packed);
  write(join(out,"meta.json"),q.meta);
}
