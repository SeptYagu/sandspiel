import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";

const rows=[
 ["predator-prey-v283-300-spring-grassland-0","grassland",0,300],
 ["predator-prey-v283-450-summer-wetland-1","wetland",10,450],
 ["predator-prey-v283-300-autumn-wetland-2","wetland",20,300],
 ["predator-prey-v283-450-spring-grassland-3","grassland",0,450]
];
const i=Number(process.argv[2])-6;
assert.ok(Number.isInteger(i)&&i>=0&&i<rows.length&&process.argv[3]&&VERSION===1);
const [seed,habitat,startDay,size]=rows[i];
const {cells,heat,ledger,terrain}=generateWorld(size,seed,habitat,{Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22});
const tt=Buffer.alloc(2*size*size);
for(let i=0;i<heat.length;i++)tt.writeInt16LE(heat[i],2*i);
const digest=(b)=>createHash("sha256").update(b).digest("hex");
const meta={size,seed,habitat,startDay,water:ledger.liquid+ledger.soilWater,mineral:ledger.minerals+ledger.seeds,
 seeds:ledger.seeds,rngSeed:terrain.simulationSeed,cells:digest(cells),heat:digest(tt),kind:"freshNativeWorldgenV1"};
const dir=process.argv[3];
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta));
writeFileSync(join(dir,"cells.bin"),cells);
writeFileSync(join(dir,"heat.bin"),tt);
console.log("COLONY_SWEEP_MAP "+JSON.stringify(meta));
