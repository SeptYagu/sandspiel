// WORLD-02: map recipe dispatch applies to the initial board only. Never call
// this from restore, imports or simulation steps. Keep v1's kernel unchanged.
import {generateWorld as generateV1} from "./worldgen.mjs";
export const DEFAULT_RECIPE_VERSION = 1;

export function generateFromRecipe(size, recipe, species) {
  if (recipe?.version !== 1) throw new RangeError("Unsupported terrain recipe version");
  const world = generateV1(size, recipe.seed, recipe.environment, species);
  // simulationSeed drives later evolution; it does not select the terrain.
  if (Object.hasOwn(recipe, "simulationSeed")) {
    if (!Number.isInteger(recipe.simulationSeed) || recipe.simulationSeed < 0 || recipe.simulationSeed > 0xffffffff)
      throw new RangeError("Invalid simulation seed");
    world.terrain.simulationSeed = recipe.simulationSeed;
  }
  return world;
}
export function generateNewWorld(size, seed, environment, species) {
  return generateFromRecipe(size, {version: DEFAULT_RECIPE_VERSION, seed, environment}, species);
}
