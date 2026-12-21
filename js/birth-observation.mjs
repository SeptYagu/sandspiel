import { DAY_TICKS, validTicks } from "./observation-history.mjs";

export const BIRTH_OBSERVATION_DAYS=28;
export const GRASS_SEED_BIRTH_OBSERVATION_DAYS=56;
export function observationDay(tick) {
  return Math.floor((tick+DAY_TICKS/2)/DAY_TICKS);
}

// Optional, bounded local or exported checkpoint. The count is a measure
// since startedAt; missing history in an older save is never reconstructed.
function validateObservation(value,tick,days) {
  if(value===undefined)return undefined;
  if(!validTicks(tick)||!Array.isArray(value)||value.length<4||value.length>1+3*days||
     !validTicks(value[0])||value[0]>tick)throw Error("Invalid animal birth observation");
  const last=observationDay(tick);
  const first=Math.max(observationDay(value[0]),last-days+1);
  if(value.length!==1+3*(last-first+1))throw Error("Invalid animal birth observation length");
  for(let day=first,p=1;day<=last;day++,p+=3){
    if(value[p]!==day||!validTicks(value[p+1])||!validTicks(value[p+2]))throw Error("Invalid animal birth observation day");
  }
  return value.slice();
}

export function validateBirthObservation(value,tick) {
  return validateObservation(value,tick,BIRTH_OBSERVATION_DAYS);
}

export function validateGrassSeedBirths(value,tick) {
  try { return validateObservation(value,tick,GRASS_SEED_BIRTH_OBSERVATION_DAYS); }
  catch { throw Error("Invalid grass seed birth observation"); }
}

export function validateGrassGerminations(value,tick) {
  try { return validateBirthObservation(value,tick); }
  catch { throw Error("Invalid grass germination observation"); }
}
