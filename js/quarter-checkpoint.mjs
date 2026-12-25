// Internal payload codec verified against genuine native research snapshots: combines the existing strict format6
// shared-bed triple array with the sparse quarter-storage five-word rows.
// It is not yet wired to real save/load or a public format7 deployment.
export const QUARTER_FORMAT=7;
const QUARTER_PREFIX=0xffffffff;
const MAX_LIVE=4096;
const STRIDE=5;
const bad=()=>{throw Error("Invalid quarter seed checkpoint");};
const word=x=>Number.isInteger(x)&&x>=0&&x<=0xffffffff;

export function checkQuarterRows(rows,size){
  if((size!==300&&size!==450)||!Array.isArray(rows)||
      rows.length%STRIDE||rows.length/STRIDE>4*size*size)bad();
  for(let i=0;i<rows.length;i++)if(!word(rows[i]))bad();
  let last=-1,live=0,q=0;
  for(let i=0;i<rows.length;i+=STRIDE){
    const [key,meta,birth,shellQ,shellW]=rows.slice(i,i+STRIDE);
    if(key<=last||key>=4*size*size)bad();
    if(meta){
      const water=(meta>>>8)&255,energy=meta&255;
      if((meta>>>16)!==1||water>1||energy<12||energy>100||++live>MAX_LIVE)bad();
      q++;
    }else if(birth||(!shellQ&&!shellW))bad();
    q+=shellQ;last=key;
  }
  if(!Number.isSafeInteger(q)||q%4)bad();
  return rows;
}

// Keep the original existing triple-array readSharedBed(6,...) validator
// authoritative; the new payload does not reinterpret legacy bytes.
export function unpackQuarterCombined(words,size,readLegacy){
  if(!Array.isArray(words)||words.length<2||words[0]!==QUARTER_PREFIX||
      !word(words[1])||words[1]%3||words[1]>words.length-2)bad();
  const legacy=readLegacy(words.slice(2,2+words[1]),size);
  const quarter=checkQuarterRows(words.slice(2+words[1]),size);
  return {legacy,quarter};
}

export function packQuarterCombined(legacy,quarter,size,readLegacy){
  readLegacy(legacy,size);
  checkQuarterRows(quarter,size);
  return [QUARTER_PREFIX,legacy.length,...legacy,...quarter];
}

export const isQuarterCombined=words=>Array.isArray(words)&&words[0]===QUARTER_PREFIX;
