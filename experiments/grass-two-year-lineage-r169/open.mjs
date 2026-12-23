import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23};
const cases={
 "g300-s":[300,"grassland","spring","R169-overwinter-g300-vernal-slope"],
 "w450-w":[450,"wetland","winter","R169-overwinter-w450-winter-bank"],
};
const [label,opening,out]=process.argv.slice(2), [n,env,season,seed]=cases[label];
assert(["seeded","bare"].includes(opening));
const get=bare=>generateNewWorld(n,seed,env,ids,season,undefined,bare);
const seeded=get(false), bare=get(true), a=opening==="seeded"?seeded:bare;
assert.deepEqual(a,get(opening==="bare"));
assert.equal(seeded.terrain.simulationSeed,bare.terrain.simulationSeed);
assert.equal(seeded.openingTicks??0,bare.openingTicks);
assert.deepEqual(seeded.heat,bare.heat);assert.deepEqual(seeded.height,bare.height);
assert.deepEqual(seeded.waterMask,bare.waterMask);
assert(seeded.ledger.seeds>0&&bare.ledger.seeds===0);
assert.deepEqual({...seeded.ledger,seeds:0},bare.ledger);
const stripped=seeded.cells.slice();
let removed=0;
for(let i=0;i<stripped.length;i+=4){
 if(stripped[i]!==ids.Seed)continue;
 assert.equal(stripped[i+2],0);stripped.fill(0,i,i+4);removed++;
}
assert.equal(removed,seeded.ledger.seeds);
assert.deepEqual(stripped,bare.cells);
const {cells,heat}=a;
const hn=Buffer.alloc(heat.length*2);heat.forEach((v,i)=>hn.writeInt16LE(v,2*i));
const sha=b=>createHash("sha256").update(b).digest("hex");
let W=0,N=0,Seed=0,Water=0;
for(let i=0;i<cells.length;i+=4) {
 const c=cells[i];assert(Object.values(ids).includes(c)&&c!==ids.Organic);
 if(c===ids.Water) {Water++;W++;}
 if(c===ids.Soil) {W+=cells[i+2];N+=cells[i+1];}
 if(c===ids.Seed) {assert.equal(cells[i+2],0);N++;Seed++;}
}
assert.deepEqual([W-Water,N-Seed,Seed,Water],[a.ledger.soilWater,a.ledger.minerals,a.ledger.seeds,a.ledger.liquid]);
const meta={label,opening,n,env,season,seed,openingTick:a.openingTicks??0,evolution:a.terrain.simulationSeed,removedSeedMinerals:removed,seedlessGroundSHA:sha(stripped),
 ShaCells:sha(cells),ShaHeat:sha(hn),W,N,Seed,Water};
mkdirSync(out,{recursive:true});writeFileSync(join(out,"cells.bin"),cells);writeFileSync(join(out,"heat.bin"),hn);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
