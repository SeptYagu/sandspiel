import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
import {generateWoodedRidge} from "./ridge.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const number=Number(process.argv[2]),arm=process.argv[3],dir=process.argv[4];
assert.ok(Number.isInteger(number)&&number>=0&&number<4&&dir);
assert.ok(["legacy","ridge","legacyMatched","ridgeMatched"].includes(arm));
const size=number%2===0?300:450;
const seed="wooded-ridge-heldout-20261221-0"+number;
const season=number<2?"spring":"summer";
const shift=openingSeason(season);
const legacy=generateWorld(size,seed,"mountain",ids);
const ridge=generateWoodedRidge(size,seed,ids);
const rawRidge=generateWoodedRidge(size,seed,ids,{opening:false});
const at=(x,y)=>(x*size+y)*4;
const sha=(b)=>createHash("sha256").update(b).digest("hex");
assert.equal(legacy.terrain.simulationSeed,ridge.terrain.simulationSeed);
const candidate=arm.startsWith("ridge");
const matched=arm.endsWith("Matched");
const w=candidate?(matched?rawRidge:ridge):legacy;
assert.equal(w.cells.length,4*size*size);
const common=[];
if(matched) {
  for(let x=0;x<size;x++) {
    const i=at(x,legacy.height[x]-1);
    if(legacy.cells[i]===ids.Seed)legacy.cells.fill(0,i,i+4);
  }
  // Prefer common pocket mouths; any second-pass shared support is a
  // preregistered geometry-only control, never selected from a grown result.
  const seen=new Set();
  const legal=x=>{
    if(legacy.waterMask[x]||seen.has(x-1)||seen.has(x)||seen.has(x+1))return false;
    const ok=world=>{
      const y=world.height[x], j=at(x,y), b=at(x,y-1);
      return world.cells[j]===ids.Soil&&world.cells[j+1]>=2&&world.cells[j+2]>0&&world.cells[b]===ids.Empty;
    };
    return ok(legacy)&&ok(rawRidge);
  };
  const order=["grass","litter","tree","grass","tree"];
  function pick(x,scope){
    if(!legal(x))return;
    const kind=order[common.length%order.length];
    common.push({x,kind,scope,legacyY:legacy.height[x]-1,ridgeY:ridge.height[x]-1});
    seen.add(x);
  }
  for(const p of ridge.pockets){
    const prior=common.length;
    for(let x=p.left+1;x<p.right&&common.length-prior<10;x++)pick(x,"pocket");
  }
  for(let x=Math.ceil(size*.16);x<Math.floor(size*.84)&&common.length<10;x++)pick(x,"sharedSlope");
  // Fail before any native world if matched opening treatment is infeasible.
  assert.ok(common.filter(r=>r.kind==="grass").length>=4,"insufficient shared seed support");
  assert.ok(common.filter(r=>r.kind==="tree").length>=3,"insufficient shared tree seed support");
  assert.ok(common.filter(r=>r.kind==="litter").length>=2,"insufficient shared litter support");
  for(const item of common) {
    const b=at(item.x,candidate?item.ridgeY:item.legacyY);
    const initial=item.kind==="grass"?[ids.Seed,30,0,0]:
                  item.kind==="tree"?[ids.TreeSeed,30,0,0]:[ids.Organic,0x62,0,0];
    assert.equal(w.cells[b],ids.Empty);
    w.cells.set(initial,b);
  }
}
const stock={water:0,mineral:0,soilWater:0,soilMineral:0,litterWater:0,litterMineral:0,liquid:0,grass:0,tree:0,litter:0};
const list=[];
for(let x=0;x<size;x++)for(let y=0;y<size;y++){
  const i=at(x,y),[s,a,b,clock]=w.cells.subarray(i,i+4);
  assert.equal(clock,0);
  if(s===ids.Water)stock.liquid++;
  if(s===ids.Soil){stock.soilMineral+=a;stock.soilWater+=b;}
  if(s===ids.Organic){stock.litterWater+=a&15;stock.litterMineral+=a>>>4;stock.litter++;}
  if(s===ids.Seed||s===ids.TreeSeed){
    const k=s===ids.Seed?"grass":"tree";
    stock[k]++;assert.equal(y,w.height[x]-1);assert.equal(w.cells[at(x,y+1)],ids.Soil);
    assert.ok(w.cells[at(x,y+1)+1]>0&&w.cells[at(x,y+1)+2]>0);
    list.push({x,y,kind:k});
  }
}
stock.water=stock.liquid+stock.soilWater+stock.litterWater;
stock.mineral=stock.soilMineral+stock.litterMineral+stock.grass+stock.tree;
if(candidate){assert.equal(stock.liquid,0);if(!matched){assert.equal(stock.water,ridge.ledger.water);assert.equal(stock.mineral,ridge.ledger.mineral);}}
if(matched){assert.equal(list.length,common.filter(k=>k.kind!=="litter").length);}
const t=Buffer.alloc(w.heat.length*2);
for(let j=0;j<w.heat.length;j++)t.writeInt16LE(w.heat[j]+shift.heatOffset,2*j);
const meta={caseNumber:number,arm,size,seed,season,start:shift.tick,rngSeed:legacy.terrain.simulationSeed,
  cells:sha(w.cells),temperature:sha(t),stock,list,common,candidate,matched};
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta,null,2)+"\n");
writeFileSync(join(dir,"cells.bin"),w.cells);
writeFileSync(join(dir,"heat.bin"),t);
console.log("RIDGE_NATIVE_OPENING "+JSON.stringify(meta));
