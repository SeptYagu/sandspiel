// An opening recipe applies only to new worlds and explicit reconstruction.
// Loading a saved world still restores actual physical snapshots.
import {generateWorld as generateV1} from "./worldgen.mjs";
import {openingSeason, optionalOpeningSeason} from "./opening-season.mjs";
export const DEFAULT_RECIPE_VERSION = 1;

export function generateFromRecipe(size, recipe, species) {
  if (![1,2].includes(recipe?.version)) throw new RangeError("Unsupported terrain recipe version");
  if (recipe.version===2&&!optionalOpeningSeason(recipe.startSeason))
    throw new RangeError("Unsupported terrain recipe version or opening season");
  if (recipe.version===1&&Object.hasOwn(recipe,"startSeason"))
    throw new RangeError("Version 1 has no opening season setting");
  const world = generateV1(size, recipe.seed, recipe.environment, species);
  // simulationSeed controls later evolution, not the initial terrain.
  if (Object.hasOwn(recipe, "simulationSeed")) {
    if (!Number.isInteger(recipe.simulationSeed) || recipe.simulationSeed < 0 || recipe.simulationSeed > 0xffffffff)
      throw new RangeError("Invalid simulation seed");
    world.terrain.simulationSeed = recipe.simulationSeed;
  }
  if (recipe.version===2) {
    const {tick,heatOffset}=openingSeason(recipe.startSeason);
    if(heatOffset!==0) for(let i=0;i<world.heat.length;i++)world.heat[i]+=heatOffset;
    world.openingTicks=tick;
    world.terrain={...world.terrain,version:2,startSeason:recipe.startSeason};
  }
  return world;
}
// The form uses decimal text so zero is distinct from the automatic default.
export function parseEvolutionSeed(value) {
  if (value===undefined || value===null) return undefined;
  if (typeof value!=="string") throw new RangeError("Invalid evolution seed");
  const text=value.trim();
  if (text==="") return undefined;
  if (!/^\d{1,10}$/.test(text) || Number(text)>0xffffffff)
    throw new RangeError("Invalid evolution seed");
  return Number(text);
}

export function generateNewWorld(size,seed,environment,species,startSeason="spring",simulationSeed) {
  const recipe=startSeason==="spring"
    ? {version:DEFAULT_RECIPE_VERSION,seed,environment}
    : {version:2,seed,environment,startSeason};
  if (simulationSeed!==undefined) recipe.simulationSeed=simulationSeed;
  return generateFromRecipe(size,recipe,species);
}
