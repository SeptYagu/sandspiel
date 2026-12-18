// Seed text and evolution seed are matched across arms. Placement is NOT a
// new public recipe: it moves intact v1 seeds to the banks, changes no budget.
import assert from "node:assert/strict";
import {writeFileSync,mkdirSync} from "node:fs";
import {join} from "node:path";
import {generateFromRecipe,generateNewWorld} from "../js/worldgen-recipe.mjs";
import {generateWetMeadow} from "../js/worldgen-wet-meadow.mjs";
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
function control(v,size){
  const w={...v,cells:v.cells.slice()},src=[],dst=[];
  const first=w.waterMask.indexOf(1),last=w.waterMask.lastIndexOf(1);
  for(let x=0;x<size;x++){
    const i=(x*size+w.height[x]-1)*4;
    if(w.cells[i]===S.Seed){src.push(w.cells.slice(i,i+4));w.cells.fill(0,i,i+4);}
  }
  // Spread seeds between both accessible banks, then fill remaining terrain.
  for(let d=0;d<size;d++)for(const x of [first-1-d,last+1+d]){
    if(x<0||x>=size||!supported(w,size,x))continue;
    const i=(x*size+w.height[x]-1)*4;if(w.cells[i]===0)dst.push(i);
  }
  assert.ok(dst.length>=src.length);
  for(let j=0;j<src.length;j++)w.cells.set(src[j],dst[j]);
  for(let i=0;i<w.cells.length;i+=4)if(w.cells[i]!==S.Seed&&v.cells[i]!==S.Seed)for(let j=i;j<i+4;j++)assert.equal(w.cells[j],v.cells[j]);
  return w;
}
function getArms(size,seed){
  const base=generateNewWorld(size,seed,"grassland",S);
  const wet=generateNewWorld(size,seed,"wet-bank-meadow",S);
  assert.equal(wet.terrain.simulationSeed,base.terrain.simulationSeed);
  const prior=generateWetMeadow(size,seed,S);
  return {v1:base,placement:control(base,size),meadow:prior,rich:wet};
}
const phase=process.argv[2]||"structure";
if(phase==="fixture"){
  const [sz,seed,arm,out]=process.argv.slice(3);const size=Number(sz),w=getArms(size,seed)[arm];
  mkdirSync(out,{recursive:true});const obs=inspect(w,size,arm==="meadow"||arm==="rich");
  writeFileSync(join(out,"cells.bin"),w.cells);
  const h=Buffer.alloc(w.heat.length*2);w.heat.forEach((t,i)=>h.writeInt16LE(t,i*2));writeFileSync(join(out,"heat.bin"),h);
  writeFileSync(join(out,"meta.json"),JSON.stringify({size,seed,arm,simulationSeed:w.terrain.simulationSeed,ledger:obs.ledger}));
}else{
  let failed=0;
  for(const size of [300,450])for(const suite of ["baseline","holdout"])for(const seed of seeds(suite))try{
    const {v1,placement,meadow,rich}=getArms(size,seed);
    const measures=[inspect(v1,size,false),inspect(placement,size,false),inspect(meadow,size,true),inspect(rich,size,true)];
    assert.deepEqual(rich.height,meadow.height);assert.deepEqual(rich.heat,meadow.heat);assert.deepEqual(rich.waterMask,meadow.waterMask);
    for(let i=0;i<rich.cells.length;i+=4)if(![S.Soil,S.Organic].includes(meadow.cells[i]))
      for(let k=i;k<i+4;k++)assert.equal(rich.cells[k],meadow.cells[k]); // every living thing and water particle untouched
    const allW=g=>g.liquid+g.soilWater+g.organicWater+g.biologicalWater;
    const allN=g=>g.minerals+g.organicMinerals+g.biologicalMinerals;
    const [base,,,r]=measures;
    for(const total of [allW,allN])assert.ok(total(r.ledger)>=total(base.ledger),"finite bulk below classic");
    for(const name of ["water","minerals","seedWater","seedMinerals"])assert.ok(r.surface[name]>=base.surface[name],"usable surface below classic: "+name);
    assert.ok(r.surface.litterCells>measures[2].surface.litterCells);
    assert.equal(r.surface.outerSeededPatches,2);
    console.log("MAP01_RICH_LEDGER",JSON.stringify({size,seed,classic:base.surface,prior:measures[2].surface,rich:r.surface,water:[allW(base.ledger),allW(r.ledger)],minerals:[allN(base.ledger),allN(r.ledger)]}));
    assert.deepEqual(measures[0].ledger,measures[1].ledger);
    assert.deepEqual(v1.heat,placement.heat);assert.deepEqual(v1.height,placement.height);
    const meta=parseBackup(formatBackup("keep",{format:5},rich.terrain)).terrain;
    assert.deepEqual(meta,rich.terrain);assert.deepEqual(generateFromRecipe(size,meta,S),rich);
    console.log("MAP01_STRUCTURE",JSON.stringify({size,suite,seed,arms:measures}));
  }catch(error){
    failed++;console.log("MAP01_STRUCT_FAIL",JSON.stringify({size,suite,seed,error:String(error)}));
  }
  if(failed)process.exitCode=1;
}

