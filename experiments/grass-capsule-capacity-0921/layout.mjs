import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {writeFileSync,mkdirSync} from 'node:fs';
import {join} from 'node:path';
import {generateWorld} from '../../js/worldgen.mjs';
const picks={
  'm300':{size:300,environment:'grassland',absoluteDay:10,seed:'R74-0921-fresh-public-grassland-capsule'},
  'm450':{size:450,environment:'wetland',absoluteDay:20,seed:'R74-0921-fresh-public-wetland-capsule'}
};
const [label,dir]=process.argv.slice(2); const pick=picks[label]; assert(pick&&dir);
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const {cells,heat,ledger,terrain}=generateWorld(pick.size,pick.seed,pick.environment,ids);
assert(ledger.seeds&&ledger.soilWater&&ledger.minerals);
const thermal=Buffer.alloc(heat.length*2);
heat.forEach((x,i)=>thermal.writeInt16LE(x,2*i));
const digest=b=>createHash('sha256').update(b).digest('hex');
mkdirSync(dir,{recursive:true});
writeFileSync(join(dir,'cells.bin'),cells);writeFileSync(join(dir,'heat.bin'),thermal);
writeFileSync(join(dir,'meta.json'),JSON.stringify({label,...pick,rng:terrain.simulationSeed,
    W:ledger.soilWater+ledger.liquid,N:ledger.minerals+ledger.seeds,S:ledger.seeds,cells:digest(cells),heat:digest(thermal)})+'\n');
