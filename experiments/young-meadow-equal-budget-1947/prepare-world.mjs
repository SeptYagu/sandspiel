import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateYoungOpening} from "./young-opening.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Plant:11,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const lane=Number(process.argv[2]),arm=process.argv[3],dir=process.argv[4];
assert.ok(Number.isInteger(lane)&&lane>=0&&lane<4&&dir);
assert.ok(["stock","young"].includes(arm));
const [size,environment,season]=[
  [300,"grassland","spring"],[450,"wetland","spring"],
  [300,"wetland","autumn"],[450,"grassland","summer"]
][lane];
const seed="young-meadow-native-heldout-20261221-0"+lane;
const {stock,amended,receipt}=generateYoungOpening(size,seed,environment,season,ids);
assert.ok(receipt.chosen.length>0 && receipt.chosen.length<receipt.allOpening.length);
assert.deepEqual(stock.height,amended.height);
assert.deepEqual(stock.heat,amended.heat);
assert.deepEqual(stock.waterMask,amended.waterMask);
assert.deepEqual(stock.terrain,amended.terrain);
assert.equal(stock.tick,amended.tick);
const sha=(b)=>createHash("sha256").update(b).digest("hex");
const all=receipt.allOpening.map(p=>p.x*size+p.y), actual=new Set(all);
const selected=new Set(receipt.chosen.map(p=>p.x*size+p.y));
const donors=new Set([...selected].map(i=>i+1));
const orig=stock.cells, changed=amended.cells;
const initial={grass:all.length,water:0,mineral:0,liquid:0};
let totalW=0,totalN=0;
const list=(w)=>receipt.allOpening.map(({x,y})=>({x,y,kind:w.cells[(x*size+y)*4]===ids.Plant?"young":"grass"}));
for(let p=0;p<orig.length/4;p++){
  const i=p*4,[s,a,b,c]=orig.subarray(i,i+4), [t,d,e,f]=changed.subarray(i,i+4);
  assert.equal(c,0);assert.equal(f,0);
  if(selected.has(p)){
    assert.deepEqual([s,a,b],[ids.Seed,30,0]);
    assert.deepEqual([t,d,e],[ids.Plant,55,17]);
  }else if(donors.has(p)){
    assert.deepEqual([t,d,e],[ids.Soil,a-1,b-1]);
    assert.equal(s,ids.Soil);assert.ok(d>0&&e>0);
  }else assert.deepEqual([s,a,b],[t,d,e]);
  if(s===ids.Water){initial.water++;initial.liquid++;}
  if(s===ids.Soil){initial.water+=b;initial.mineral+=a;}
  if(s===ids.Seed||s===ids.Plant){
    assert.ok(actual.has(p));
    initial.water+=b&15;initial.mineral+=(b>>>4)+1;
  }
  if(t===ids.Water)totalW++;
  if(t===ids.Soil){totalW+=e;totalN+=d;}
  if(t===ids.Seed||t===ids.Plant){totalW+=e&15;totalN+=(e>>>4)+1;}
}
assert.deepEqual([totalW,totalN],[initial.water,initial.mineral]);
const w=arm==="stock"?stock:amended;
const t=Buffer.alloc(size*size*2);
for(let i=0;i<w.heat.length;i++)t.writeInt16LE(w.heat[i],i*2);
const rows=list(w),young=rows.filter(x=>x.kind==="young").length;
const meta={caseNumber:lane,arm,size,seed,environment,season,start:stock.tick,rngSeed:stock.terrain.simulationSeed,
  cells:sha(w.cells),temperature:sha(t),stock:{...initial,tree:0,seed:rows.length-young,young},list:rows,
  identicalWaterTerrain:true,paidPatch:receipt.chosen,selectedCount:receipt.chosen.length,eligibleCount:receipt.eligible.length,
  lakeColumns:[...stock.waterMask.keys()].filter(x=>stock.waterMask[x]),prototypeId:receipt.profile};
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta,null,2)+"\n");
writeFileSync(join(dir,"cells.bin"),w.cells);
writeFileSync(join(dir,"heat.bin"),t);
console.log("YOUNG_MEADOW_NATIVE_OPENING "+JSON.stringify(meta));
