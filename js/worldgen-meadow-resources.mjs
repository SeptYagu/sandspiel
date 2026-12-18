// One-time rain-fed upland resource profile. No runtime replenishment and no
// change to the geometry, liquid mask, seed positions, heat or initial fauna.
export function stockMeadow(w,size,S){
  const {cells,height,waterMask,ledger:l}=w,first=waterMask.indexOf(1),last=waterMask.lastIndexOf(1),band=Math.round(.06*size);
  const sides=[[0,first-1],[last+1,size-1]];
  function pocket(lo,hi,dir){
    const span=hi-lo+1,target=lo+span*dir;
    let anchor=null; // choose existing seed on an upland, not a new seed.
    for(let x=lo+Math.ceil(.2*span);x<=hi-Math.ceil(.2*span);x++){
      if((x<first?first-1-x:x-last-1)<band||cells[4*(x*size+height[x]-1)]!==S.Seed)continue;
      if(anchor===null || Math.abs(x-target)<Math.abs(anchor-target))anchor=x;
    }
    return [anchor??Math.round(target),Math.max(3,Math.round(span*.14))];
  }
  const p=[pocket(...sides[0],.45),pocket(...sides[1],.55)];
  for(let x=0;x<size;x++){
    const wet=!!waterMask[x],side=x<first?0:1,[lo,hi]=sides[side],span=hi-lo+1;
    const d=x<first?first-1-x:x-last-1,bank=!wet&&d<band;
    const [anchor,radius]=p[side],patch=!wet&&!bank&&Math.abs(x-anchor)<=radius;
    const crest=!wet&&(side===0?x-lo:hi-x)<.15*span;
    for(let y=height[x];y<size;y++){
      const i=4*(x*size+y),id=cells[i],dep=y-height[x];
      if(id!==S.Soil&&id!==S.Organic)break;
      const wasLitter=id===S.Organic;
      const w0=wasLitter?(cells[i+1]&15):cells[i+2],n0=wasLitter?(cells[i+1]>>4):cells[i+1];
      const water=Math.max(w0,wet||bank?6:patch?(dep<3?6:5):crest?(dep<3?2:4):(dep<3?4:5));
      const mineral=Math.max(n0,wet?6:bank||patch?(dep<3?9:7):crest?(dep<3?3:5):(dep<3?6:7));
      const addLitter=patch && !wasLitter && dep===0 && (x===anchor||Math.abs(x-anchor)%6<2);
      if(wasLitter){
        l.organicWater-=w0;l.organicMinerals-=n0;
      }else{l.soilWater-=w0;l.minerals-=n0;}
      if(wasLitter||addLitter){
        cells[i]=S.Organic;cells[i+1]=(mineral<<4)|water;cells[i+2]=0;
        if(addLitter)l.organicCells++;
        l.organicWater+=water;l.organicMinerals+=mineral;
      }else{
        cells[i+1]=mineral;cells[i+2]=water;l.soilWater+=water;l.minerals+=mineral;
      }
    }
  }
  return w;
}
