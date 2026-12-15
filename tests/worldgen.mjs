import assert from 'node:assert/strict';
import {generateWorld} from '../js/worldgen.mjs';
const species={Wall:1, Sand:2, Water:3, Stone:13, Seed:19, Soil:22, TreeSeed:25};
for(const size of [300,450]) for(const environment of ['grassland','wetland','mountain','desert']){
  const a=generateWorld(size,'坡地 02',environment,species);
  const b=generateWorld(size,'坡地 02',environment,species);
  const c=generateWorld(size,'坡地 03',environment,species);
  assert.deepEqual(a.cells,b.cells);assert.deepEqual(a.heat,b.heat);assert.notDeepEqual(a.height,c.height);
  const waterlines=new Set();
  let water=0,soil=0,minerals=0,count=0;let last=a.height[0];
  for(let x=0;x<size;x++){
    assert.ok(Math.abs(a.height[x]-last)<12);last=a.height[x];
    assert.equal(a.cells[(x*size+size-1)*4],species.Wall);
    for(let y=0;y<size;y++){
      const i=(x*size+y)*4;
      if(a.cells[i]===species.Water){assert.ok(y<a.height[x]);if(y===0||a.cells[i-4]!==species.Water)waterlines.add(y);water++;}
      if(a.cells[i]===species.Soil){assert.ok(a.cells[i+2]<=6);soil+=a.cells[i+2];minerals+=a.cells[i+1];}
      if(a.cells[i]===species.Seed){assert.equal(a.cells[i+4],species.Soil);count++;}
    }
  }
  assert.ok(waterlines.size<=1);assert.equal(a.waterMask[0]+a.waterMask.at(-1),0);
  assert.deepEqual(a.ledger,{liquid:water,soilWater:soil,minerals,seeds:count});
  if(environment==='desert'){assert.equal(water,0);assert.equal(count,0);}
  if(environment==='wetland'){assert.ok(water>0);assert.ok(soil>0);}
  console.log(size,environment,a.ledger);
}

for(const size of [300,450]) for(const seed of ["林地 01","forest-02","forest-03"]){
  const a=generateWorld(size,seed,"forest",species), b=generateWorld(size,seed,"forest",species);
  assert.deepEqual(a.cells,b.cells);assert.deepEqual(a.heat,b.heat);assert.deepEqual(a.terrain,b.terrain);
  assert.equal(a.terrain.version,2);assert.equal(a.terrain.environment,"forest");
  assert.notEqual(a.terrain.simulationSeed,0);
  let trees=0, prev=-Infinity, resources={liquid:0,soilWater:0,minerals:0,seeds:0,treeSeeds:0};
  for(let x=0;x<size;x++)for(let y=0;y<size;y++){
    const i=(x*size+y)*4, kind=a.cells[i];
    if(kind===species.Soil){resources.minerals+=a.cells[i+1];resources.soilWater+=a.cells[i+2];}
    if(kind===species.Seed)resources.seeds++;
    if(kind===species.Water)resources.liquid++;
    if(kind===species.TreeSeed){
      resources.treeSeeds++;trees++;
      assert.ok(!a.waterMask[x]&&x-prev>=6);
      assert.equal(y,a.height[x]-1);
      assert.equal(a.cells[i+4],species.Soil);
      assert.ok(a.cells[i+6]>=3);
      assert.equal(a.cells[i+1],30);
      assert.equal(a.cells[i+2],0);
      prev=x;
    }
  }
  assert.ok(trees>=8&&trees<40,{size,seed,trees});
  assert.deepEqual(a.ledger,resources);
}
assert.notDeepEqual(generateWorld(300,"林地 01","forest",species).cells,generateWorld(300,"forest-02","forest",species).cells);

// v230 reference digests lock the old entry recipes, rather than merely
// comparing two invocations of the new implementation.
const {createHash}=await import('node:crypto');
const v1=createHash('sha256');
for(const size of [300,450])for(const k of ['grassland','wetland','mountain','desert'])for(const seed of ['坡地 02','X','def']){
 const map=generateWorld(size,seed,k,species);
 v1.update(map.cells);v1.update(Buffer.from(map.heat.buffer));v1.update(JSON.stringify([map.terrain,map.ledger]));
}
assert.equal(v1.digest('hex'),'4d443e459b32726c5a8606def1390438a0115cc909989b511855133479a39c98');
