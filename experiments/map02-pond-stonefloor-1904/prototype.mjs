// MAP-02 isolated geometry preview. Nothing in the live app imports this.
import {generateWorld as v1} from "../../js/worldgen.mjs";
import {generateFromRecipe as fromV1} from "../../js/worldgen-recipe.mjs";
export const TWIN = "terraced-twin-pools";
const clamp=(x,lo,hi)=>Math.min(hi,Math.max(lo,x));
function rng(seed) {
  let h=2166136261;
  for(const b of new TextEncoder().encode(seed))h=Math.imul(h^b,16777619);
  return ()=>{let x=h=(h+0x6d2b79f5)>>>0;x=Math.imul(x^x>>>15,x|1);x^=x+Math.imul(x^x>>>7,x|61);return ((x^x>>>14)>>>0)/4294967296;};
}
function cannot(x){throw new RangeError("Twin-pool recipe unavailable: "+x);}
export function normalizeTwin(value) {
  if(value?.version!==2||value.variant!==TWIN||value.environment!=="grassland"||
    typeof value.seed!=="string"||!value.seed.trim()||value.seed.length>80||
    !Number.isInteger(value.simulationSeed)||value.simulationSeed<0||value.simulationSeed>0xffffffff)cannot("invalid explicit recipe");
  return {version:2,environment:"grassland",variant:TWIN,seed:value.seed,simulationSeed:value.simulationSeed};
}
function depthsFor(volume,width,cap,tilt){
  if(volume<width||volume>width*cap)cannot("finite liquid does not meet shallow footprint");
  const d=new Int16Array(width);d.fill(1);
  // Fill proportionally to a shallow weighted cross-section, not by duplicating
  // liquid or by spilling unused budget. Geometry stream alone chooses tilt.
  const weights=Array.from({length:width},(_,i)=>Math.sin(Math.PI*(i+.5)/width)**1.3*(1+tilt*(i/(width-1)-.5)));
  for(let k=width;k<volume;k++){
    let best=-1, score=-1;
    for(let i=0;i<width;i++)if(d[i]<cap){
      const s=weights[i]/d[i];
      if(s>score){best=i;score=s;}
    }
    if(best<0)cannot("shallow capacity exhausted");
    d[best]++;
  }
  return d;
}
export function generateTwin(size, recipe, S){
  const info=normalizeTwin(recipe);
  const base=v1(size,info.seed,"grassland",S);
  const ground=Int16Array.from(base.height);const heat=base.heat.slice();
  const bankWidth=Math.ceil(size*.04),fade=Math.ceil(size*.054),cap=Math.floor(size*.065),
        minWidth=Math.ceil(size*.12),maxWidth=Math.floor(size*.25);
  const geo=rng(info.seed+"/twin-v2/geometry"), plant=rng(info.seed+"/twin-v2/seed-placement");
  const volumes=[Math.round(base.ledger.liquid*(.46+geo()*.08)),0];volumes[1]=base.ledger.liquid-volumes[0];
  if(base.ledger.seeds<2)cannot("needs two existing independent seed particles");
  const layout=[];
  for(let side=0;side<2;side++){
    const center=Math.round(size*(side===0?.235+.030*geo():.735+.030*geo()));
    const wid=clamp(Math.ceil(volumes[side]/Math.max(3,Math.floor(cap*.47))),minWidth,maxWidth);
    const lo=center-Math.floor(wid/2), hi=lo+wid-1;
    const line=clamp(Math.round((base.height[lo]+base.height[hi])/2)+(side===0?-1:1)*Math.ceil(size*.012),Math.ceil(size*.43),Math.floor(size*.69));
    const depth=depthsFor(volumes[side],wid,cap,(geo()-.5)*.58);
    if(lo-bankWidth-fade<=0||hi+bankWidth+fade>=size-1)cannot("pond buffer reaches world edge");
    if(side&&lo-bankWidth-fade<=layout[0].hi+bankWidth+fade)cannot("terrace buffers overlap");
    for(let i=lo;i<=hi;i++)ground[i]=line+depth[i-lo];
    // A dry shore at the liquid level is a real vertical Soil face, not an
    // open outlet or a floating strip. Blend only the exterior slopes.
    for(let dx=1;dx<=bankWidth+fade;dx++){
      for(const x of [lo-dx,hi+dx]){
        const mix=clamp((dx-bankWidth)/fade,0,1);
        ground[x]=Math.round(line+(base.height[x]-line)*mix);
      }
    }
    layout.push({lo,hi,line,volume:volumes[side],bankWidth});
  }
  const barrier=layout[1].lo-layout[0].hi-1;
  if(barrier<Math.ceil(size*.1))cannot("no real separating land");
  // A new bowl is real cut-and-fill, not deletion of bedrock. Balance the
  // total ground elevation by evenly grading the already dry outer terrain
  // and dry separating land, never touching any liquid component or moist
  // rooted bank. With column Soil thickness pinned, this conserves Stone.
  let balance=ground.reduce((sum,v,x)=>sum+v-base.height[x],0);
  const fillVolume=Math.abs(balance),direction=Math.sign(balance);
  const dry=Array.from({length:size},(_,x)=>x).filter(x=>x>1&&x<size-2&&
    layout.every(p=>x<p.lo-bankWidth||x>p.hi+bankWidth));
  while(balance!==0){
    let did=false;
    for(const x of dry){
      if(!balance)break;
      const y=ground[x]-direction;
      if(y<Math.floor(size*.35)||y>Math.floor(size*.74)||Math.abs(y-ground[x-1])>12||
         Math.abs(y-ground[x+1])>12) continue;
      ground[x]=y;balance-=direction;did=true;
    }
    if(!did)cannot("cannot balance finite bedrock without excessive grades");
  }
  const cells=new Uint8Array(base.cells.length);const waterMask=new Uint8Array(size);
  const set=(x,y,kind,a=0,b=0,clock=0)=>{const i=(x*size+y)*4;cells[i]=kind;cells[i+1]=a;cells[i+2]=b;cells[i+3]=clock;};
  const seeds=[];
  for(let x=0;x<size;x++){
    const old=base.height[x], next=ground[x];
    let layers=0;while(x*size+old+layers<(x+1)*size && base.cells[(x*size+old+layers)*4]===S.Soil)layers++;
    if(layers<3||next<3||next+layers>=size-1)cannot("column exceeds physical soil domain");
    cells.set(base.cells.subarray((x*size+old)*4,(x*size+old+layers)*4),(x*size+next)*4);
    for(let y=next+layers;y<size-1;y++)set(x,y,S.Stone);
    set(x,size-1,S.Wall);
    const pool=layout.find(t=>t.lo<=x&&x<=t.hi);
    if(pool){waterMask[x]=1;for(let y=pool.line;y<next;y++)set(x,y,S.Water);}
    const off=(x*size+old-1)*4;
    if(base.cells[off]===S.Seed)seeds.push({x,bytes:base.cells.slice(off,off+4)});
  }
  const remaining=[...seeds];const placed=new Set();
  const isBank=x=>0<x&&x<size-1&&!waterMask[x] &&
      cells[(x*size+ground[x])*4]===S.Soil && cells[(x*size+ground[x])*4+1]>0 &&
      cells[(x*size+ground[x])*4+2]>0&&heat[x*size+ground[x]]>0&&
      heat[x*size+ground[x]-1]>=3&&heat[x*size+ground[x]-1]<=42;
  const put=(x,s)=>{if(!isBank(x)||placed.has(x))cannot("improper real seed site");
    cells.set(s.bytes,(x*size+ground[x]-1)*4);placed.add(x);};
  // Reserve two existing real seeds for two perimeter banks. Column is
  // retained for all other original seeds whose site is still valid.
  for(const [side,p] of layout.entries()){
    const edge=side===0?p.lo-1:p.hi+1;
    const x=edge+(side===0?-1:1)*Math.floor(plant()*Math.min(4,bankWidth));
    let winner=0;
    for(let i=1;i<remaining.length;i++)if(Math.abs(remaining[i].x-x)<Math.abs(remaining[winner].x-x))winner=i;
    put(x,remaining.splice(winner,1)[0]);
  }
  const relocate=[];
  for(const seed of remaining)if(isBank(seed.x)&&!placed.has(seed.x))put(seed.x,seed);
  else relocate.push(seed);
  for(const seed of relocate){
    const tie=plant()>.5;
    const rest=Array.from({length:size},(_,i)=>i).filter(x=>isBank(x)&&!placed.has(x));
    rest.sort((a,b)=>Math.abs(a-seed.x)-Math.abs(b-seed.x)||(tie?a-b:b-a));
    if(!rest.length)cannot("no supported dry seed site");
    put(rest[0],seed);
  }
  return {cells,heat,height:ground,waterMask,ledger:{...base.ledger},terrain:info,
          audit:{layout,originalSeedColumns:seeds.map(s=>s.x),seedColumns:[...placed].sort((a,b)=>a-b),barrier,cap,fillVolume}};
}
export function generatePreview(size,recipe,S){
  if(recipe?.version===1)return fromV1(size,recipe,S);
  if(recipe?.version===2&&recipe.variant===TWIN)return generateTwin(size,recipe,S);
  cannot("unknown version or variant; do not regenerate");
}
export function newTwinRecipe(size,seed,S,simulationSeed){
  const base=v1(size,seed,"grassland",S);
  return normalizeTwin({version:2,environment:"grassland",variant:TWIN,seed,
                       simulationSeed:simulationSeed===undefined?base.terrain.simulationSeed:simulationSeed});
}
