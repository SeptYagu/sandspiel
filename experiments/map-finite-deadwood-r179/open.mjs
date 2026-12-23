import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Wood:7,Stone:13,Seed:19,Soil:22,Organic:23};
const cases={
 "g300-s":[300,"grassland","spring","R179-finite-deadwood-g300-spring-brook"],
 "w300-a":[300,"wetland","autumn","R179-finite-deadwood-w300-autumn-carr"],
 "g450-u":[450,"grassland","summer","R179-finite-deadwood-g450-summer-stile"],
 "w450-w":[450,"wetland","winter","R179-finite-deadwood-w450-winter-fen"],
};
const [label,out,arm]=process.argv.slice(2);
assert(label in cases&&["stock","wood"].includes(arm));
const [n,env,season,seed]=cases[label], get=()=>generateNewWorld(n,seed,env,ids,season);
const a=get();assert.deepEqual(a,get());assert(a.ledger.seeds>0);
const original=Buffer.from(a.cells), candidate=Buffer.from(original);
const heat=Buffer.alloc(a.heat.length*2);a.heat.forEach((t,i)=>heat.writeInt16LE(t,2*i));
const sha=b=>createHash("sha256").update(b).digest("hex");
const at=(b,p)=>b.subarray(p*4,p*4+4);
function ledger(b) {
 let W=0,N=0,Seed=[],Water=[],Wood=[];
 for(let i=0;i<b.length;i+=4) {
  const p=i/4,c=b[i];assert(Object.values(ids).includes(c)&&c!==ids.Organic&&b[i+3]===0);
  if(c===ids.Water) {Water.push(p);W++;}
  if(c===ids.Soil) {W+=b[i+2];N+=b[i+1];}
  if(c===ids.Seed) {assert.equal(b[i+2],0);N++;Seed.push(p);}
  if(c===ids.Wood) {assert.deepEqual([...at(b,p)],[ids.Wood,50,0,0]);N+=4;Wood.push(p);}
 }
 return {W,N,Seed,Water,Wood};
}
const before=ledger(original);
assert.deepEqual([before.W-before.Water.length,before.N-before.Seed.length,before.Seed.length,before.Water.length,before.Wood.length],
 [a.ledger.soilWater,a.ledger.minerals,a.ledger.seeds,a.ledger.liquid,0]);
const geometric=[];
for(let x=4;x<n-4;x++){
 for(let y=2;y<n-10;y++){
  const i=x*n+y,s=i+1;
  // Strictly open to air, not in a liquid footprint. Limit project to one log surface per column.
  if(original[i*4]!==ids.Empty||original[(i-1)*4]!==ids.Empty||original[s*4]!==ids.Soil||!original[s*4+2])continue;
  if([i-n,i+n,i+n-1,i-n-1,i+n+1,i-n+1].some(j=>original[j*4]===ids.Water))continue;
  const ds=[1,2,3,4,5,6].map(d=>s+d);
  if(ds.some(j=>original[j*4]!==ids.Soil))continue;
  const donors=ds.slice(2).map(j=>[j,original[j*4+1]]);
  if(donors.some(([,mineral])=>mineral<2))continue;
  const minDist=Math.min(...before.Seed.map(j=>Math.abs(Math.floor(j/n)-x)+Math.abs(j%n-y)));
  if(minDist<3||minDist>24)continue;
  geometric.push({i,s,x,y,minDist,donors});
  break;
 }
}
const plan=[];
for(const q of geometric){
 if(plan.some(p=>Math.abs(p.x-q.x)<(n===300?15:19)))continue;
 plan.push(q);
 if(plan.length===(n===300?8:12))break;
}
assert(plan.length>=4,"freeze this opening, do not pick new seeds if the finite resource footprint is too rare");
const expectedDelta=new Map;
for(const p of plan){
 assert.deepEqual([...at(original,p.i)],[ids.Empty,0,0,0]);
 assert.equal(p.s,p.i+1);
 at(candidate,p.i).set([ids.Wood,50,0,0]);
 expectedDelta.set(p.i,[ids.Wood,50,0,0]);
 for(const [j,mineral] of p.donors){
   assert(!expectedDelta.has(j));
   candidate[j*4+1]=mineral-1;
   expectedDelta.set(j,[ids.Soil,mineral-1,original[j*4+2],0]);
 }
}
for(let j=0;j<n*n;j++) {
 if(expectedDelta.has(j))assert.deepEqual([...at(candidate,j)],expectedDelta.get(j));
 else assert(at(candidate,j).equals(at(original,j)));
}
const after=ledger(candidate);
assert.deepEqual([before.W,before.N,before.Seed,before.Water],[after.W,after.N,after.Seed,after.Water]);
assert.deepEqual(after.Wood,plan.map(q=>q.i).sort((a,b)=>a-b));
const cells=arm==="stock"?original:candidate;
const meta={label,n,env,season,seed,arm,openingTick:a.openingTicks??0,evolution:a.terrain.simulationSeed,
 BaseShaCells:sha(original),WoodShaCells:sha(candidate),ShaCells:sha(cells),ShaHeat:sha(heat),
 W:before.W,N:before.N,Seed:before.Seed.length,Water:before.Water.length,
 SeedSitesSha:sha(Buffer.from(JSON.stringify(before.Seed))),LiquidSitesSha:sha(Buffer.from(JSON.stringify(before.Water))),
 geometryOnlyNotEcologicalGain:true, eligibleSurfaceColumns:geometric.length,plan};
mkdirSync(out,{recursive:true});
writeFileSync(join(out,"cells.bin"),cells);writeFileSync(join(out,"heat.bin"),heat);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
