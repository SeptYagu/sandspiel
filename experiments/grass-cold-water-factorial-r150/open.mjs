import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23};
const cases={
 "g300-s":[300,"grassland","spring","R150-soil-water-cold-factorial-independent-grassland-spring-300"],
 "w300-u":[300,"wetland","summer","R150-soil-water-cold-factorial-independent-wetland-summer-300"],
 "g450-a":[450,"grassland","autumn","R150-soil-water-cold-factorial-independent-grassland-autumn-450"],
 "w450-w":[450,"wetland","winter","R150-soil-water-cold-factorial-independent-wetland-winter-450"],
};
const [label,out]=process.argv.slice(2), [n,env,season,seed]=cases[label];
const get=()=>generateNewWorld(n,seed,env,ids,season);
const a=get();assert.deepEqual(a,get());assert(a.ledger.seeds>0&&a.ledger.liquid>0);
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
const meta={label,n,env,season,seed,openingTick:a.openingTicks??0,evolution:a.terrain.simulationSeed,
 ShaCells:sha(cells),ShaHeat:sha(hn),W,N,Seed,Water};
mkdirSync(out,{recursive:true});writeFileSync(join(out,"cells.bin"),cells);writeFileSync(join(out,"heat.bin"),hn);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
