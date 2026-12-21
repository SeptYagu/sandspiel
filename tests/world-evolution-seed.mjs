import assert from "node:assert/strict";
import {generateWorld} from "../js/worldgen.mjs";
import {generateNewWorld,generateFromRecipe,parseEvolutionSeed} from "../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../js/map-recipe-transfer.mjs";
import {formatBackup,parseBackup} from "../js/world-backup.mjs";
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
for(const v of [undefined,null,"","  "]) assert.equal(parseEvolutionSeed(v),undefined);
for(const [s,n] of [["0",0],[" 123 ",123],["0001",1],["4294967295",0xffffffff]])
  assert.equal(parseEvolutionSeed(s),n);
for(const x of [false,0,2.5,-1,"-1","+1","1e3","1.5","1 0","NaN","0xff","０","4294967296","99999999999"])
  assert.throws(()=>parseEvolutionSeed(x),/Invalid evolution seed/);
const counts={v1Default:0,samePhysicalOpening:0,recipeRoundTrip:0,backupRoundTrip:0};
for(const size of [300,450]) for(const environment of ["grassland","wetland","mountain","desert"]){
  const name="Opening evolution 地图 🌱 "+size+" "+environment;
  assert.deepEqual(generateNewWorld(size,name,environment,S),
    generateWorld(size,name,environment,S));
  counts.v1Default++;
  for(const season of ["spring","summer","autumn","winter"]){
    const baseline=generateNewWorld(size,name,environment,S,season);
    for(const seed of [0,0xffffffff,154682753]){
      const world=generateNewWorld(size,name,environment,S,season,seed);
      const {terrain,...physical}=world,{terrain:originalTerrain,...originalPhysical}=baseline;
      assert.deepEqual(physical,originalPhysical);
      assert.deepEqual(terrain,{...originalTerrain,simulationSeed:seed});
      counts.samePhysicalOpening++;
      assert.deepEqual(generateFromRecipe(size,parseMapRecipe(mapRecipeText(size,terrain)),S),world);
      counts.recipeRoundTrip++;
      const checkpoint={format:5,size,ticks:world.openingTicks??0};
      const backup=formatBackup("Evolution",checkpoint,terrain);
      assert.equal(JSON.parse(backup).version,season==="spring"?1:2);
      assert.deepEqual(parseBackup(backup),{name:"Evolution",snapshot:checkpoint,terrain});
      counts.backupRoundTrip++;
    }
  }
}
assert.deepEqual(counts,{v1Default:8,samePhysicalOpening:96,recipeRoundTrip:96,backupRoundTrip:96});
console.log("WORLD_EVOLUTION_SEED_PURE "+JSON.stringify({...counts,legacyParserContractUnchanged:true}));
