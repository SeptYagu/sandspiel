import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
const S={Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22};
const n=Number(process.argv[2]), short=process.argv[3], dest=process.argv[4];
const cases={"h1":"world02-closed-shelves-holdout-01","h2":"world02-closed-shelves-holdout-02",
             "f1":"world02-fertile-fresh-01","x2":`grass-paid-leaf-quarter-1034-holdout-${n}`};
assert.ok([300,450].includes(n)&&Object.hasOwn(cases,short)&&dest&&VERSION===1);
const seed=cases[short];
const base=generateWorld(n,seed,"grassland",S);
const archived=JSON.parse(readFileSync(new URL("./archived-meadow.json",import.meta.url))).rows[n+":"+seed];
const h=Buffer.alloc(2*n*n);
for(let i=0;i<base.heat.length;i++)h.writeInt16LE(base.heat[i],i*2);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const stock={cells:hash(base.cells),heat:hash(h),rngSeed:base.terrain.simulationSeed};
if(short!=="x2") assert.deepEqual(archived&&[archived.cells,archived.heat,archived.rngSeed],[stock.cells,stock.heat,stock.rngSeed]);

const {liquid,soilWater,minerals,seeds}=base.ledger;
const meta={size:n,seed,short,rngSeed:stock.rngSeed,water:liquid+soilWater,mineral:minerals+seeds,seeds,cells:stock.cells,heat:stock.heat};
mkdirSync(dest,{recursive:true});
writeFileSync(join(dest,"meta.json"),JSON.stringify(meta));
writeFileSync(join(dest,"cells.bin"),base.cells);
writeFileSync(join(dest,"heat.bin"),h);
console.log("GRF_MAP_SETUP",JSON.stringify(meta));
