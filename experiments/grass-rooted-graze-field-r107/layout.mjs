import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateWorld as terrainV1} from "../../js/worldgen.mjs";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
const tags={
  "m300-grass-spring": {
    "size": 300,
    "environment": "grassland",
    "startSeason": "spring",
    "seed": "R107-independent-basal-spring-grassland-v1-20261222"
  },
  "m300-wetland-autumn": {
    "size": 300,
    "environment": "wetland",
    "startSeason": "autumn",
    "seed": "R107-independent-basal-autumn-wetland-v1-20261222"
  },
  "m450-grass-summer": {
    "size": 450,
    "environment": "grassland",
    "startSeason": "summer",
    "seed": "R107-independent-basal-summer-grassland-v1-20261222"
  },
  "m450-wetland-winter": {
    "size": 450,
    "environment": "wetland",
    "startSeason": "winter",
    "seed": "R107-independent-basal-winter-wetland-v1-20261222"
  }
};
const [label,dir]=process.argv.slice(2);const k=tags[label];assert(k&&dir);
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const baseline=terrainV1(k.size,k.seed,k.environment,ids);
const world=generateNewWorld(k.size,k.seed,k.environment,ids,k.startSeason);
const {cells,heat,ledger,terrain}=world;
const season=openingSeason(k.startSeason);
const openingTicks=world.openingTicks??0;
assert(season&&openingTicks===season.tick&&openingTicks%9600===0);
assert.equal(terrain.version,k.startSeason==="spring"?1:2);
assert.deepEqual(cells,baseline.cells);
assert.deepEqual(ledger,baseline.ledger);
assert.equal(terrain.simulationSeed,baseline.terrain.simulationSeed);
assert(heat.every((t,i)=>t-baseline.heat[i]===season.heatOffset));
assert(ledger.seeds>0&&ledger.soilWater>0&&ledger.minerals>0);
const h=Buffer.alloc(heat.length*2);heat.forEach((x,i)=>h.writeInt16LE(x,2*i));
const sha=b=>createHash("sha256").update(b).digest("hex");
const meta={label,...k,absoluteDay:openingTicks/9600,openingTicks,heatOffset:season.heatOffset,version:terrain.version,rng:terrain.simulationSeed,W:ledger.soilWater+ledger.liquid,N:ledger.minerals+ledger.seeds,S:ledger.seeds,
  cells:sha(cells),heat:sha(h)};
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"cells.bin"),cells);writeFileSync(join(dir,"heat.bin"),h);
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta, null, 2)+"\n");
console.log("R107_OPENING "+JSON.stringify(meta));
