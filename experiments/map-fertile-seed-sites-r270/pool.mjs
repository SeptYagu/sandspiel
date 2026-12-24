// Optional finite init only. Retain literal liquid, geometry, heat, and opening
// plants exactly. Only existing Soil's true water byte may change.
export function prewetPool(world,size,S,mode){
  if(!["v1","bed","away"].includes(mode))throw RangeError("Unknown water allocation");
  const w={...world,cells:world.cells.slice(),ledger:{...world.ledger}};
  const {cells,height,waterMask}=w;
  const wet=[...waterMask.keys()].filter(x=>waterMask[x]===1);
  let required=0,added=0,filled=0,openBed=0;
  for(const x of wet){
    const i=4*(x*size+height[x]);if(cells[i]!==S.Soil||height[x]===0||cells[i-4]!==S.Water)throw Error("A proposed pool lacks literal Water above its Soil bottom");
    openBed++;
    for(let y=height[x];y<size;y++){
      const k=4*(x*size+y);if(cells[k]!==S.Soil)break;
      required+=6-cells[k+2];
    }
  }
  function addColumn(x){
    for(let y=height[x];y<size;y++){
      const k=4*(x*size+y);if(cells[k]!==S.Soil)break;
      const a=Math.min(required-added,6-cells[k+2]);if(a){cells[k+2]+=a;added+=a;filled++;}
      if(added===required)break;
    }
  }
  if(mode==="bed")for(const x of wet){addColumn(x);if(added===required)break;}
  if(mode==="away" && required){
    const distance=x=>Math.min(Math.abs(x-wet[0]),Math.abs(x-wet.at(-1)));
    const dry=[...waterMask.keys()].filter(x=>!waterMask[x]).sort((x,y)=>distance(y)-distance(x)||x-y);
    for(const x of dry){addColumn(x);if(added===required)break;}
  }
  if(mode!=="v1"&&added!==required)throw Error("Insufficient independent same-water control capacity");
  w.ledger.soilWater+=added;
  return {world:w,added,required,filled,openBed};
}
