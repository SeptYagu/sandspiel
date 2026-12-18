// Portable bounded sparse sidecar. It is gameplay state, not an observation.
// Do not reinterpret a pre-v6 record that happens to contain the new field.
export const BANK_FORMAT=6;
const MAX_ENTRIES=8192;
const invalid=()=>{throw Error("Invalid shared-bed seed checkpoint");};
export function readSharedBed(format, words, size){
  if(format!==BANK_FORMAT){
    if(words!==undefined)invalid();
    return undefined;
  }
  if((size!==300&&size!==450)||!Array.isArray(words)||words.length%3||words.length>3*MAX_ENTRIES)invalid();
  let last=-1;
  for(let i=0;i<words.length;i+=3){
    for(let j=i;j<i+3;j++)if(!Number.isInteger(words[j])||words[j]<0||words[j]>0xffffffff)invalid();
    const [index,cell,lifetime]=[words[i],words[i+1],words[i+2]];
    if(index<=last||index>=size*size||index%size===0||index%size===size-1)invalid();
    const material=cell&255,a=(cell>>>8)&255,b=(cell>>>16)&255;
    const temperature=(lifetime<<16)>>16,birth=lifetime>>>16;
    if(temperature< -100||temperature>1400)invalid();
    if(material===19){if(!birth||a>100||(b&15)>6||(b>>>4)>14)invalid();}
    else if(material===23){if(birth||(a&15)>6||b>96)invalid();}
    else invalid();
    last=index;
  }
  return words;
}
// Map the WASM-owned copy to a JSON-safe list in a single synchronous snapshot.
export function captureSharedBed(u,size){
  const words=readSharedBed(BANK_FORMAT,Array.from(u.shared_bed_checkpoint()),size);
  return words.length?{sharedBed:words}:{};
}
export function restoreSharedBed(u,words){
  if(!u.restore_shared_bed_checkpoint(Uint32Array.from(words??[])))invalid();
}
