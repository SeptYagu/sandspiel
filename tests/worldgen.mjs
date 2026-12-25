import assert from 'node:assert/strict';
import {generateWorld} from '../js/worldgen.mjs';
const species={Wall:1, Sand:2, Water:3, Stone:13, Seed:19, Soil:22};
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

// A second generation compared only to itself cannot detect a changed old algorithm.
await import("./map00-replay.mjs");
await import('./worldgen-basin-plans.mjs');
await import('./worldgen-seedbed-plans.mjs');
await import('./worldgen-wet-shore.mjs');
