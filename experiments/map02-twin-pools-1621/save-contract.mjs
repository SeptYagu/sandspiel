// This adapter is only used by the isolated preview; production world
// creation, IndexedDB, the backup ABI and history are not modified.
import {formatBackup,parseBackup} from "../../js/world-backup.mjs";
import {normalizeTwin,TWIN} from "./prototype.mjs";
const known=x=>x?.version===2&&x.variant===TWIN;
export function formatPreviewBackup(name,snapshot,terrain){
  if(!known(terrain))return formatBackup(name,snapshot,terrain);
  const old=JSON.parse(formatBackup(name,snapshot));
  return JSON.stringify({...old,terrain:normalizeTwin(terrain)});
}
export function parsePreviewBackup(text){
  const original=parseBackup(text);
  const terrain=JSON.parse(text).terrain;
  if(!known(terrain))return original;
  // A valid snapshot may still be imported when its recipe is damaged.
  // Reconstruction needs separately validated recipe AND explicit request.
  try{return {...original,terrain:normalizeTwin(terrain)};}
  catch{return {...original,terrain:null};}
}
