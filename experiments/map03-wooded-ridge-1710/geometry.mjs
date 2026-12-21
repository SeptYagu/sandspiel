import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
import {generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {generateWoodedRidge,RIDGE_GENERATOR,RIDGE_HABITAT} from "./ridge.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const seeds=[
  ...Array.from({length:12},(_,i)=>"wooded-ridge-usecase-20261221-"+String(i).padStart(2,"0")),
  ...Array.from({length:12},(_,i)=>"wooded-ridge-heldout-20261221-"+String(i).padStart(2,"0")),
];
const sha=(a)=>createHash("sha256").update(a).digest("hex");
const sha16=(a)=>{
  const b=Buffer.alloc(a.length*2);
  for(let i=0;i<a.length;i++)b.writeInt16LE(a[i],i*2);
  return sha(b);
};
const sizes=[300,450], opening=[];
assert.equal(VERSION,1);
assert.equal(RIDGE_GENERATOR,2);
assert.throws(()=>generateFromRecipe(300,{version:1,seed:seeds[0],environment:RIDGE_HABITAT},ids),/Unknown terrain/);
assert.throws(()=>generateFromRecipe(300,{version:2,seed:seeds[0],environment:RIDGE_HABITAT,startSeason:"summer"},ids),/Unknown terrain/);
assert.throws(()=>generateFromRecipe(300,{version:3,seed:seeds[0],environment:RIDGE_HABITAT},ids),/Unsupported terrain recipe version/);
assert.throws(()=>generateWoodedRidge(300,seeds[0],{...ids,Empty:42}),/mapping/);
function measure(w,n) {
  assert.equal(w.cells.length,4*n*n);
  assert.equal(w.heat.length,n*n);
  const at=(x,y)=>(x*n+y)*4;
  const see=(x,y)=>w.cells[at(x,y)];
  const all={liquid:0,soilWater:0,soilMinerals:0,litterWater:0,litterMinerals:0,grassSeeds:0,treeSeeds:0};
  const byCell={}, organisms=[];
  for(let x=0;x<n;x++) {
    assert.equal(see(x,n-1),ids.Wall);
    for(let y=0;y<n;y++) {
      const i=at(x,y),k=w.cells[i],a=w.cells[i+1],b=w.cells[i+2];
      assert.equal(w.cells[i+3],0);
      byCell[k]=(byCell[k]??0)+1;
      assert.ok(w.heat[x*n+y]>=10&&w.heat[x*n+y]<=18);
      if(k===ids.Water){all.liquid++;continue;}
      if(k===ids.Soil){assert.ok(y>=w.height[x]&&y<w.height[x]+w.soilDepth[x]&&b<=6&&a<=15);
        all.soilWater+=b;all.soilMinerals+=a;continue;}
      if(k===ids.Organic||k===ids.Seed||k===ids.TreeSeed) {
        assert.equal(y,w.height[x]-1);
        assert.equal(see(x,y+1),ids.Soil);
        assert.ok(w.cells[at(x,y+1)+1]>=1&&w.cells[at(x,y+1)+2]>=3);
        const kind=k===ids.Organic?"litter":k===ids.Seed?"grassSeed":"treeSeed";
        organisms.push({x,y,kind});
        if(k===ids.Organic){all.litterWater+=a&15;all.litterMinerals+=a>>>4;assert.equal(b,0);}
        else{all[k===ids.Seed?"grassSeeds":"treeSeeds"]++;assert.equal(a,30);assert.equal(b,0);}
        continue;
      }
      assert.ok(k===ids.Wall||k===ids.Stone||k===ids.Empty,"unapproved starting material");
    }
  }
  assert.deepEqual(organisms,w.planted);
  all.water=all.liquid+all.soilWater+all.litterWater;
  all.mineral=all.soilMinerals+all.litterMinerals+all.grassSeeds+all.treeSeeds;
  assert.deepEqual(all,w.ledger);
  assert.equal(all.liquid,0);
  return {all,byCell};
}
const expectCounts=new Map();
for(const size of sizes) {
  const heights=new Set();
  for(const seed of seeds) {
    const ridge=generateWoodedRidge(size,seed,ids);
    const repeat=generateWoodedRidge(size,seed,ids);
    const stripped=generateWoodedRidge(size,seed,ids,{opening:false});
    const mountain=generateWorld(size,seed,"mountain",ids);
    const mountainRecipe=generateFromRecipe(size,{version:1,environment:"mountain",seed},ids);
    assert.deepEqual(mountainRecipe,mountain);
    assert.deepEqual(ridge,repeat);
    assert.notEqual(sha(ridge.cells),sha(mountain.cells));
    assert.notEqual(sha16(ridge.height),sha16(mountain.height));
    heights.add(sha16(ridge.height));
    const {all,byCell}=measure(ridge,size);
    const bare=measure(stripped,size).all;
    assert.equal(bare.grassSeeds+bare.treeSeeds+bare.litterMinerals,0);
    assert.equal(bare.soilWater,all.soilWater);assert.equal(bare.soilMinerals,all.soilMinerals);
    assert.notEqual(sha(stripped.cells),sha(ridge.cells));
    assert.deepEqual(stripped.height,ridge.height);assert.deepEqual(stripped.heat,ridge.heat);
    const replacement=Buffer.from(ridge.cells);
    for(const v of ridge.planted){
      const p=(v.x*size+v.y)*4;
      replacement.fill(0,p,p+4);
    }
    assert.deepEqual(replacement,Buffer.from(stripped.cells));
    assert.equal(ridge.pockets.length,2);
    assert.ok(ridge.pockets[0].right<ridge.pockets[1].left);
    assert.notEqual(ridge.pockets[0].height,ridge.pockets[1].height);
    let common=0;
    for(const b of ridge.pockets) {
      assert.ok(b.right-b.left>=size*.07);
      assert.ok(b.depth>=size*.09);
      const p=ridge.planted.filter(x=>x.x>=b.left&&x.x<=b.right);
      assert.ok(p.filter(k=>k.kind==="treeSeed").length>=2);
      assert.ok(p.filter(k=>k.kind==="grassSeed").length>=4);
      assert.ok(p.filter(k=>k.kind==="litter").length>=2);
      for(const row of p){
        const idx=(row.x*size+mountain.height[row.x])*4;
        if(!mountain.waterMask[row.x]&&mountain.cells[idx]===ids.Soil)common++;
      }
    }
    const ridges=[0,0];
    for(let x=0;x<size;x++){
      if(![1,2].includes(ridge.zones[x]))continue;
      const at=(x*size+ridge.height[x])*4;
      assert.equal(ridge.cells[at],ids.Stone);
      ridges[ridge.zones[x]-1]++;
    }
    assert.ok(ridges.every(x=>x>=size*.085));
    assert.ok(all.treeSeeds>0&&all.grassSeeds>0&&all.litterMinerals>0&&all.soilWater>0);
    assert.equal(ridge.terrain.simulationSeed,mountain.terrain.simulationSeed);
    opening.push({seed,size,oldMap:sha(mountain.cells),ridgeMap:sha(ridge.cells),soilOnlyRidge:sha(stripped.cells),
      relief:sha16(ridge.height),heat:sha16(ridge.heat),planting:ridge.planted,rootPockets:ridge.pockets,
      stock:all,materials:byCell,exposedRockShoulderColumns:ridges,common,polishedEngineVersion:"NO_RUNTIME_BUILD"});
  }
  assert.equal(heights.size,seeds.length);
  expectCounts.set(size,heights.size);
}
assert.equal(opening.length,48);
const receipt={status:"MAP03_OPENING_PHYSICS_ONLY_NO_BIOLOGICAL_PASS",topologyGenerator:RIDGE_GENERATOR,environments:[RIDGE_HABITAT],sizes,
    independentTerrainCount:Object.fromEntries(expectCounts),total:opening.length,oldRecipeUnknownRejects:true,optionsNotIntegrated:true,opening};
writeFileSync(process.argv[2],JSON.stringify(receipt,null,2)+"\n");
console.log(JSON.stringify({status:receipt.status,total:receipt.total,independentTerrainCount:receipt.independentTerrainCount}));
