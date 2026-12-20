import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
const S={Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22};
const n=Number(process.argv[2]), short=process.argv[3], dest=process.argv[4];
const cases={g1:[300,"grassland"],w1:[300,"wetland"],g2:[450,"grassland"],w2:[450,"wetland"]};
assert.ok(Object.hasOwn(cases,short)&&cases[short][0]===n&&dest&&VERSION===1);
const seed=`grass-draining-cap-stock-1150-${n}-${short}`, habitat=cases[short][1];
const base=generateWorld(n,seed,habitat,S);
const h=Buffer.alloc(2*n*n);
for(let i=0;i<base.heat.length;i++)h.writeInt16LE(base.heat[i],i*2);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const stock={cells:hash(base.cells),heat:hash(h),rngSeed:base.terrain.simulationSeed};


const {liquid,soilWater,minerals,seeds}=base.ledger;
const meta={size:n,seed,short,habitat,rngSeed:stock.rngSeed,water:liquid+soilWater,mineral:minerals+seeds,seeds,cells:stock.cells,heat:stock.heat};
mkdirSync(dest,{recursive:true});
writeFileSync(join(dest,"meta.json"),JSON.stringify(meta));
writeFileSync(join(dest,"cells.bin"),base.cells);
writeFileSync(join(dest,"heat.bin"),h);
console.log("GRF_MAP_SETUP",JSON.stringify(meta));
