// Isolated MAP-03 candidate; no default recipe or save integration here.
export const RIDGE_GENERATOR=2;
export const RIDGE_HABITAT="wooded-ridge-valley";
const elements=Object.freeze({Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25});
const ztags=Object.freeze({transition:0,leftRidge:1,rightRidge:2,leftRootPocket:3,rightRootPocket:4,valley:5});
const clamp=(x,a,b)=>Math.min(b,Math.max(a,x));
function fnv(t){
  let h=2166136261;
  for(const x of new TextEncoder().encode(t))h=Math.imul(h^x,16777619);
  return h>>>0;
}
function rng(t){
  let x=fnv(t)||0xa511e9b3;
  return ()=>{x^=x<<13;x^=x>>>17;x^=x<<5;return (x>>>0)/4294967296;};
}
function bell(x,mid,r){
  const a=Math.max(0,1-Math.abs(x-mid)/r);
  return a*a*(3-2*a);
}
function stripCount(n,lo,hi){
  return Math.round((hi-lo)*n);
}
function packed(w,mineral){
  if(w<0||w>6||mineral<0||mineral>15||!Number.isInteger(w)||!Number.isInteger(mineral))throw new RangeError("illegal litter inventory");
  return ((mineral<<4)|w);
}
export function generateWoodedRidge(size,seed,species=elements,{opening=true}={}){
  if(size!==300&&size!==450)throw new RangeError("unsupported size");
  if(typeof seed!=="string"||!seed.trim()||seed.length>80)throw new RangeError("invalid terrain seed");
  const ids=["Empty","Wall","Water","Stone","Soil","Organic","Seed","TreeSeed"];
  if(!ids.every(x=>species[x]===elements[x]))throw new RangeError("unsupported game material mapping");
  const land=rng(seed+"/topology-ridge2"),bio=rng(seed+"/planting-ridge2");
  const middle=.46+.08*land(), ridgeL=.21+.037*land(),ridgeR=.753+.035*land();
  const ridgeLengthL=.048+.008*land(),ridgeLengthR=.048+.008*land();
  const phase=2*Math.PI*land();
  const pocketL=middle-.08,pocketR=middle+.08;
  const pocketHalf=.041+.003*land();
  const depthBonus=2+Math.floor(4*land());
  const valleyY=Math.round(size*(.564+.023*land()));
  const yL=valleyY-1-Math.floor(2*land()), yR=valleyY+1+Math.floor(2*land());
  const height=new Int16Array(size), depth=new Int16Array(size), zone=new Uint8Array(size);
  const cells=new Uint8Array(size*size*4),heat=new Int16Array(size*size);
  const groups=[[],[]], geos=[], placed=[];
  const ledger={liquid:0,soilWater:0,soilMinerals:0,litterWater:0,litterMinerals:0,grassSeeds:0,treeSeeds:0};
  const set=(x,y,s,a=0,b=0)=>{const i=(x*size+y)*4; cells[i]=s; cells[i+1]=a;cells[i+2]=b;};
  for(let x=0;x<size;x++){
    const u=x/(size-1), inL=Math.abs(u-pocketL)<=pocketHalf,inR=Math.abs(u-pocketR)<=pocketHalf;
    const exposedL=Math.abs(u-ridgeL)<=ridgeLengthL,exposedR=Math.abs(u-ridgeR)<=ridgeLengthR;
    if((inL||inR)&&(exposedL||exposedR))throw new RangeError("ridge pocket overlap");
    const j=inL?0:inR?1:-1, bare=exposedL||exposedR;
    const h0=valleyY-size*(.108*bell(u,ridgeL,.151)+.127*bell(u,ridgeR,.157))
      +size*.012*Math.sin(9*u+phase)*(1-bell(u,middle,.2));
    // Game-space y increases downwards. Level soil shelves have distinct heights,
    // while the surrounding organic-free slopes are real relief, not paint.
    const y=clamp(j===0?yL:j===1?yR:Math.round(h0),Math.round(size*.29),Math.round(size*.75));
    const t=bare?0:j>=0?Math.round(size*.093)+depthBonus:
      Math.max(4,Math.round(size*(.022+.033*bell(u,middle,.255))));
    height[x]=y;depth[x]=t;
    zone[x]=j===0?ztags.leftRootPocket:j===1?ztags.rightRootPocket:
      exposedL?ztags.leftRidge:exposedR?ztags.rightRidge:Math.abs(u-middle)<.19?ztags.valley:ztags.transition;
    if(j>=0)groups[j].push(x);
    const ambient=clamp(16+Math.floor((y-valleyY)/13),10,18);
    for(let py=0;py<size;py++){
      heat[x*size+py]=ambient;
      if(py===size-1){set(x,py,species.Wall);continue;}
      if(py<y)continue;
      if(py>=y+t){set(x,py,species.Stone);continue;}
      const layer=py-y;
      const wet=j>=0?(layer<3?4:5):(Math.abs(u-middle)<.19?3:2);
      const n=j>=0?(layer<6?6:4):(Math.abs(u-middle)<.19?4:3);
      set(x,py,species.Soil,n,wet);
      ledger.soilWater+=wet;ledger.soilMinerals+=n;
    }
  }
  for(let j=0;j<groups.length;j++){
    const cols=groups[j];
    if(cols.length<stripCount(size,0,.07))throw new RangeError("root pocket too narrow");
    for(const [g,x] of cols.entries()) {
      const top=height[x];
      const role=((g+3*j)%9);
      // Explicit purchases in the starting recipe, not natural reproduction.
      // Keep stable spaces between cohorts and use only literal moist Soil support.
      if(g===0||g===cols.length-1||!opening)continue;
      if(role===1){
        set(x,top-1,species.TreeSeed,30,0);ledger.treeSeeds++;
        placed.push({x,y:top-1,kind:"treeSeed"});
      }else if(role===3||role===7){
        set(x,top-1,species.Seed,30,0);ledger.grassSeeds++;
        placed.push({x,y:top-1,kind:"grassSeed"});
      }else if(role===5||(role===8&&bio()<.55)){
        const w=2,n=6;
        set(x,top-1,species.Organic,packed(w,n),0);
        ledger.litterWater+=w;ledger.litterMinerals+=n;
        placed.push({x,y:top-1,kind:"litter"});
      }
    }
    geos.push({left:cols[0],right:cols.at(-1),height:height[cols[0]],depth:depth[cols[0]]});
  }
  ledger.water=ledger.liquid+ledger.soilWater+ledger.litterWater;
  ledger.mineral=ledger.soilMinerals+ledger.litterMinerals+ledger.grassSeeds+ledger.treeSeeds;
  return {cells,heat,height,soilDepth:depth,zones:zone,pockets:geos,planted:placed,ledger,
    terrain:{generatorVersion:RIDGE_GENERATOR,environment:RIDGE_HABITAT,seed,simulationSeed:fnv(seed+"/simulation-init")}};
}
