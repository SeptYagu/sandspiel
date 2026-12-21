import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
import {OPENING_SEASONS} from "../../js/opening-season.mjs";
const [which,dest]=process.argv.slice(2);
const cases=JSON.parse(readFileSync(new URL("./cases.json",import.meta.url)));
const c=cases.find(x=>x.case===which);
assert.equal(VERSION,1);assert.ok(c&&dest);
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const b=generateWorld(c.size,c.seed,c.habitat,ids);
const season=OPENING_SEASONS[c.season];assert.equal(season.heatOffset,0);
const temp=Buffer.alloc(2*b.heat.length);
b.heat.forEach((x,i)=>temp.writeInt16LE(x,2*i));
const sha=x=>createHash("sha256").update(x).digest("hex");
if(c.archive){
   assert.equal(sha(b.cells),c.archive.cells);assert.equal(sha(temp),c.archive.heat);
   assert.equal(b.terrain.simulationSeed,c.archive.rngSeed);
}
const l=b.ledger;
const m={...c,start:season.tick,cells:sha(b.cells),heat:sha(temp),rng:b.terrain.simulationSeed,
   water:l.liquid+l.soilWater,mineral:l.minerals+l.seeds,seeds:l.seeds,
   totalSurfaceLiquid:l.liquid,soilWater:l.soilWater,terrainMineral:l.minerals};
mkdirSync(dest,{recursive:true});
writeFileSync(join(dest,"cells.bin"),b.cells);writeFileSync(join(dest,"heat.bin"),temp);
writeFileSync(join(dest,"meta.json"),JSON.stringify(m)+"\n");
