import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld,generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../../js/map-recipe-transfer.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23};
const heldouts=Object.freeze({"spring-a":719027731,"spring-b":2166136261,"spring-c":3947001123});
const [label,out]=process.argv.slice(2);
assert(out&&Object.hasOwn(heldouts,label));
const n=450,env="wetland",season="spring",seed="R217-paid-seedless-spring-banks";
const a=generateNewWorld(n,seed,env,ids,season,heldouts[label],true);
const recipe=parseMapRecipe(mapRecipeText(n,a.terrain)),replay=generateFromRecipe(n,recipe,ids);
assert.equal(recipe.noStartingSeeds,true);assert.equal(recipe.version,3);assert.equal(recipe.simulationSeed,heldouts[label]);
assert.equal(a.ledger.seeds,0);assert(a.ledger.liquid>0);assert.deepEqual(replay.cells,a.cells);
assert.deepEqual(replay.heat,a.heat);assert.deepEqual(replay.ledger,a.ledger);
const sha=x=>createHash("sha256").update(x).digest("hex");
const heat=Buffer.alloc(a.heat.length*2);a.heat.forEach((v,i)=>heat.writeInt16LE(v,2*i));
const src=a.cells;const s=(x,y)=>x*n+y;const cell=i=>src[4*i];
const wetX=[];
for (let x=0;x<n;x++) {
  if (Array.from({length:n},(_,y)=>cell(s(x,y))).includes(ids.Water)) wetX.push(x);
}
assert(wetX.length>0);
// Confirm a single connected actual liquid body, not a Stone proxy or shallow water in Soil.
const waterStart=src.findIndex((v,i)=>i%4===0&&v===ids.Water)/4;
assert(Number.isInteger(waterStart)&&waterStart>=0);
const wet=new Set([waterStart]),todo=[waterStart];
for(let k=0;k<todo.length;k++){
 const i=todo[k],x=Math.floor(i/n),y=i%n;
 for(const j of [y>0?i-1:-1,y+1<n?i+1:-1,x>0?i-n:-1,x+1<n?i+n:-1]){
  if(j>=0&&cell(j)===ids.Water&&!wet.has(j)){wet.add(j);todo.push(j);}
 }
}
assert.equal(wet.size,a.ledger.liquid);assert(wet.size>=2600);
const bands=new Map();
for (let x=2;x<n-2;x++) {
 for (let y=2;y<n-3;y++) {
  const site=s(x,y),donor=site+1;
  if (cell(site)!==ids.Empty||cell(site-1)!==ids.Empty||cell(donor)!==ids.Soil)continue;
  if (![ids.Soil,ids.Stone,ids.Wall].includes(cell(donor+1)))continue;
  if (src[4*donor+1]<4||src[4*donor+2]<3||a.heat[site]<5||a.heat[site-1]<5||a.heat[donor]<=0)continue;
  if ([site,site+1].some(i=>[i-n,i+n].some(j=>cell(j)===ids.Water)))continue;
  bands.set(x,{x,y,site,donor,distance:Math.min(...wetX.map(v=>Math.abs(v-x)))});
  break;
 }
}
const windows=[];
for(let x=2;x<n-4;x++){
  const sites=[bands.get(x),bands.get(x+1),bands.get(x+2)];
  if(sites.some(x=>!x)||Math.max(...sites.map(x=>x.y))-Math.min(...sites.map(x=>x.y))>1)continue;
  windows.push({x,sites,d:Math.max(...sites.map(x=>x.distance)),y:Math.max(...sites.map(x=>x.y))});
}
windows.sort((a,b)=>a.d-b.d||a.y-b.y||a.x-b.x);
const patches=[];
for (const w of windows){
 if(patches.length===4)break;
 if(!patches.some(v=>Math.abs(v.x-w.x)<16))patches.push(w);
}
assert.equal(patches.length,4,"fixed profile exactly four actual supported resource bands");
const plan=patches.flatMap((p,j)=>p.sites.map(({site,donor,x,y,distance})=>({site,donor,x,y,distance,j})));
assert.equal(new Set(plan.flatMap(v=>[v.site,v.donor])).size,2*plan.length);
const permission=new Set(plan.flatMap(v=>[v.site,v.donor]));
for(const arm of ["bare","soil","litter"]) {
 const b=src.slice();
 if(arm!=="bare"){
  for(const q of plan){
   const c=4*q.site,t=4*q.donor;
   b[t+1]-=3;b[t+2]-=2;
   const newVal=arm==="soil"?[ids.Soil,3,2,0]:[ids.Organic,50,0,0];
   b.set(newVal,c);
  }
 }
 let W=0,N=0,Water=0,Organic=0;const noted=[];
 for (let i=0;i<n*n;i++){
  const q=i*4,t=b[q];
  assert([ids.Empty,ids.Wall,ids.Sand,ids.Water,ids.Stone,ids.Soil,ids.Organic].includes(t));
  assert.equal(b[q+3],0);assert.equal(t===ids.Water,src[q]===ids.Water);
  if(t===ids.Water){Water++;W++;}
  if(t===ids.Soil){W+=b[q+2];N+=b[q+1];}
  if(t===ids.Organic){Organic++;W+=b[q+1]&15;N+=b[q+1]>>4;assert.equal(b[q+2],0);}
  if(t!==src[q]||b[q+1]!==src[q+1]||b[q+2]!==src[q+2]){
   assert(arm!=="bare"&&permission.has(i));noted.push(i);
  }
 }
 assert.equal(noted.length,arm==="bare"?0:permission.size);
 assert.equal(Organic,arm==="litter"?plan.length:0);
 assert.deepEqual([W,N,Water],[a.ledger.soilWater+a.ledger.liquid,a.ledger.minerals,a.ledger.liquid]);
 const path=join(out,arm);mkdirSync(path,{recursive:true});
 const m={label,arm,n,env,seed,season,recipe,openingTick:a.openingTicks,
  evolution:a.terrain.simulationSeed,ShaCells:sha(b),ShaHeat:sha(heat),originalBare:sha(src),W,N,Water,Organic,connectedLiteralWater:wet.size,
  budgetWAndN:arm==="bare"?[0,0]:[2*plan.length,3*plan.length],plan};
 writeFileSync(join(path,"cells.bin"),b);writeFileSync(join(path,"heat.bin"),heat);
 writeFileSync(join(path,"open.json"),JSON.stringify(m,null,2)+"\n");
}
