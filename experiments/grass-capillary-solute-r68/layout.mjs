import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
const tags={
  "m300-b68":{size:300,environment:"grassland",absoluteDay:0,seed:"R68-20261222-300-spring-archipelago-finite-capillary"},
  "m450-b68":{size:450,environment:"wetland",absoluteDay:20,seed:"R68-20261222-450-autumn-floor-finite-capillary"}
};
const [label,dir]=process.argv.slice(2);const k=tags[label];assert(k&&dir);
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const {cells,heat,ledger,terrain}=generateWorld(k.size,k.seed,k.environment,ids);
assert(ledger.seeds>0&&ledger.soilWater>0&&ledger.minerals>0);
const h=Buffer.alloc(heat.length*2);heat.forEach((x,i)=>h.writeInt16LE(x,2*i));
const sha=b=>createHash("sha256").update(b).digest("hex");
const meta={label,...k,rng:terrain.simulationSeed,W:ledger.soilWater+ledger.liquid,N:ledger.minerals+ledger.seeds,S:ledger.seeds,
  cells:sha(cells),heat:sha(h)};
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"cells.bin"),cells);writeFileSync(join(dir,"heat.bin"),h);
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta, null, 2)+"\n");
console.log("R68_OPENING "+JSON.stringify(meta));
