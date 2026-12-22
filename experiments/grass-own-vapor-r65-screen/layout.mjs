import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
const S={Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22};
const size=Number(process.argv[2]),short=process.argv[3],dest=process.argv[4];
const cases = {"300-n20": ["R61-300-summer-grassland-paid-root-v1", "grassland", 10],
  "450-n20": ["R61-450-autumn-wetland-paid-root-v1", "wetland", 20],
  "300-n65": ["R65-own-vapour-300-fresh-autumn-meadow-v1", "wetland", 20],
  "450-n65": ["R65-own-vapour-450-fresh-spring-meadow-v1", "grassland", 0]};
const key=size+"-"+short;
assert.ok(Object.hasOwn(cases,key)&&dest&&VERSION===1);
const [seed,habitat,startDay]=cases[key],base=generateWorld(size,seed,habitat,S);
const heat=Buffer.alloc(2*size*size);
for(let i=0;i<base.heat.length;i++)heat.writeInt16LE(base.heat[i],i*2);
const h=x=>createHash("sha256").update(x).digest("hex");
const {liquid,soilWater,minerals,seeds}=base.ledger;
const meta={size,seed,short,habitat,fresh:true,startDay,rngSeed:base.terrain.simulationSeed,
  water:liquid+soilWater,mineral:minerals+seeds,seeds,cells:h(base.cells),heat:h(heat)};
mkdirSync(dest,{recursive:true});
writeFileSync(join(dest,"meta.json"),JSON.stringify(meta));
writeFileSync(join(dest,"cells.bin"),base.cells);
writeFileSync(join(dest,"heat.bin"),heat);
console.log("GRF_MAP_SETUP",JSON.stringify(meta));
