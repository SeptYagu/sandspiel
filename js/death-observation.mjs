import {validTicks} from "./observation-history.mjs";
import {BIRTH_OBSERVATION_DAYS, observationDay} from "./birth-observation.mjs";

export const DEATH_ROW_WIDTH=11;

// Keep separate coverage and data from births so a v259 local world never
// implies that any period before this counter existed was measured.
export function validateDeathObservation(value,tick) {
  if(value===undefined)return undefined;
  if(!validTicks(tick)||!Array.isArray(value)||value.length<1+DEATH_ROW_WIDTH||
     value.length>1+DEATH_ROW_WIDTH*BIRTH_OBSERVATION_DAYS||!validTicks(value[0])||value[0]>tick){
    throw Error("Invalid animal death observation");
  }
  const last=observationDay(tick);
  const first=Math.max(observationDay(value[0]),last-BIRTH_OBSERVATION_DAYS+1);
  if(value.length!==1+DEATH_ROW_WIDTH*(last-first+1))throw Error("Invalid animal death observation length");
  for(let day=first,p=1;day<=last;day++,p+=DEATH_ROW_WIDTH){
    if(value[p]!==day)throw Error("Invalid animal death observation day");
    for(let i=1;i<DEATH_ROW_WIDTH;i++)if(!validTicks(value[p+i]))throw Error("Invalid animal death observation count");
  }
  return value.slice();
}
