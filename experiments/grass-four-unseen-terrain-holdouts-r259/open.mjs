import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld,generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../../js/map-recipe-transfer.mjs";
import {openingPreset} from "../../js/world-presets.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const preset=openingPreset("lake");
assert.equal(preset.seed,"dry-ridges-native-heldout-20261221-01");
const cases={
  "lake-s":[preset.size,preset.environment,"spring",preset.seed,110],
  "grass-u":[450,"grassland","summer","R210-stock-hundred-grassland-20261223-a",129],
};
const [label,arm,out]=process.argv.slice(2);
assert(Object.hasOwn(cases,label)&&["default","holdout"].includes(arm)&&out);
const [n,env,season]=cases[label];
const sha=a=>createHash("sha256").update(a).digest("hex");
function eligible(bare){
 const {cells,heat,height:tops}=bare;const all=[];let last=-3;
 for(let x=1;x<n-1;x++){const y=tops[x],p=(x*n+y)*4,q=p-4;
 if(x-last<3||tops[x-1]>y+1||tops[x+1]>y+1||cells[q]!==ids.Empty||!cells[p+1]||!cells[p+2]||heat[q/4]<3||heat[q/4]>42)continue;
 last=x;all.push([x,y-1]);}return all;
}
const geometryScreen=[];let seed,geometricCount;
for(let index=0;index<16;index++){
 const candidate='R259-stock-external-20261224-v1/'+label+'/'+arm+'/'+index;
 const field=generateNewWorld(n,candidate,env,ids,season,undefined,true);
 const available=eligible(field).length;
 geometryScreen.push({index,seed:candidate,available,initialCellSHA:sha(field.cells)});
 if(available>=100){seed=candidate;geometricCount=available;break;}
}
mkdirSync(out,{recursive:true});writeFileSync(join(out,'geometry-screen.json'),JSON.stringify(geometryScreen)+'\n');
assert(seed&&geometricCount>=100,'no terrain among the 16 fixed seeds held 100 suitable 3-column-separated sites; do not simulate');
const held=()=>createHash("sha256").update(["R259-stock-external-20261224-v1",label,arm,seed].join("|")).digest().readUInt32LE(0);
const baseline=generateNewWorld(n,seed,env,ids,season,undefined,false);
const defaultBare=generateNewWorld(n,seed,env,ids,season,undefined,true);
const auto=defaultBare.terrain.simulationSeed;
assert.notEqual(held(),auto);
const evolution=arm==="default"?auto:held();
const bare=generateNewWorld(n,seed,env,ids,season,evolution,true);
const {cells,heat}=bare;
assert(cells.every((v,i)=>v===defaultBare.cells[i]));
assert(heat.every((v,i)=>v===baseline.heat[i]));
assert(heat.every((v,i)=>v===defaultBare.heat[i]));
assert.equal(bare.openingTicks,baseline.openingTicks??0);
assert.equal(bare.openingTicks,defaultBare.openingTicks);
let nativeStartingSeeds=0;
for(let j=0;j<cells.length;j+=4){
  if(baseline.cells[j]===ids.Seed){
    assert.equal(cells[j],ids.Empty);
    assert.deepEqual(Array.from(cells.slice(j,j+4)),[0,0,0,0]);
    nativeStartingSeeds++;
  } else {
    for(let d=0;d<4;d++)assert.equal(cells[j+d],baseline.cells[j+d]);
  }
}
assert.equal(nativeStartingSeeds,baseline.ledger.seeds);
assert.deepEqual(bare.ledger,{...baseline.ledger,seeds:0});
const recipe=parseMapRecipe(mapRecipeText(n,bare.terrain));
assert.deepEqual(recipe,{kind:"sandspiel-map-recipe",version:3,size:n,seed,environment:env,startSeason:season,simulationSeed:evolution,noStartingSeeds:true});
const rebuilt=generateFromRecipe(n,recipe,ids);
assert(rebuilt.cells.every((v,i)=>v===cells[i])&&rebuilt.heat.every((v,i)=>v===heat[i]));
assert.deepEqual(rebuilt.ledger,bare.ledger);
const tops=bare.height;
const candidates=[];
let last=-3;
for(let x=1;x<n-1;x++){
  const y=tops[x],p=(x*n+y)*4,q=p-4;
  if(x-last<3||tops[x-1]>y+1||tops[x+1]>y+1||cells[q]!==ids.Empty||
    !cells[p+1]||!cells[p+2]||heat[q/4]<3||heat[q/4]>42)continue;
  last=x;candidates.push([x,y-1]);
}
assert.equal(candidates.length,geometricCount);
const slots=Array.from({length:100},(_,i)=>candidates[Math.floor(i*(candidates.length-1)/99)]);
assert(new Set(slots.map(a=>a[0])).size===100&&slots.every(([x],i)=>!i||x-slots[i-1][0]>=3));
const hn=Buffer.alloc(heat.length*2);
heat.forEach((v,i)=>hn.writeInt16LE(v,2*i));
const W=bare.ledger.soilWater+bare.ledger.liquid,N=bare.ledger.minerals;
const meta={geometryScreen,arm,label,n,env,seed,season,evolution,automaticEvolution:auto,recipe,openingTick:bare.openingTicks,
 ShaCells:sha(cells),ShaHeat:sha(hn),W,N,Water:bare.ledger.liquid,nativeStartingSeeds,geometricCount,slots};
mkdirSync(out,{recursive:true});
writeFileSync(join(out,"cells.bin"),cells);
writeFileSync(join(out,"heat.bin"),hn);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
