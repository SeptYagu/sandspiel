// Pure tick-zero inventory. Heights and ledger are independently recovered
// from the cell layout; neither seeded presence nor moisture proves sprouting.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
export const species = {Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
export const environments = ["grassland","wetland","mountain","desert"];
export function seeds(suite) {
  const n = suite === "baseline" ? 16 : 8;
  return Array.from({length:n}, (_,i) => "rw2-"+suite+"-"+String(i+1).padStart(2,"0"));
}
export const sha = bytes => createHash("sha256").update(bytes).digest("hex");
const ints16LE = array => {
  const out = Buffer.alloc(array.length*2);
  for(let i=0;i<array.length;i++) out.writeInt16LE(array[i],i*2);
  return out;
};
export function measure(w,size) {
  const {cells,heat,waterMask,height,terrain}=w;
  const get=(x,y)=>cells[(x*size+y)*4];
  const ledger={liquid:0,soilWater:0,minerals:0,seeds:0};
  let run=null,prev=-1,available=0,shoreContacts=0,shoreBeds=0;
  const patches=[];
  const end=()=>{if(run)patches.push(run);run=null;};
  for(let x=0;x<size;x++){
    let surface=-1,wet=false;
    for(let y=0;y<size;y++){
      const n=(x*size+y)*4,id=cells[n];
      if(surface<0 && [species.Soil,species.Sand,species.Stone,species.Wall].includes(id))surface=y;
      if(id===species.Water){wet=true;ledger.liquid++;}
      if(id===species.Seed)ledger.seeds++;
      if(id===species.Soil){ledger.minerals+=cells[n+1];ledger.soilWater+=cells[n+2];}
    }
    assert.equal(surface,height[x]);assert.equal(Number(wet),waterMask[x]);
    const j=x*size+surface,s=surface-1;
    const ground=get(x,surface),cover=get(x,s);
    const eligible=ground===species.Soil && cells[j*4+1]>0 && cells[j*4+2]>0 &&
      heat[j]>0 && heat[j-1]>=3 && heat[j-1]<=42 && (cover===0 || cover===species.Seed);
    if(eligible){
      available++;
      const touchesWaterAt=y=>[x-1,x+1].some(nx=>nx>=0&&nx<size&&get(nx,y)===species.Water);
      if(touchesWaterAt(s))shoreContacts++; // space a seed would occupy
      if(touchesWaterAt(surface))shoreBeds++; // directly wetted substrate
      if(!run||Math.abs(surface-prev)>1){end();run={start:x,last:x,seeds:0};}
      run.last=x;run.seeds+=Number(cover===species.Seed);
    }else end();
    prev=surface;
  }
  end();assert.deepEqual(ledger,w.ledger);
  const large=patches.filter(p=>p.seeds>0 && p.last-p.start+1>=Math.ceil(.02*size));
  const separated=[];
  for(const p of large)if(!separated.length||p.start-separated.at(-1).last-1>=Math.ceil(.025*size))separated.push(p);
  const {version,seed,environment,simulationSeed}=terrain;
  const digests=[sha(cells),sha(ints16LE(heat)),sha(ints16LE(height)),sha(waterMask),
     sha(JSON.stringify([ledger.liquid,ledger.soilWater,ledger.minerals,ledger.seeds])),
     sha(JSON.stringify([version,seed,environment,simulationSeed]))];
  return {digests,ledger,available,shoreContacts,shoreBeds,separated:separated.length,patches};
}
export function groupHash(rows) {
  return rows[0].digests.map((_,i)=>sha(rows.map(r=>r.digests[i]).join("\n")));
}
