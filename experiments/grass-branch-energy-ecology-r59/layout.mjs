import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
const S={Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22};
const n=Number(process.argv[2]), short=process.argv[3], dest=process.argv[4];
const cases={"h1":"world02-closed-shelves-holdout-01","h2":"world02-closed-shelves-holdout-02",
             "f1":"world02-fertile-fresh-01","f2":"world02-fertile-fresh-02"};
const fresh=short==="n2"||short==="n3"||short==="n4"||short==="n5"||short==="n6"||short==="n7"||short==="n8"||short==="n9"||short==="n10"||short==="n11"||short==="n12"||short==="n13"||short==="n14"||short==="n15"||short==="n16"||short==="n17"||short==="n18"||short==="n19";
assert.ok([300,450].includes(n)&&(Object.hasOwn(cases,short)||fresh)&&dest&&VERSION===1);
const seed=short==="n2"?`grass-support-opening-stock-20261220-${n}-n2`:
  short==="n19"? (n===300?"R59-300-summer-grassland-branch-energy-v1":"R59-450-spring-wetland-branch-energy-v1"):
  short==="n18"? (n===300?"R58-300-spring-grassland-reserve-v1":"R58-450-autumn-wetland-reserve-v1"):
  short==="n17"? (n===300?"R57-300-summer-grassland-paid-vent-v1":"R57-450-spring-wetland-paid-vent-v1"):
  short==="n16"? (n===300?"R56-300-spring-grassland-canopy-v1":"R56-450-autumn-wetland-canopy-v1"):
  short==="n15"? (n===300?"R55-300-autumn-wetland-basal-v1":"R55-450-summer-grassland-basal-v1"):
  short==="n14"? (n===300?"R54-300-summer-grassland-expiry-v1":"R54-450-spring-wetland-expiry-v1"):
  short==="n13"? (n===300?"R53-300-spring-wetland-ready-soil-v1":"R53-450-autumn-grassland-ready-soil-v1"):
  short==="n12"? (n===300?"R52-300-spring-wetland-wind-v1":"R52-450-summer-grassland-wind-v1"):
  short==="n11"? (n===300?"R51-300-summer-grassland-side-v1":"R51-450-autumn-wetland-side-v1"):
  short==="n10"? (n===300?"Sandspiel meadow root to seed 300 early spring":"Sandspiel tan sedge pond 450 mid summer"):
  short==="n9"?`mature-root-soil-20261221-${n}-fresh-n9`:
  short==="n8"?`deep-root-soil-20261221-${n}-holdout-n8`:
  short==="n7"?`atomic-grass-pavement-20261220-${n}-n7`:
  short==="n6"?`paid-propagule-closed-soil-20261220-${n}-n6`:
  short==="n5"?`terminal-phase-wet-20261220-${n}-n5`:
  fresh?`seedwater-20261220-${n}-${short}`:cases[short];
const habitat=(short==="n19"&&n===450)||(short==="n18"&&n===450)||(short==="n17"&&n===450)||(short==="n16"&&n===450)||(["n9","n10","n11"].includes(short)&&n===450)||(["n12","n13"].includes(short)&&n===300)||(short==="n15"&&n===300)||(short==="n14"&&n===450)||(short==="n8"&&n===300)||short==="n2"||short==="n4"||short==="n5"||(short==="n7"&&n===450)?"wetland":"grassland";
const startDay=short==="n19"?(n===300?10:0):short==="n18"?(n===300?0:20):short==="n17"?(n===300?10:0):short==="n16"?(n===300?0:20):short==="n15"?(n===300?20:10):short==="n14"?(n===300?10:0):short==="n13"?(n===300?0:20):short==="n12"?(n===300?0:10):short==="n11"?(n===300?10:20):short==="n10"?(n===300?0:10):short==="n9"?(n===300?0:20):short==="n8"?(n===300?20:10):short==="n3"?20:(short==="n4"||short==="n5"||short==="n6"||short==="n7")?10:0;
const base=generateWorld(n,seed,habitat,S);
const stock=fresh?null:JSON.parse(readFileSync(new URL("./archived-meadow.json",import.meta.url))).rows[n+":"+seed];
const h=Buffer.alloc(2*n*n);
for(let i=0;i<base.heat.length;i++)h.writeInt16LE(base.heat[i],i*2);
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
if(stock){
  assert.equal(hash(base.cells),stock.cells);
  assert.equal(hash(h),stock.heat);
  assert.equal(base.terrain.simulationSeed,stock.rngSeed);
}
const {liquid,soilWater,minerals,seeds}=base.ledger;
const meta={size:n,seed,short,habitat,fresh,startDay,rngSeed:base.terrain.simulationSeed,water:liquid+soilWater,mineral:minerals+seeds,seeds,cells:hash(base.cells),heat:hash(h)};
mkdirSync(dest,{recursive:true});
writeFileSync(join(dest,"meta.json"),JSON.stringify(meta));
writeFileSync(join(dest,"cells.bin"),base.cells);
writeFileSync(join(dest,"heat.bin"),h);
console.log("GRF_MAP_SETUP",JSON.stringify(meta));
