// Permanent MAP-01 checks. Day-4/day-12 ecology is in the separately
// archived full CI panel, not repeated in the release runner.
import assert from "node:assert/strict";
import {generateFromRecipe,generateNewWorld} from "../js/worldgen-recipe.mjs";
import {formatBackup,parseBackup} from "../js/world-backup.mjs";
import {seeds,species} from "./map00-measure.mjs";
const S={...species,Organic:23,TreeSeed:25,Fungus:18};
function supported(world,size,x){
  const {cells,heat,height}=world;
  const j=x*size+height[x],id=cells[4*j],ra=cells[4*j+1],rb=cells[4*j+2],air=j-1;
  if(!(heat[j]>0 && heat[air]>=3 && heat[air]<=42))return false;
  return (id===S.Soil&&ra>0&&rb>0)||(id===S.Organic&&(ra&15)>0&&(ra>>4)>0);
}
function inspect(w,size,meadow){
  const G={liquid:0,soilWater:0,minerals:0,organicCells:0,organicWater:0,organicMinerals:0,biologicalWater:0,biologicalMinerals:0,seeds:0,treeSeeds:0,fungi:0};
  const first=w.waterMask.indexOf(1),last=w.waterMask.lastIndexOf(1);
  assert.ok(first>0&&last<size-1);let level=null;
  const surface={dryCells:0,water:0,minerals:0,seededCells:0,seedWater:0,seedMinerals:0,litterCells:0,outerSeededPatches:0};
  const upland=[false,false];
  const banks=Array.from({length:2},()=>({suitable:0,seeds:0,seededBedTouchesLiquid:0,seedTouchesLiquid:0}));
  for(let x=0;x<size;x++){
    let top=-1,wet=false;const d=x<first?(first-1-x):x>last?(x-last-1):-1;
    for(let y=0;y<size;y++){
      const i=4*(x*size+y),id=w.cells[i],a=w.cells[i+1],b=w.cells[i+2];
      if([S.Soil,S.Stone,S.Wall,S.Organic].includes(id)&&top<0)top=y;
      if(id===S.Water){if(!wet){level??=y;assert.equal(level,y);}wet=true;G.liquid++;}
      if(id===S.Soil){G.soilWater+=b;G.minerals+=a;}
      if(id===S.Organic){G.organicCells++;G.organicWater+=a&15;G.organicMinerals+=a>>4;}
      if([S.TreeSeed,S.Fungus,S.Seed].includes(id)){
        G.biologicalWater+=b&15;G.biologicalMinerals+=1+(b>>4);
        const key=id===S.Seed?"seeds":id===S.Fungus?"fungi":"treeSeeds";G[key]++;
        assert.equal(y,w.height[x]-1);
        if(meadow){assert.ok(supported(w,size,x));if(id===S.Fungus)assert.equal(w.cells[i+4],S.Organic);}
      }
    }
    assert.equal(top,w.height[x]);assert.equal(wet,!!w.waterMask[x]);
    if(d>=0&&supported(w,size,x)&&[0,S.Seed].includes(w.cells[4*(x*size+top-1)])){
      const surf=4*(x*size+top),id=w.cells[surf],a=w.cells[surf+1],b=w.cells[surf+2];
      const ww=id===S.Organic?a&15:b,nn=id===S.Organic?a>>4:a;
      surface.dryCells++;surface.water+=ww;surface.minerals+=nn;surface.litterCells+=Number(id===S.Organic);
      if(w.cells[surf-4]===S.Seed){
        surface.seededCells++;surface.seedWater+=ww;surface.seedMinerals+=nn;
        if(d>=Math.round(.060*size)&&id===S.Organic&&ww>=5&&nn>=7)upland[x<first?0:1]=true;
      }
    }
    if(d>=0&&d<Math.round(.060*size)&&supported(w,size,x)){
      const o=banks[x<first?0:1],cover=w.cells[4*(x*size+top-1)];
      if(cover===0||cover===S.Seed)o.suitable++;
      if(cover===S.Seed){
        o.seeds++;
        const liquidAt=y=>[x-1,x+1].some(nx=>nx>=0 && nx<size && w.cells[4*(nx*size+y)]===S.Water);
        if(liquidAt(top))o.seededBedTouchesLiquid++;
        if(liquidAt(top-1))o.seedTouchesLiquid++;
      }
    }
  }
  if(meadow){
    assert.deepEqual(w.ledger,G);
    assert.ok(banks.every(o=>o.seeds>=2&&o.seededBedTouchesLiquid>=1&&o.suitable>=Math.ceil(.04*size)));
    assert.ok(G.organicCells>0&&G.treeSeeds>0&&G.fungi>0);
    assert.ok((last-first+1)/size>=.15&&(last-first+1)/size<=.29);
    assert.ok(w.height[first-1]<=level&&w.height[last+1]<=level);
    assert.ok(w.height.every((h,i)=>i===0||Math.abs(h-w.height[i-1])<=1));
  }else for(const [k,v] of Object.entries(w.ledger))assert.equal(G[k],v);
  surface.outerSeededPatches=upland.filter(Boolean).length;
  return {ledger:G,banks,surface,waterline:level,waterStart:first,waterEnd:last,wetWidth:(last-first+1)/size};
}
const totalWater=g=>g.liquid+g.soilWater+g.organicWater+g.biologicalWater;
const totalMinerals=g=>g.minerals+g.organicMinerals+g.biologicalMinerals;
let count=0;
for(const size of [300,450])for(const suite of ["baseline","holdout"])for(const seed of seeds(suite)){
  try{
    const classic=generateNewWorld(size,seed,"grassland",S);
    const meadow=generateNewWorld(size,seed,"wet-bank-meadow",S);
    assert.equal(classic.terrain.version,1);
    assert.deepEqual(meadow.terrain,{version:2,environment:"grassland",variant:"wet-bank-meadow",
      seed,simulationSeed:classic.terrain.simulationSeed});
    const old=inspect(classic,size,false), current=inspect(meadow,size,true);
    for(const metric of [totalWater,totalMinerals])
      assert.ok(metric(current.ledger)>=metric(old.ledger),"finite bulk resource below classic");
    for(const metric of ["water","minerals","seedWater","seedMinerals"])
      assert.ok(current.surface[metric]>=old.surface[metric],"surface resource below classic: "+metric);
    assert.equal(current.surface.outerSeededPatches,2);
    const snapshot={format:5};
    const meta=parseBackup(formatBackup("test",snapshot,meadow.terrain)).terrain;
    assert.deepEqual(meta,meadow.terrain);
    assert.deepEqual(generateFromRecipe(size,meta,S),meadow);
    count++;
  }catch(cause){throw new Error("MAP01 "+[size,suite,seed].join("/"),{cause});}
}
const unknown={version:2,environment:"grassland",variant:"unsupported",seed:"test",simulationSeed:0};
assert.equal(parseBackup(formatBackup("test",{format:5},unknown)).terrain,null);
assert.throws(()=>generateFromRecipe(300,unknown,S),/version or variant/);
assert.throws(()=>generateFromRecipe(300,{...unknown,variant:"wet-bank-meadow",simulationSeed:-1},S),/simulation seed/);
assert.equal(count,48);
console.log("MAP01 48 deterministic optional maps and backups: 2 seeded water-contact banks, 2 finite-stock uplands, accessible budgets versus classic.");
