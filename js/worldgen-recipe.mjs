// An opening recipe applies only to new worlds and explicit reconstruction.
// Loading a saved world still restores actual physical snapshots.
import {generateWorld as generateV1} from "./worldgen.mjs";
import {openingSeason, optionalOpeningSeason} from "./opening-season.mjs";
import {planWetShoreMeadow} from "./worldgen-basin-plans.mjs";
export const DEFAULT_RECIPE_VERSION = 1;

export function generateFromRecipe(size, recipe, species) {
  if (![1,2,3,4].includes(recipe?.version)) throw new RangeError("Unsupported terrain recipe version");
  if (recipe.version===2&&!optionalOpeningSeason(recipe.startSeason))
    throw new RangeError("Unsupported terrain recipe version or opening season");
  if (recipe.version===1&&Object.hasOwn(recipe,"startSeason"))
    throw new RangeError("Version 1 has no opening season setting");
  if (recipe.version===4){
    if(recipe.wetShore!==true||recipe.environment!=="grassland"||!openingSeason(recipe.startSeason)||
      (Object.hasOwn(recipe,"noStartingSeeds")&&recipe.noStartingSeeds!==true))
      throw new RangeError("Invalid wet meadow recipe");
  }else{
    if(Object.hasOwn(recipe,"wetShore"))throw new RangeError("Unsupported wet meadow recipe");
    if (recipe.version===3 ? recipe.noStartingSeeds!==true || !openingSeason(recipe.startSeason)
      : Object.hasOwn(recipe,"noStartingSeeds")) throw new RangeError("Invalid seed-free opening recipe");
  }
  let world = generateV1(size, recipe.seed, recipe.environment, species);
  if(recipe.version===4)world={...planWetShoreMeadow(world,size,species).opening,terrain:world.terrain};
  // simulationSeed controls later evolution, not the initial terrain.
  if (Object.hasOwn(recipe, "simulationSeed")) {
    if (!Number.isInteger(recipe.simulationSeed) || recipe.simulationSeed < 0 || recipe.simulationSeed > 0xffffffff)
      throw new RangeError("Invalid simulation seed");
    world.terrain.simulationSeed = recipe.simulationSeed;
  }
  if (recipe.noStartingSeeds===true) {
    // V1 only initializes seed particles at the soil surface. They are
    // omitted in this new recipe without changing the terrain kernel.
    let omitted=0;
    for (let x=0;x<size;x++) {
      const i=(x*size+world.height[x]-1)*4;
      if (world.cells[i]!==species.Seed) continue;
      world.cells.fill(0,i,i+4);
      world.cells[i]=species.Empty;
      omitted++;
    }
    if(omitted!==world.ledger.seeds) throw new Error("Unexpected opening seed placement");
    world.ledger.seeds=0;
  }
  if (recipe.version!==1) {
    const {tick,heatOffset}=openingSeason(recipe.startSeason);
    if(heatOffset!==0) for(let i=0;i<world.heat.length;i++)world.heat[i]+=heatOffset;
    world.openingTicks=tick;
    world.terrain={...world.terrain,version:recipe.version,startSeason:recipe.startSeason,
      ...(recipe.noStartingSeeds===true?{noStartingSeeds:true}:{}),
      ...(recipe.version===4?{wetShore:true}:{})};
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

export function generateNewWorld(size,seed,environment,species,startSeason="spring",simulationSeed,noStartingSeeds=false,wetShore=false) {
  if(typeof noStartingSeeds!=="boolean"||typeof wetShore!=="boolean") throw new RangeError("Invalid opening option");
  const recipe=wetShore
    ? {version:4,seed,environment,startSeason,wetShore:true,...(noStartingSeeds?{noStartingSeeds:true}:{})}
    : noStartingSeeds
    ? {version:3,seed,environment,startSeason,noStartingSeeds:true}
    : startSeason==="spring"
    ? {version:DEFAULT_RECIPE_VERSION,seed,environment}
    : {version:2,seed,environment,startSeason};
  if (simulationSeed!==undefined) recipe.simulationSeed=simulationSeed;
  return generateFromRecipe(size,recipe,species);
}
