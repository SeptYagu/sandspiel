// Test-only established producer opening, without changing the runtime engine.
// Half of the routinely germination-ready v1 opening Seed positions are instead
// genuine age-zero Plant individuals with the ordinary post-emergence registers.
import {generateWorld} from "../../js/worldgen.mjs";
import {openingSeason} from "../../js/opening-season.mjs";
export const profile="young-meadow-half-1";

export function generateYoungOpening(size,seed,environment,season,species){
  const original=generateWorld(size,seed,environment,species);
  const {heatOffset,tick}=openingSeason(season);
  const heat=Int16Array.from(original.heat,t=>t+heatOffset);
  const cells=original.cells.slice(), chosen=[], eligible=[], allOpening=[];
  for(let x=0;x<size;x++){
    const y=original.height[x]-1;
    const i=(x*size+y)*4;
    if(cells[i]!==species.Seed)continue;
    allOpening.push({x,y});
    // Opening v1 seeds have no packed reserves or earlier age. Nothing here
    // may be applied to a saved world, stacked seed, cover, or invalid site.
    if(cells[i+1]!==30||cells[i+2]!==0||cells[i+3]!==0||
       cells[i+4]!==species.Soil||original.waterMask[x]||y<1||cells[i-4]!==species.Empty)
      throw new Error("Unexpected initial biology; not a v1 supported opening Seed");
    // The stock ready gate needs mild 3–42C, a thawed bed and positive water
    // and mineral stock. Reserve one remaining bed unit of each in this F0
    // setup; never do it to dry, cold or exactly exhausted future seedlings.
    if(heat[i/4]<3||heat[i/4]>42||heat[i/4+1]<=0||
       cells[i+5]<2||cells[i+6]<2) continue;
    eligible.push({x,y});
  }
  for(let k=0;k<eligible.length;k+=2){
    const {x,y}=eligible[k],i=(x*size+y)*4;
    const bedBefore=Array.from(cells.subarray(i+4,i+8));
    if(bedBefore[1]<2||bedBefore[2]<2||cells[i]!==species.Seed)
      throw new Error("Conservative ready opening unexpectedly changed");
    cells[i+5]--; // one Soil structural donor reserve N to the living grass reserve
    cells[i+6]--; // one physical stored W unit to the living grass
    const bedAfter=Array.from(cells.subarray(i+4,i+8));
    // The actual Seed's existing one structural N becomes the new Plant's
    // same one structural N. One W and one N from the bed are its own packed
    // reserves. Energy 55 is the ordinary stock emergence result, not a feed.
    cells.set([species.Plant,55,0x11,0],i);
    chosen.push({x,y,bedBefore,bedAfter});
  }
  return {
    stock:{...original,heat,tick},
    amended:{...original,cells,heat:heat.slice(),tick},
    // Metadata belongs to the experiment only; not yet a product recipe/format.
    receipt:{profile,eligible,chosen,allOpening,seed,environment,season}
  };
}
