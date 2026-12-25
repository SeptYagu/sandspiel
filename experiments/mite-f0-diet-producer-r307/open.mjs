// Exact public generated geography on current published source; no customized
// plants/soil/food. Fixed two predeclared historical ordinary terrain names.
import assert from "node:assert/strict";
import {writeFileSync} from "node:fs";
import {generateNewWorld} from "../js/worldgen-recipe.mjs";
import {species} from "./map00-measure.mjs";
const [environment,seed,path]=process.argv.slice(2);
assert.equal(seed,{grassland:"f0-meadow-01",wetland:"f0-meadow-02"}[environment]);
assert.ok(seed&&path);
const n=300,w=generateNewWorld(n,seed,environment,species);
writeFileSync(path,JSON.stringify({size:n,seed,environment,simulation_seed:w.terrain.simulationSeed,heat:Array.from(w.heat),cells:Array.from(w.cells)}));
