import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
import {generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {makeDryRidges,profile} from "./dry-ridges.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const sha=b=>createHash("sha256").update(b).digest("hex");
const sizes=[300,450],envs=["grassland","wetland","mountain","desert"];
const tests=Array.from({length:6},(_,i)=>"dry-ridges-mechanical-heldout-20261221-"+String(i).padStart(2,"0"));
assert.equal(VERSION,1);
assert.equal(profile,"dry-ridges-1");
const arr=[];
function inventory(world){
  const {cells}=world;
  const all=new Map(), water=[],seeds=[];
  let W=0,N=0;
  for(let i=0;i<cells.length;i+=4){
    const [id,a,b,g]=cells.subarray(i,i+4);
    assert.equal(g,0);
    const key=id+(a<<8)+(b<<16);
    all.set(key,(all.get(key)??0)+1);
    if(id===ids.Water){W++;water.push(i);}
    if(id===ids.Soil){W+=b;N+=a;assert.ok(b<=6&&a<=15);}
    if(id===ids.Seed){N++;seeds.push(i);assert.equal(a,30);assert.equal(b,0);}
  }
  return {all:[...all.entries()].sort((a,b)=>a[0]-b[0]),W,N,water,seeds};
}
for(const size of sizes)for(const env of envs)for(const seed of tests) {
  const stock=generateWorld(size,seed,env,ids);
  const prior=generateFromRecipe(size,{version:1,seed,environment:env},ids);
  assert.deepEqual(prior,stock);
  assert.throws(()=>generateFromRecipe(size,{version:3,seed,environment:env,relief:profile,startSeason:"spring"},ids),/Unsupported terrain recipe version/);
  const a=makeDryRidges(size,seed,env,ids),b=makeDryRidges(size,seed,env,ids);
  assert.deepEqual(a,b);
  assert.deepEqual(a.heat,stock.heat);
  assert.deepEqual(a.terrain,stock.terrain);
  assert.deepEqual(a.ledger,stock.ledger);
  assert.deepEqual(a.waterMask,stock.waterMask);
  assert.notEqual(sha(a.cells),sha(stock.cells));
  const before=inventory(stock),after=inventory(a);
  assert.deepEqual(after.all,before.all);
  assert.deepEqual([after.W,after.N,after.water],[before.W,before.N,before.water]);
  assert.equal(after.W,a.ledger.liquid+a.ledger.soilWater);
  assert.equal(after.N,a.ledger.minerals+a.ledger.seeds);
  const {delta,lock,max,moved,up,down,excursion,buffer} = a._experiment;
  assert.equal(buffer,3);
  assert.ok(moved>=size*.25&&max>=(size===300?4:6)&&excursion>=size*.5);
  assert.equal(up,down);
  const w=a.height;
  for(let x=0;x<size;x++){
    const left=x*size*4;
    assert.equal(w[x],stock.height[x]+delta[x]);
    if(x>0)assert.ok(Math.abs(delta[x]-delta[x-1])<=2,"introduces a new local cliff");
    const beforeY=stock.height[x], afterY=w[x];
    const oldSeed=stock.cells[left+4*(beforeY-1)]===ids.Seed;
    assert.equal(a.cells[left+4*(afterY-1)]===ids.Seed,oldSeed);
    if(oldSeed){
      assert.deepEqual(a.cells.slice(left+4*(afterY-1),left+4*afterY),stock.cells.slice(left+4*(beforeY-1),left+4*beforeY));
      assert.equal(a.cells[left+4*afterY],ids.Soil);
    }
    if(lock[x])assert.deepEqual(a.cells.slice(left,left+4*size),stock.cells.slice(left,left+4*size));
    if(delta[x]!==0) {
      let y=beforeY;
      while([ids.Soil,ids.Sand].includes(stock.cells[left+y*4]))y++;
      assert.deepEqual(a.cells.slice(left+4*afterY,left+4*(afterY+y-beforeY)),stock.cells.slice(left+4*beforeY,left+4*y));
    }
    if(stock.waterMask[x])for(let u=Math.max(0,x-buffer);u<=Math.min(size-1,x+buffer);u++){
      assert.equal(lock[u],1);
      assert.equal(delta[u],0);
    }
  }
  arr.push({size,environment:env,seed,profile,moved,max,excursion,water:before.W,mineral:before.N,liquid:before.water.length,
    openingSeeds:before.seeds.length,before:sha(stock.cells),after:sha(a.cells),heat:sha(Buffer.from(a.heat.buffer)),
    evolutionSeed:a.terrain.simulationSeed});
}
assert.equal(arr.length,48);
assert.equal(new Set(arr.map(r=>r.after)).size,48);
const receipt={classification:"ACTUAL_OPENING_GEOMETRY_ONLY",profile,worlds:arr,v1AndSeasonRecipeUnchanged:true,nativeEcologyNotChecked:true};
writeFileSync(process.argv[2],JSON.stringify(receipt,null,2)+"\n");
console.log("DRY_RIDGES_GEOMETRY "+JSON.stringify({worlds:arr.length,profile,allClosedOpeningMaterials:true,allWaterCellsUnchanged:true}));
