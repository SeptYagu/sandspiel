import fs from "node:fs";
import assert from "node:assert/strict";
import {generateNewWorld} from "../js/worldgen-recipe.mjs";
const [profile,out]=process.argv.slice(2);
assert(["grass","wet"].includes(profile));const wetShore=profile==="wet",environment="grassland";
const n=450,species={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
// Preregistered new seed sequence and physical root-space selection only.
// No ecological rollout, no result-based tuning, no synthetic founder slot.
const candidates=[];let chosen=null;
for(let k=0;k<16;k++){
 const seed=`r373-external-${profile}-${String(k).padStart(3,"0")}`;
 const w=generateNewWorld(n,seed,environment,species,"spring",undefined,true,wetShore);
 assert.equal(w.terrain.version,wetShore?4:3);assert.equal(w.openingTicks??0,0);assert.equal(w.ledger.seeds,0);
 const slots=[];
 for(let x=1;x<n-1;x++){
  const y=w.height[x]-1;
  if(y<1||y>=n-1)continue;
  const i=x*n+y,j=i+1;
  if(w.cells[4*i]!==0||w.cells[4*j]!==22||w.cells[4*j+1]<1||w.cells[4*j+2]<1||w.heat[j]<=0)continue;
  if(slots.length&&x-slots.at(-1)[0]<3)continue;
  slots.push([x,y]);
 }
 candidates.push({seed,eligibleSpacing3:slots.length});fs.writeFileSync(out+".eligible.json",JSON.stringify(candidates));
 if(slots.length>=100){chosen={w,slots,seed,index:k};break;}
}
assert(chosen,"No real candidate in the preregistered geometry-only sequence supports 100 independent suitable root positions; no synthetic top-up.");
const {w,slots,seed,index}=chosen;
const selected=Array.from({length:100},(_,i)=>slots[Math.round(i*(slots.length-1)/99)]);
assert.equal(new Set(selected.map(x=>x[0])).size,100);
fs.writeFileSync(out,JSON.stringify({size:n,seed,environment,simulation_seed:w.terrain.simulationSeed,heat:Array.from(w.heat),cells:Array.from(w.cells),slots:selected,eligibleSpacing3:slots.length,selectionCandidates:candidates,selectedCandidateIndex:index,recipe:wetShore?"wet-shore-seed-free":"seed-free",terrain_version:w.terrain.version,opening_ticks:w.openingTicks??0}));
