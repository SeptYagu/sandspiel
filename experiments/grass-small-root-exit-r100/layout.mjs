import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
const tags={
  "m300-grass":{size:300,environment:"grassland",absoluteDay:25,seed:"R100-fresh-autumn-grassland-native-exit-physical-20261222"},
  "m450-wetland":{size:450,environment:"wetland",absoluteDay:5,seed:"R100-fresh-spring-wetland-native-exit-physical-20261222"}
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
console.log("R100_OPENING "+JSON.stringify(meta));
