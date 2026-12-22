import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdirSync,writeFileSync} from 'node:fs';
import {join} from 'node:path';
import {generateFromRecipe} from '../../js/worldgen-recipe.mjs';
const [caseKey,p]=process.argv.slice(2);
assert.ok(['bare300','bare450','seeded300','seeded450'].includes(caseKey)&&p);
const bare=caseKey.startsWith('bare'),size=caseKey.endsWith('450')?450:300;
const environment=size===300?'grassland':'wetland';
const seed='R76-fresh-public-pioneer-'+size+'-'+environment+'-0955';
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const options=bare?{seed,environment,version:3,startSeason:'spring',noStartingSeeds:true}:{seed,environment,version:1};
const world=generateFromRecipe(size,options,ids);
const heat=Buffer.alloc(world.heat.length*2);world.heat.forEach((v,i)=>heat.writeInt16LE(v,2*i));
const sha=b=>createHash('sha256').update(b).digest('hex');
const l=world.ledger;
assert.ok(bare?l.seeds===0:l.seeds>0);
assert.ok(l.soilWater>0&&l.minerals>0);
const meta={case:caseKey,bare,size,seed,environment,recipe:world.terrain,rng:world.terrain.simulationSeed,
  openingTicks:world.openingTicks??0,W:l.soilWater+l.liquid,N:l.minerals+l.seeds,S:l.seeds,
  cells:sha(world.cells),heat:sha(heat)};
mkdirSync(p,{recursive:true});
writeFileSync(join(p,'cells.bin'),world.cells);writeFileSync(join(p,'heat.bin'),heat);
writeFileSync(join(p,'meta.json'),JSON.stringify(meta)+'\n');
