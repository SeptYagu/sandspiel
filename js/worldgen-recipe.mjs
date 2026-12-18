// WORLD-02: map recipe dispatch applies to the initial board only. Never call
// this from restore, imports or simulation steps. Keep v1's kernel unchanged.
import {generateWorld as generateV1} from "./worldgen.mjs";
import {generateWetMeadow, WET_MEADOW} from "./worldgen-wet-meadow.mjs";
import {stockMeadow} from "./worldgen-meadow-resources.mjs";
export const DEFAULT_RECIPE_VERSION = 1;

export function generateFromRecipe(size, recipe, species) {
  const isV2=recipe?.version===2 && recipe.environment==="grassland" && recipe.variant===WET_MEADOW;
  if (!isV2 && recipe?.version !== 1) throw new RangeError("Unsupported terrain recipe version or variant");
  const world = isV2 ? stockMeadow(generateWetMeadow(size, recipe.seed, species),size,species) : generateV1(size, recipe.seed, recipe.environment, species);
  // simulationSeed drives later evolution; it does not select the terrain.
  if (Object.hasOwn(recipe, "simulationSeed")) {
    if (!Number.isInteger(recipe.simulationSeed) || recipe.simulationSeed < 0 || recipe.simulationSeed > 0xffffffff)
      throw new RangeError("Invalid simulation seed");
    world.terrain.simulationSeed = recipe.simulationSeed;
  }
  return world;
}
export function generateNewWorld(size, seed, environment, species) {
  if(environment===WET_MEADOW)return generateFromRecipe(size,{version:2,seed,environment:"grassland",variant:WET_MEADOW},species);
  return generateFromRecipe(size, {version: DEFAULT_RECIPE_VERSION, seed, environment}, species);
}
