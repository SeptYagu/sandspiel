import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
const out=process.argv[2];
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const inputs=[
  ["grass300",300,"grassland","spring","R151-fresh-spring-grass-native-index-300"],
  ["wet450",450,"wetland","summer","R151-fresh-summer-wet-native-index-450"],
];
const manifest=[];
for(const [label,size,environment,season,recipe] of inputs){
  const original=generateWorld(size,recipe,environment,ids);
  const world=generateNewWorld(size,recipe,environment,ids,season);
  const phase=openingSeason(season);
  const ticks=world.openingTicks??0;
  assert.equal(ticks,phase.tick);
  assert.deepEqual(world.cells,original.cells);
  assert.deepEqual(world.ledger,original.ledger);
  assert.equal(world.terrain.simulationSeed,original.terrain.simulationSeed);
  assert(world.heat.every((t,i)=>t-original.heat[i]===phase.heatOffset));
  const heat=Buffer.alloc(2*world.heat.length);
  world.heat.forEach((v,i)=>heat.writeInt16LE(v,2*i));
  const sha=x=>createHash("sha256").update(x).digest("hex");
  const m={label,size,environment,season,recipe,ticks,
     rng:world.terrain.simulationSeed,W:world.ledger.soilWater+world.ledger.liquid,
     N:world.ledger.minerals+world.ledger.seeds,S:world.ledger.seeds,
     cells:sha(world.cells),heat:sha(heat)};
  const dir=join(out,label);
  mkdirSync(dir,{recursive:true});
  writeFileSync(join(dir,"cells.bin"),world.cells);
  writeFileSync(join(dir,"heat.bin"),heat);
  writeFileSync(join(dir,"meta.json"),JSON.stringify(m,null,2)+"\n");
  manifest.push(m);
}
writeFileSync(join(out,"manifest.json"),JSON.stringify(manifest,null,2)+"\n");
console.log("R151_OPENING "+JSON.stringify(manifest));
