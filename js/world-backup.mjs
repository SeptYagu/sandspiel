export const BACKUP_KIND="sandspiel-world-backup";
export const BACKUP_VERSION=1;
export const MAX_BACKUP_BYTES=3*1024*1024;
const ENVIRONMENTS=new Set(["grassland","wetland","mountain","desert"]);

function terrainMetadata(value) {
  const wet=value?.version===2 && value.environment==="grassland" && value.variant==="wet-bank-meadow";
  if(!value || (!wet && value.version!==1) || !ENVIRONMENTS.has(value.environment) ||
     typeof value.seed!=="string" || !value.seed.trim() || value.seed.length>80 ||
     !Number.isInteger(value.simulationSeed) || value.simulationSeed<0 || value.simulationSeed>0xffffffff) {
    return null;
  }
  return {version:value.version,...(wet?{variant:value.variant}:{}),environment:value.environment,seed:value.seed,simulationSeed:value.simulationSeed};
}
export function formatBackup(name,snapshot,terrain) {
  const header={kind:BACKUP_KIND,version:BACKUP_VERSION,name:String(name).trim().slice(0,60),snapshot};
  const info=terrainMetadata(terrain);
  return JSON.stringify(info?{...header,terrain:info}:header);
}
export function parseBackup(text) {
  if(typeof text!=="string" || !text.length || text.length>MAX_BACKUP_BYTES) throw new Error("Invalid backup size");
  const obj=JSON.parse(text);
  if(obj?.kind!==BACKUP_KIND || obj.version!==BACKUP_VERSION ||
     typeof obj.name!=="string" || typeof obj.snapshot!=="object" || !obj.snapshot) {
    throw new Error("Unsupported world backup");
  }
  return {name:obj.name.trim().slice(0,60),snapshot:obj.snapshot,terrain:terrainMetadata(obj.terrain)};
}
export function backupFilename(name) {
  const stem=String(name).trim().replace(/[^\p{L}\p{M}\p{N}_ -]/gu,"_").slice(0,48).trim()||"Sandspiel";
  return stem+".sandspiel.json";
}
