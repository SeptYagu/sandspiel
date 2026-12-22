import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateWorld as terrainV1} from "../../js/worldgen.mjs";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
const tags={
  "wild300-grass": {
    "size": 300,
    "environment": "grassland",
    "startSeason": "spring",
    "seed": "R108-mite-window-300-grassland-20261222"
  },
  "wild450-wet": {
    "size": 450,
    "environment": "wetland",
    "startSeason": "autumn",
    "seed": "R108-mite-window-450-wetland-20261222"
  },
  "wild300-wet-fresh": {
    "size": 300, "environment": "wetland", "startSeason": "summer",
    "seed": "R110-normal-clutch-north-reeds-300-20261222"
  },
  "wild450-grass-fresh": {
    "size": 450, "environment": "grassland", "startSeason": "spring",
    "seed": "R110-normal-clutch-spring-field-450-20261222"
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
console.log("R110_OPENING "+JSON.stringify(meta));
