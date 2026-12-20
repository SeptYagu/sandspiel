// Four genuine tick-0 fixture cells. Never generate, transplant, or re-label evolved state.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
import {generateTwin,newTwinRecipe} from "./prototype.mjs";
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const ARMS=["v1","v1match","v2match","v2"];
const H=v=>createHash("sha256").update(v).digest("hex");
const json=v=>JSON.stringify(v);
const cellsOf=(b,i)=>[...b.subarray(4*i,4*i+4)];
const seq=p=>Array.from({length:4},(_,i)=>p+"-0"+(i+1));
const roster=Object.fromEntries([300,450].flatMap(n=>
  ["rw2-baseline-01","rw2-baseline-02",...seq("terraced-twin-pools-ecology-20261220-holdout")].map((seed,i)=>[
   n+"-"+(i+1),{n,seed,fresh:i>=2,startDay:i%2===0?0:10}])
));
const [label,root]=process.argv.slice(2);
assert.ok(root&&Object.hasOwn(roster,label),"exact registered case required");
assert.equal(VERSION,1);
const {n,seed,fresh,startDay}=roster[label];
const v1=generateWorld(n,seed,"grassland",S);
const recipe=newTwinRecipe(n,seed,S);
const twin=generateTwin(n,recipe,S);
assert.deepEqual(twin,generateTwin(n,recipe,S));
assert.equal(recipe.simulationSeed,v1.terrain.simulationSeed);
assert.deepEqual(v1.heat,twin.heat);
const encode=a=>{const b=Buffer.alloc(a.length*2);for(let k=0;k<a.length;k++)b.writeInt16LE(a[k],k*2);return b;};
function seeds(w,cells=w.cells){
 const out=[];
 for(let x=0;x<n;x++){
  const y=w.height[x]-1;
  const raw=cellsOf(cells,x*n+y);
  if(raw[0]===S.Seed)out.push({x,y,raw});
 }
 return out;
}
const safe=(w,x)=>{
 if(x<=0||x>=n-1||w.waterMask[x])return false;
 const i=x*n+w.height[x]-1;
 const site=cellsOf(w.cells,i),below=cellsOf(w.cells,i+1);
 return (site[0]===S.Empty||site[0]===S.Seed)&&below[0]===S.Soil&&
  below[1]>0&&below[2]>0&&w.heat[i]>=3&&w.heat[i]<=42&&w.heat[i+1]>0&&
  cellsOf(w.cells,i-1)[0]===S.Empty;
};
const outSeeds=seeds(twin);
const reserved=new Set(outSeeds.filter(t=>safe(v1,t.x)&&safe(twin,t.x)).map(t=>t.x));
const commonSites=[];
for(const t of outSeeds){
 let x=t.x;
 if(!reserved.has(t.x)){
   const all=Array.from({length:n},(_,k)=>k).filter(k=>!reserved.has(k)&&safe(v1,k)&&safe(twin,k));
   all.sort((a,b)=>Math.abs(a-t.x)-Math.abs(b-t.x)||a-b);
   assert.ok(all.length,"same legal column pool did not cover every existing seed");
   x=all[0];reserved.add(x);
 }
 commonSites.push({x,raw:t.raw,previewColumn:t.x});
}
assert.equal(new Set(commonSites.map(t=>t.x)).size,outSeeds.length);
function replant(w){
 const c=w.cells.slice();
 for(const o of seeds(w))c.fill(0,4*(o.x*n+o.y),4*(o.x*n+o.y+1));
 for(const o of commonSites){
   assert.ok(safe(w,o.x));
   const i=o.x*n+w.height[o.x]-1;
   assert.deepEqual(cellsOf(c,i),[0,0,0,0]);
   c.set(o.raw,i*4);
 }
 // Ground (including soil/water and all of the resource bytes) MUST NOT change
 // merely because the common planting positions differ.
 for(let i=0;i<c.length/4;i++){
   const a=cellsOf(w.cells,i),b=cellsOf(c,i);
   if(a[0]===S.Seed||b[0]===S.Seed){
     assert.ok([S.Seed,S.Empty].includes(a[0])&&[S.Seed,S.Empty].includes(b[0]));
   }else assert.equal(w.cells.subarray(4*i,4*i+4).every((v,j)=>v===c[4*i+j]),true);
 }
 return c;
}
function totals(c){
 const l={liquid:0,soilWater:0,packedWater:0,soilMineral:0,packedMineral:0,seeds:0,counts:{}};
 const payload=[];
 for(let k=0;k<c.length;k+=4){
   const [s,ra,rb]=c.subarray(k,k+3);
   assert.ok([0,1,3,13,19,22].includes(s));
   l.counts[s]=(l.counts[s]??0)+1;
   if(s===S.Water)l.liquid++;
   if(s===S.Soil){l.soilWater+=rb;l.soilMineral+=ra;}
   if(s===S.Seed){l.seeds++;l.packedWater+=rb&15;l.packedMineral+=rb>>4;payload.push(json(cellsOf(c,k/4)));}
 }
 l.actualWater=l.liquid+l.soilWater+l.packedWater;
 l.actualMineral=l.soilMineral+l.packedMineral+l.seeds;
 l.seedPayload=payload.sort();
 return l;
}
const comps={v1:v1.cells,v1match:replant(v1),v2match:replant(twin),v2:twin.cells};
const inventory=totals(v1.cells);
assert.equal(inventory.liquid,v1.ledger.liquid);
assert.equal(inventory.soilWater,v1.ledger.soilWater);
assert.equal(inventory.soilMineral,v1.ledger.minerals);
assert.equal(inventory.seeds,v1.ledger.seeds);
assert.equal(inventory.packedWater+inventory.packedMineral,0,"audit historical empty opening seed pockets");
const match0=seeds(v1,comps.v1match),match1=seeds(twin,comps.v2match);
const project=rows=>rows.map(({x,raw})=>[x,-1,...raw]);
assert.deepEqual(project(match0),project(match1));
const heat=encode(v1.heat);
const receipt={version:"map02-native-four-arm-v1",label,n,seed,fresh,startDay,rngSeed:recipe.simulationSeed,
   totals:inventory,recipe,heat:H(heat),common:project(match0),
   replacements:commonSites.filter(x=>x.x!==x.previewColumn).map(({x,previewColumn})=>[previewColumn,x]),
   pools:twin.audit.layout.map(p=>[p.lo,p.hi,p.line,p.volume]),
   hashes:{},seedPositions:{}};
for(const arm of ARMS){
 const c=comps[arm];const w=arm.startsWith("v1")?v1:twin;
 assert.deepEqual(totals(c),inventory);
 receipt.hashes[arm]=H(c);
 receipt.seedPositions[arm]=seeds(w,c);
}
assert.notEqual(receipt.hashes.v1,receipt.hashes.v2);
assert.notEqual(receipt.hashes.v1match,receipt.hashes.v2match);
mkdirSync(root,{recursive:true});
for(const arm of ARMS){
 const dir=join(root,arm);mkdirSync(dir);
 writeFileSync(join(dir,"cells.bin"),comps[arm]);
 writeFileSync(join(dir,"heat.bin"),heat);
 writeFileSync(join(dir,"meta.json"),json({label,arm,n,seed,fresh,startDay,rngSeed:recipe.simulationSeed,
    water:inventory.actualWater,mineral:inventory.actualMineral,seeds:inventory.seeds,
    positions:receipt.seedPositions[arm],pools:receipt.pools,hash:receipt.hashes[arm],heat:receipt.heat,roster:ARMS}));
}
writeFileSync(join(root,"layout.json"),json(receipt)+"\n");
console.log("TWIN_LAYOUT",json({label,n,seed,fresh,startDay,rngSeed:recipe.simulationSeed,count:inventory.seeds,
 water:inventory.actualWater,mineral:inventory.actualMineral,commonCount:receipt.common.length,
 replacements:receipt.replacements.length,heat:receipt.heat,hashes:receipt.hashes}));

