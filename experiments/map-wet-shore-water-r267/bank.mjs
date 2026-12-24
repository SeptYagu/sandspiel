// Keep the actual already-saturated v1 pool bed. An optional additional
// finite bank water placement, with an equally funded remote control.
export function waterShore(bed,size,S,mode){
  if(!["bed","bank","remote"].includes(mode))throw RangeError("Unknown bank allocation");
  const w={...bed,cells:bed.cells.slice(),ledger:{...bed.ledger}};
  const {cells,height,waterMask}=w,wet=[...waterMask.keys()].filter(x=>waterMask[x]===1);
  const band=Math.round(.06*size); // original historical MAP01 actual bank width
  let required=0,added=0,filled=0;
  const distance=x=>x<wet[0]?wet[0]-1-x:x>wet.at(-1)?x-wet.at(-1)-1:0;
  const bank=wet.length?[...waterMask.keys()].filter(x=>!waterMask[x]&&distance(x)<band):[];
  for(const x of bank)for(let y=height[x];y<size;y++){
    const k=4*(x*size+y);if(cells[k]!==S.Soil)break;
    required+=6-cells[k+2];
  }
  function fill(x){
    for(let y=height[x];y<size;y++){
      const k=4*(x*size+y);if(cells[k]!==S.Soil)break;
      const a=Math.min(required-added,6-cells[k+2]);if(a){cells[k+2]+=a;added+=a;filled++;}
      if(added===required)break;
    }
  }
  if(mode==="bank")for(const x of bank){fill(x);if(added===required)break;}
  if(mode==="remote"&&required){
    const far=[...waterMask.keys()].filter(x=>!waterMask[x]&&distance(x)>=band).sort((a,b)=>distance(b)-distance(a)||a-b);
    for(const x of far){fill(x);if(added===required)break;}
  }
  if(mode!=="bed"&&added!==required)throw Error("Insufficient equally funded remote soil for fixed request");
  w.ledger.soilWater+=added;
  return {world:w,added,required,filled,bank};
}
