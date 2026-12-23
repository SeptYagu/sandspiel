import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld,generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../../js/map-recipe-transfer.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const cases={
 "grass-a": ["R210-stock-hundred-grassland-20261223-a",806,49,3768515240],
 "grass-b": ["R211-grassland-first-day-water-20261223-b",991,52,2737221528],
};
const [label,arm,out]=process.argv.slice(2);
assert(Object.hasOwn(cases,label)&&["seeded","bare"].includes(arm)&&out);
const [seed,liquid,seeds,evolution]=cases[label],n=450,env="grassland",season="summer";
const ref=generateNewWorld(n,seed,env,ids,season);
const w=generateNewWorld(n,seed,env,ids,season,undefined,arm==="bare");
assert.equal(w.openingTicks,96000);
assert.equal(w.terrain.simulationSeed,evolution);
assert.equal(w.ledger.liquid,liquid);
assert.equal(ref.ledger.seeds,seeds);
assert.equal(w.ledger.seeds,arm==="seeded"?seeds:0);
assert.deepEqual(w.ledger,{...ref.ledger,seeds:w.ledger.seeds});
assert(w.heat.every((v,i)=>v===ref.heat[i]));
const sha=x=>createHash("sha256").update(x).digest("hex");
const shape=w.cells.slice();
let x0=n,y0=n,x1=0,y1=0;
for(let p=0;p<n*n;p++){
 const pos=4*p,t=w.cells[pos];
 if(ref.cells[pos]===ids.Seed){
   assert.equal(t,arm==="bare"?ids.Empty:ids.Seed);shape.fill(0,pos,pos+4);
 } else {
   assert.equal(t,ref.cells[pos]);
   for(let i=1;i<4;i++)assert.equal(w.cells[pos+i],ref.cells[pos+i]);
 }
 if(t!==ids.Water)continue;
 const x=Math.floor(p/n),y=p%n;x0=Math.min(x,x0);y0=Math.min(y,y0);x1=Math.max(x,x1);y1=Math.max(y,y1);
}
assert(x0<=x1&&y0<=y1);
const box=[Math.max(0,x0-2),Math.max(0,y0-4),Math.min(n-1,x1+2),Math.min(n-1,y1+4)];
const recipe=parseMapRecipe(mapRecipeText(n,w.terrain)),replay=generateFromRecipe(n,recipe,ids);
assert(w.cells.every((v,i)=>v===replay.cells[i])&&w.heat.every((v,i)=>v===replay.heat[i]));
assert.deepEqual(w.ledger,replay.ledger);
const h=Buffer.alloc(w.heat.length*2);
w.heat.forEach((v,i)=>h.writeInt16LE(v,2*i));
const meta={arm,label,n,env,seed,season,evolution,recipe,box,openingTick:w.openingTicks,
 ShaCells:sha(w.cells),ShaGroundWithoutOpeningSeeds:sha(shape),ShaHeat:sha(h),
 W:w.ledger.soilWater+w.ledger.liquid,N:w.ledger.minerals+w.ledger.seeds,
 liquid:w.ledger.liquid,seeds:w.ledger.seeds};
mkdirSync(out,{recursive:true});
writeFileSync(join(out,"cells.bin"),w.cells);
writeFileSync(join(out,"heat.bin"),h);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
