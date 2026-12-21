import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {generateYoungOpening,profile} from "./young-opening.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Plant:11,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const sha=b=>createHash("sha256").update(b).digest("hex");
function inventory(cells){
  let w=0,n=0,water=0,soilW=0,soilN=0,seed=0,plant=0;
  const kinds=[];
  for(let i=0;i<cells.length;i+=4){
    const [k,a,b,g]=cells.subarray(i,i+4);
    assert.equal(g,0);
    kinds[k]=(kinds[k]??0)+1;
    if(k===ids.Water){w++;water++;}
    if(k===ids.Soil){w+=b;n+=a;soilW+=b;soilN+=a;assert.ok(a<=15&&b<=6);}
    if(k===ids.Seed||k===ids.Plant){
      w+=b&15;n+=1+(b>>>4);
      if(k===ids.Seed)seed++;else plant++;
    }
  }
  return {w,n,water,soilW,soilN,seed,plant,kinds};
}
function expected(w,r,stock){
  const raw=stock.cells.slice(), pos=[];
  const eligible=[];
  for(let x=0;x<w;x++){
    const y=stock.height[x]-1, i=(x*w+y)*4;
    if(raw[i]!==ids.Seed)continue;
    pos.push({x,y});
    if(stock.heat[i/4]>=3&&stock.heat[i/4]<=42&&stock.heat[i/4+1]>0&&raw[i+5]>=2&&raw[i+6]>=2)
      eligible.push({x,y});
  }
  assert.deepEqual(pos,r.allOpening);
  assert.deepEqual(eligible,r.eligible);
  assert.deepEqual(r.chosen.map(x=>[x.x,x.y]),eligible.filter((_,i)=>i%2===0).map(x=>[x.x,x.y]));
  for(const x of r.chosen){
    const i=(x.x*w+x.y)*4;
    assert.equal(raw[i],ids.Seed);
    assert.equal(raw[i+4],ids.Soil);
    assert.deepEqual(Array.from(raw.slice(i+4,i+8)),x.bedBefore);
    raw[i+5]--; raw[i+6]--;
    assert.deepEqual(Array.from(raw.slice(i+4,i+8)),x.bedAfter);
    assert.ok(raw[i+5]>=1&&raw[i+6]>=1);
    raw.set([ids.Plant,55,17,0],i);
  }
  return raw;
}
const cases=[];
for(const size of [300,450])for(const environment of ["grassland","wetland"])
for(const season of ["spring","autumn"])for(let n=0;n<6;n++){
  const seed="young-meadow-mechanical-fresh-20261221-"+n;
  const set=generateYoungOpening(size,seed,environment,season,ids);
  const {stock,amended,receipt:r}=set;
  assert.deepEqual(set,generateYoungOpening(size,seed,environment,season,ids));
  const old=generateFromRecipe(size,season==="spring"?{version:1,seed,environment}:{version:2,seed,environment,startSeason:season},ids);
  assert.deepEqual(old.cells,stock.cells);
  assert.deepEqual(old.heat,stock.heat);
  assert.equal(old.openingTicks??0,stock.tick);
  assert.deepEqual(stock.heat,amended.heat);
  assert.deepEqual(stock.height,amended.height);
  assert.deepEqual(stock.waterMask,amended.waterMask);
  assert.equal(stock.terrain.simulationSeed,amended.terrain.simulationSeed);
  assert.equal(stock.tick,amended.tick);
  assert.deepEqual(amended.cells,expected(size,r,stock));
  const a=inventory(stock.cells),b=inventory(amended.cells),k=r.chosen.length;
  assert.ok(k>=2&&a.seed>=k);
  assert.deepEqual([a.w,a.n,a.water],[b.w,b.n,b.water]);
  assert.deepEqual([a.soilW-b.soilW,a.soilN-b.soilN,a.seed-b.seed,b.plant-a.plant],[k,k,k,k]);
  for(let j=0;j<Math.max(a.kinds.length,b.kinds.length);j++){
    if(j!==ids.Plant&&j!==ids.Seed)assert.equal(a.kinds[j]??0,b.kinds[j]??0);
  }
  cases.push({size,environment,season,seed,setupBefore:sha(stock.cells),setupAfter:sha(amended.cells),
    oldSeeds:a.seed,remainingSeeds:b.seed,openingPlants:b.plant,seedX:r.allOpening.map(v=>v.x),chosen:r.chosen,
    W:a.w,N:a.n,stillLiquid:b.water,seedEvolution:stock.terrain.simulationSeed});
}
const negatives=[];
for(const size of [300,450]){
  let desert=generateYoungOpening(size,"young-meadow-desert-negative","desert","spring",ids);
  assert.deepEqual(desert.stock.cells,desert.amended.cells);
  assert.equal(desert.receipt.chosen.length,0);
  negatives.push({size,environment:"desert",season:"spring",actualChosen:0});
  let cold=generateYoungOpening(size,"young-meadow-cold-not-forced","wetland","winter",ids);
  assert.deepEqual(cold.amended.cells,expected(size,cold.receipt,cold.stock));
  const rejectedCold=cold.receipt.allOpening.filter(({x,y})=>cold.stock.heat[x*size+y]<3||cold.stock.heat[x*size+y+1]<=0);
  assert.ok(rejectedCold.length>0);
  for(const {x,y} of rejectedCold)assert.equal(cold.amended.cells[(x*size+y)*4],ids.Seed);
  negatives.push({size,environment:"wetland",season:"winter",coldSeedsLeftUntouched:rejectedCold.length});
}
assert.equal(cases.length,48);
const proof={status:"ACTUAL_OPENING_ONLY_NO_BIOLOGICAL_PASS",profile,cases,negatives,worldgenUnchanged:true,
  explicitOpeningPlantsNotBirths:true,nativeEcologyNotRunHere:true};
writeFileSync(process.argv[2],JSON.stringify(proof,null,2)+"\n");
console.log("YOUNG_MEADOW_OPENING_GEOMETRY "+JSON.stringify({count:cases.length,profile,negatives}));
