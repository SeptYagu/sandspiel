import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mapRecipeText, parseMapRecipe, MAX_MAP_RECIPE_LENGTH} from "../js/map-recipe-transfer.mjs";
import {generateFromRecipe, generateNewWorld} from "../js/worldgen-recipe.mjs";

const species={Empty:0,Water:3,Wall:1,Stone:13,Sand:2,Soil:22,Seed:19};
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
for(const size of [300,450]) for(const environment of ["grassland","wetland","mountain","desert"]){
  const generated=generateNewWorld(size,"复现 A\"\\🌱 "+environment,environment,species);
  const text=mapRecipeText(size,generated.terrain);
  const key=parseMapRecipe(` \n ${text} \n`);
  const rebuilt=generateFromRecipe(key.size,key,species);
  assert.deepEqual(key,{kind:"sandspiel-map-recipe",size,...generated.terrain});
  assert.equal(hash(generated.cells),hash(rebuilt.cells));
  assert.deepEqual(rebuilt.heat,generated.heat);
  assert.deepEqual(rebuilt.ledger,generated.ledger);
  assert.deepEqual(rebuilt.terrain,generated.terrain);
  assert.equal(mapRecipeText(size,rebuilt.terrain),text);
}
const info={version:1,environment:"wetland",seed:"保留 原样 \\ [校验] 🚩",simulationSeed:0xffffffff};
const key=JSON.parse(mapRecipeText(450,info));
assert.equal(parseMapRecipe(JSON.stringify(key)).simulationSeed,0xffffffff);
assert.equal(parseMapRecipe(mapRecipeText(300,{...info,simulationSeed:0})).simulationSeed,0);
const longEscaped=mapRecipeText(300,{...info,seed:"\u0000".repeat(79)+"x"});
assert.ok(longEscaped.length<MAX_MAP_RECIPE_LENGTH);
assert.equal(parseMapRecipe(longEscaped).seed.length,80);
for(const bad of [
  JSON.stringify({...key,version:2}),JSON.stringify({...key,size:"450"}),JSON.stringify({...key,size:600}),
  JSON.stringify({...key,environment:"__proto__"}),JSON.stringify({...key,seed:" "}),
  JSON.stringify({...key,seed:"x".repeat(81)}),JSON.stringify({...key,simulationSeed:-1}),
  JSON.stringify({...key,simulationSeed:4294967296}),JSON.stringify({...key,simulationSeed:"0"}),
  JSON.stringify({...key,simulationSeed:1.1}),JSON.stringify({...key,kind:"sandspiel-world-backup"}),
  JSON.stringify({...key,snapshot:{cells:"must not be read"}}),JSON.stringify({...key,simulationSeed:undefined}),
  "[]","null","just a seed","{}", " ".repeat(MAX_MAP_RECIPE_LENGTH+1), JSON.stringify(key)+"{}",
])assert.throws(()=>parseMapRecipe(bad));
assert.equal(mapRecipeText(450,null),"");
assert.equal(mapRecipeText(300,{...info,version:2}),"");
console.log("WORLD_RECIPE_CODEC: v1 x 2 sizes x 4 environments byte parity; seed+simulation RNG; 18 fail closed inputs");
