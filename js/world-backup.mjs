import {openingMetadata} from "./map-recipe-transfer.mjs";
export const BACKUP_KIND="sandspiel-world-backup";
export const BACKUP_VERSION=1;
export const SEASON_BACKUP_VERSION=2;
export const NO_STARTING_SEEDS_BACKUP_VERSION=3;
export const WET_SHORE_BACKUP_VERSION=4;
export const MAX_BACKUP_BYTES=3*1024*1024;

export function formatBackup(name,snapshot,terrain) {
  const info=openingMetadata(terrain);
  if((terrain?.version===2||terrain?.version===3||terrain?.version===4||
    Object.hasOwn(terrain??{},"noStartingSeeds")||Object.hasOwn(terrain??{},"wetShore"))&&!info)
    throw new Error("Invalid opening metadata");
  // An old app must decline a new-format backup rather than re-export one
  // after silently stripping the original opening recipe. The inner world
  // snapshot and all ordinary version 1 files retain their existing codecs.
  const version=info?.version===4?WET_SHORE_BACKUP_VERSION:
    info?.version===3?NO_STARTING_SEEDS_BACKUP_VERSION:
    info?.version===2?SEASON_BACKUP_VERSION:BACKUP_VERSION;
  const header={kind:BACKUP_KIND,version,name:String(name).trim().slice(0,60),snapshot};
  return JSON.stringify(info?{...header,terrain:info}:header);
}
export function parseBackup(text) {
  if(typeof text!=="string"||!text.length||text.length>MAX_BACKUP_BYTES)throw new Error("Invalid backup size");
  const obj=JSON.parse(text);
  if(obj?.kind!==BACKUP_KIND||![BACKUP_VERSION,SEASON_BACKUP_VERSION,NO_STARTING_SEEDS_BACKUP_VERSION,WET_SHORE_BACKUP_VERSION].includes(obj.version)||
     typeof obj.name!=="string"||typeof obj.snapshot!=="object"||!obj.snapshot) {
    throw new Error("Unsupported world backup");
  }
  const info=openingMetadata(obj.terrain);
  if(obj.version===WET_SHORE_BACKUP_VERSION){
    if(info?.version!==4)throw new Error("Unsupported world backup");
    return {name:obj.name.trim().slice(0,60),snapshot:obj.snapshot,terrain:info};
  }
  if(obj.terrain?.version===4||Object.hasOwn(obj.terrain??{},"wetShore"))throw new Error("Unsupported world backup");
  if((obj.version===NO_STARTING_SEEDS_BACKUP_VERSION&&info?.version!==3)||
     (obj.version!==NO_STARTING_SEEDS_BACKUP_VERSION&&(obj.terrain?.version===3||Object.hasOwn(obj.terrain??{},"noStartingSeeds")))||
     (obj.version===SEASON_BACKUP_VERSION&&info?.version!==2)||
     (obj.version===BACKUP_VERSION&&obj.terrain?.version===2))throw new Error("Unsupported world backup");
  return {name:obj.name.trim().slice(0,60),snapshot:obj.snapshot,terrain:info};
}
export function backupFilename(name) {
  const stem=String(name).trim().replace(/[^\p{L}\p{M}\p{N}_ -]/gu,"_").slice(0,48).trim()||"Sandspiel";
  return stem+".sandspiel.json";
}
