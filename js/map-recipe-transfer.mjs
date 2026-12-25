import {openingSeason,optionalOpeningSeason} from "./opening-season.mjs";

// A portable opening recipe is deliberately separate from world snapshots.
const KIND = "sandspiel-map-recipe";
const ENVIRONMENTS = new Set(["grassland", "wetland", "mountain", "desert"]);
const FIELDS_V1 = ["kind", "version", "size", "environment", "seed", "simulationSeed"];
const FIELDS_V2 = [...FIELDS_V1,"startSeason"];
const FIELDS_V3 = [...FIELDS_V2,"noStartingSeeds"];
const FIELDS_V4 = [...FIELDS_V2,"wetShore"];
export const MAX_MAP_RECIPE_LENGTH = 1024;

export function openingMetadata(value) {
  if(!value || ![1,2,3,4].includes(value.version) || !ENVIRONMENTS.has(value.environment) ||
     typeof value.seed!=="string" || !value.seed.trim() || value.seed.length>80 ||
     !Number.isInteger(value.simulationSeed) || value.simulationSeed<0 || value.simulationSeed>0xffffffff) {
    return null;
  }
  const terrain={version:value.version,environment:value.environment,seed:value.seed,simulationSeed:value.simulationSeed};
  if(value.version===4){
    if(value.wetShore!==true||value.environment!=="grassland"||!openingSeason(value.startSeason)||
      (Object.hasOwn(value,"noStartingSeeds")&&value.noStartingSeeds!==true))return null;
    terrain.startSeason=value.startSeason;
    terrain.wetShore=true;
    if(value.noStartingSeeds===true)terrain.noStartingSeeds=true;
    return terrain;
  }
  if(Object.hasOwn(value,"wetShore"))return null;
  if(value.version===3) {
    if(value.noStartingSeeds!==true||!openingSeason(value.startSeason))return null;
    terrain.startSeason=value.startSeason;
    terrain.noStartingSeeds=true;
  } else {
    if(Object.hasOwn(value,"noStartingSeeds"))return null;
    if(value.version===2) {
      if(!optionalOpeningSeason(value.startSeason))return null;
      terrain.startSeason=value.startSeason;
    } else if(Object.hasOwn(value,"startSeason"))return null;
  }
  return terrain;
}

export function mapRecipeText(size,terrain) {
  const info=openingMetadata(terrain);
  if(!info||![300,450].includes(size))return "";
  const {version,...rest}=info;
  return JSON.stringify({kind:KIND,version,size,...rest});
}

export function parseMapRecipe(text) {
  if(typeof text!=="string"||!text.trim()||text.length>MAX_MAP_RECIPE_LENGTH)
    throw new RangeError("Invalid map recipe");
  const input=JSON.parse(text);
  const fields=input?.version===4?
    (Object.hasOwn(input,"noStartingSeeds")?[...FIELDS_V4,"noStartingSeeds"]:FIELDS_V4):
    input?.version===3?FIELDS_V3:input?.version===2?FIELDS_V2:FIELDS_V1;
  if(!input||typeof input!=="object"||Array.isArray(input)||
    Object.keys(input).length!==fields.length||!fields.every(key=>Object.hasOwn(input,key)))
    throw new RangeError("Invalid map recipe fields");
  const info=openingMetadata(input);
  if(input.kind!==KIND||!info||![300,450].includes(input.size))
    throw new RangeError("Invalid or unsupported map recipe");
  const {version,...rest}=info;
  return {kind:KIND,version,size:input.size,...rest};
}
