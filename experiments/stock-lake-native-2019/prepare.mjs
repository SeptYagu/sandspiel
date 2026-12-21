import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
const sha=b=>createHash("sha256").update(b).digest("hex");
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const [arm,dir]=process.argv.slice(2),land=JSON.parse(readFileSync(new URL("./reference.json",import.meta.url))).priorGeometry.witness;
assert.equal(land.classification,"OPENS_DISTINCT_NATIVE_LAKE_FOLLOWUP_REQUIRED");
assert.ok(["shallows","lake"].includes(arm)&&dir);
const g=arm==="shallows"?land.old:land.proposed, n=450;
const w=generateWorld(n,g.seed,"wetland",ids);
const b=w.cells, temp=Buffer.alloc(2*w.heat.length);
w.heat.forEach((x,i)=>temp.writeInt16LE(x,2*i));
assert.equal(sha(b),g.cells);assert.equal(sha(temp),g.heat);
assert.deepEqual(w.ledger,g.ledger);assert.deepEqual(w.terrain,g.terrain);
const x0=Math.max(0,g.lakespan[0]-2), x1=Math.min(n-1,g.lakespan[1]+2);
const y0=Math.max(0,g.yspan[0]-4), y1=Math.min(n-1,g.yspan[1]+4);
const list=[];
for(let i=0;i<n*n;i++)if(b[4*i]===ids.Seed)list.push({x:Math.floor(i/n),y:i%n,kind:"grass"});
assert.equal(list.length,g.ledger.seeds);
const meta={caseNumber:arm==="shallows"?0:1,arm,size:n,seed:g.seed,environment:"wetland",season:"spring",start:0,rngSeed:w.terrain.simulationSeed,
  cells:g.cells,temperature:g.heat,stock:{water:w.ledger.liquid+w.ledger.soilWater,mineral:w.ledger.minerals+w.ledger.seeds,
    soilWater:w.ledger.soilWater,soilMineral:w.ledger.minerals,liquid:w.ledger.liquid,grass:w.ledger.seeds,tree:0},
  list,lakeColumns:[...w.waterMask.keys()].filter(x=>w.waterMask[x]),
  initialConnected:{largest:g.dominantComponent},frozenBasin:[x0,x1,y0,y1]};
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"cells.bin"),b);
writeFileSync(join(dir,"heat.bin"),temp);
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta,null,2)+"\n");
console.log("LAKE_STOCK_LAYOUT "+JSON.stringify(meta));
