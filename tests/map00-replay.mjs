import assert from "node:assert/strict";
import {readFileSync,writeFileSync} from "node:fs";
import {generateFromRecipe,generateNewWorld} from "../js/worldgen-recipe.mjs";
import {measure,groupHash,species,environments,seeds} from "./map00-measure.mjs";
const golden=JSON.parse(readFileSync(new URL("./fixtures/worldgen-v1-golden.json",import.meta.url)));
const evidence=[];
for(const size of [300,450])for(const env of environments)for(const suite of ["baseline","holdout"]){
  const key=[size,env,suite].join("/");
  const rows=seeds(suite).map(seed=>{
    const result=generateFromRecipe(size,{version:1,seed,environment:env},species);
    const row=measure(result,size);
    assert.equal(result.terrain.seed,seed);
    assert.equal(result.terrain.environment,env);assert.equal(result.terrain.version,1);
    return {size,env,seed,...row};
  });
  assert.deepEqual(groupHash(rows),golden[key],key+" [cells,heat,height,waterMask,ledger,recipe]");
  evidence.push(...rows);
}
for(const size of [300,450])for(const env of environments){
  const seed="旧地图 / replay";
  const r=generateNewWorld(size,seed,env,species);
  assert.deepEqual(generateFromRecipe(size,r.terrain,species),r);
  const overridden=generateFromRecipe(size,{...r.terrain,simulationSeed:0},species);
  assert.deepEqual(overridden.cells,r.cells);assert.equal(overridden.terrain.simulationSeed,0);
}
for(const v of [null,undefined,0,"1",2]) assert.throws(()=>generateFromRecipe(300,{version:v,seed:"a",environment:"grassland"},species),/version/);
assert.throws(()=>generateFromRecipe(300,{version:1,seed:"a",environment:"grassland",simulationSeed:-1},species),/simulation seed/);
if(process.env.MAP00_OUTPUT)writeFileSync(process.env.MAP00_OUTPUT,JSON.stringify(evidence)+"\n");
console.log("MAP00 192 frozen v1 maps, 16 grouped byte comparisons per component; old recipe replay and unknown-version rejection passed.");
