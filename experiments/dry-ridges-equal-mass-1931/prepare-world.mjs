import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
import {makeDryRidges} from "./dry-ridges.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const number=Number(process.argv[2]),arm=process.argv[3],dir=process.argv[4];
assert.ok(Number.isInteger(number)&&number>=0&&number<4&&dir);
assert.ok(["stock","profile"].includes(arm));
const [size,environment,season]=[
  [300,"grassland","spring"],[450,"wetland","spring"],
  [300,"wetland","autumn"],[450,"grassland","summer"]
][number];
const seed="dry-ridges-native-heldout-20261221-0"+number;
const shift=openingSeason(season);
const stock=generateWorld(size,seed,environment,ids);
const profile=makeDryRidges(size,seed,environment,ids);
const at=(x,y)=>(x*size+y)*4;
const sha=(b)=>createHash("sha256").update(b).digest("hex");
assert.deepEqual(stock.terrain,profile.terrain);
assert.deepEqual(stock.heat,profile.heat);
assert.deepEqual(stock.waterMask,profile.waterMask);
assert.deepEqual(stock.ledger,profile.ledger);
const digestHeight=(values)=>{
  const buf=Buffer.alloc(size*2);
  for(let x=0;x<size;x++)buf.writeInt16LE(values[x],x*2);
  return sha(buf);
};
function describe(w){
  const pop=new Map();
  const set={water:0,mineral:0,soilWater:0,soilMineral:0,liquid:0,grass:0,tree:0};
  const list=[], waterSites=[];
  const slab=[];
  for(let x=0;x<size;x++){
    const speciesY=(y)=>w.cells[at(x,y)];
    const y0=w.height[x];
    let y1=y0;
    while(y1<size-1&&[ids.Soil,ids.Sand].includes(speciesY(y1)))y1++;
    slab.push(sha(w.cells.subarray(at(x,y0),at(x,y1))));
    for(let y=0;y<size;y++){
      const i=at(x,y),[s,a,b,clock]=w.cells.subarray(i,i+4);
      assert.equal(clock,0);
      const key=(s+(a<<8)+(b<<16)).toString();
      pop.set(key,(pop.get(key)??0)+1);
      if(s===ids.Water){set.liquid++;waterSites.push(i);}
      if(s===ids.Soil){set.soilMineral+=a;set.soilWater+=b;}
      if(s===ids.Seed){
        set.grass++;
        assert.equal(y,w.height[x]-1);
        assert.equal(w.cells[at(x,y+1)],ids.Soil);
        assert.ok(w.cells[at(x,y+1)+1]>0&&w.cells[at(x,y+1)+2]>0);
        assert.deepEqual([a,b],[30,0]);
        list.push({x,y,kind:"grass"});
      }
    }
    assert.equal(speciesY(size-1),ids.Wall);
  }
  set.water=set.liquid+set.soilWater;
  set.mineral=set.soilMineral+set.grass;
  assert.equal(set.water,w.ledger.liquid+w.ledger.soilWater);
  assert.equal(set.mineral,w.ledger.minerals+w.ledger.seeds);
  return {set,pop:[...pop].sort((a,b)=>Number(a[0])-Number(b[0])),list,waterSites,slab};
}
const a=describe(stock),b=describe(profile);
assert.deepEqual(a.set,b.set);
assert.deepEqual(a.pop,b.pop);
assert.deepEqual(a.waterSites,b.waterSites);
assert.deepEqual(a.slab,b.slab,"real individual dry soil column bytes were redistributed");
assert.deepEqual(a.list.map(v=>v.x),b.list.map(v=>v.x));
assert.ok(a.set.grass>0,"ordinary non-desert case must have actual grass seeds");
const {delta,lock,moved,max,excursion,up,down,buffer}=profile._experiment;
for(let x=0;x<size;x++){
  if(lock[x]){
    const i=at(x,0);const j=i+4*size;
    assert.deepEqual(stock.cells.subarray(i,j),profile.cells.subarray(i,j));
  }
}
assert.ok(moved>=size*.25 && max>=(size===300?4:6) && excursion>=size*.5);
assert.equal(up,down);
const f=arm==="stock"?stock:profile;
const c=arm==="stock"?a:b;
const t=Buffer.alloc(f.heat.length*2);
for(let j=0;j<f.heat.length;j++)t.writeInt16LE(f.heat[j]+shift.heatOffset,2*j);
const meta={caseNumber:number,arm,size,seed,environment,season,start:shift.tick,rngSeed:stock.terrain.simulationSeed,
  cells:sha(f.cells),temperature:sha(t),stock:c.set,list:c.list,columnSoil:sha(Buffer.from(JSON.stringify(c.slab))),
  materials:sha(Buffer.from(JSON.stringify(c.pop))),liquidFootprint:sha(Buffer.from(JSON.stringify(c.waterSites))),
  intactShoreWater:true,lakeColumns:[...stock.waterMask.keys()].filter(x=>stock.waterMask[x]),profile:{name:"dry-ridges-1",beforeHeight:digestHeight(stock.height),afterHeight:digestHeight(profile.height),moved,max,excursion,up,down,buffer}};
assert.notEqual(meta.profile.beforeHeight,meta.profile.afterHeight);
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,"meta.json"),JSON.stringify(meta,null,2)+"\n");
writeFileSync(join(dir,"cells.bin"),f.cells);
writeFileSync(join(dir,"heat.bin"),t);
console.log("DRY_RIDGES_NATIVE_OPENING "+JSON.stringify(meta));
