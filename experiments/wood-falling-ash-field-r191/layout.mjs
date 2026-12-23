import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
const cases={
  "m300-spring":{size:300,environment:"grassland",season:"spring",absoluteDay:0,seed:"R191-falling-residue-spring-grass-ridge"},
  "m450-summer":{size:450,environment:"wetland",season:"summer",absoluteDay:10,seed:"R191-falling-residue-summer-wetland-alder"},
  "m300-autumn":{size:300,environment:"wetland",season:"autumn",absoluteDay:20,seed:"R191-falling-residue-autumn-wet-fringe"},
  "m450-winter":{size:450,environment:"mountain",season:"winter",absoluteDay:30,seed:"R191-falling-residue-winter-mountain-moraine"}
};
const [label,dir]=process.argv.slice(2);const k=cases[label];assert(k&&dir);
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const p=generateNewWorld(k.size,k.seed,k.environment,ids,k.season);
assert.equal(p.openingTicks??0,k.absoluteDay*9600);
assert.deepEqual(p,generateNewWorld(k.size,k.seed,k.environment,ids,k.season));
const {cells,heat,ledger,terrain}=p;
assert(ledger.seeds>0&&ledger.soilWater>0&&ledger.minerals>0);
const h=Buffer.alloc(heat.length*2);heat.forEach((x,i)=>h.writeInt16LE(x,2*i));
const sha=b=>createHash("sha256").update(b).digest("hex");
const meta={label,...k,rng:terrain.simulationSeed,W:ledger.soilWater+ledger.liquid,N:ledger.minerals+ledger.seeds,S:ledger.seeds,cells:sha(cells),heat:sha(h)};
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"cells.bin"),cells);writeFileSync(join(dir,"heat.bin"),h);
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta,null,2)+"\n");
console.log("R191_OPENING "+JSON.stringify(meta));
