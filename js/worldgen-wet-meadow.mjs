// This optional v2 recipe runs only on new-world creation. No engine hooks.
export const WET_MEADOW="wet-bank-meadow";
function hash(s){
  let h=2166136261;
  for(const b of new TextEncoder().encode(s))h=Math.imul(h^b,16777619);
  return h>>>0;
}
function stream(seed,tag){
  let x=hash(seed+"/worldgen/2/"+tag);
  return ()=>{let t=x=(x+0x6d2b79f5)>>>0;t=Math.imul(t^t>>>15,t|1);t^=t+Math.imul(t^t>>>7,t|61);return ((t^t>>>14)>>>0)/4294967296;};
}
function interp(a,b,t){return a+(b-a)*t;}
function profile(u,points){
  for(let i=1;i<points.length;i++)if(u<=points[i][0]){
    const [x,a]=points[i-1],[y,b]=points[i];
    return interp(a,b,(u-x)/(y-x));
  }
  return points.at(-1)[1];
}
export function generateWetMeadow(size,seed,S){
  if(size!==300&&size!==450)throw RangeError("Unsupported size");
  if(typeof seed!=="string"||!seed.trim()||seed.length>80)throw RangeError("Invalid terrain seed");
  const terrain=stream(seed,"terrain"),soil=stream(seed,"soil"),litter=stream(seed,"litter"),plants=stream(seed,"grass"),others=stream(seed,"wood-fungi");
  const c=.36+.28*terrain(),l=.082+.042*terrain(),r=.08+.055*terrain();
  const left=c-l,right=c+r,base=.55+.09*terrain(),depth=.023+.014*terrain();
  const lbank=.095+.035*terrain(),rbank=.095+.035*terrain();
  const points=[[0,base-.043-.06*terrain()],[left-lbank,base-.017-.016*terrain()],[left,base],
    [c-.32*l,base+depth],[c+.25*r,base+depth],[right,base],[right+rbank,base-.017-.016*terrain()],
    [1,base-.045-.06*terrain()]];
  const h=new Int16Array(size),wet=new Uint8Array(size),cells=new Uint8Array(size*size*4),heat=new Int16Array(size*size);
  const level=Math.round(size*base),band=Math.round(.060*size);
  const ledger={liquid:0,soilWater:0,minerals:0,organicCells:0,organicWater:0,organicMinerals:0,biologicalWater:0,biologicalMinerals:0,seeds:0,treeSeeds:0,fungi:0};
  const set=(x,y,id,a=0,b=0)=>{const i=(x*size+y)*4;cells[i]=id;cells[i+1]=a;cells[i+2]=b;};
  for(let x=0;x<size;x++){
    const u=x/(size-1);
    h[x]=Math.round(size*profile(u,points));
    wet[x]=Number(h[x]>level);
  }
  const first=wet.indexOf(1),last=wet.lastIndexOf(1);
  if(first<=0||last>=size-1)throw Error("Unenclosed wet meadow");
  const shoreDistance=x=>x<first?first-1-x:x>last?x-last-1:0;
  const eligible=x=>!wet[x]&&shoreDistance(x)<band;
  const f0=terrain(),f1=terrain();
  for(let x=0;x<size;x++){
    const d=shoreDistance(x),inBank=eligible(x);
    const thickness=Math.round(size*(.086+.038*(1+Math.cos(2*Math.PI*(x/size+f0)))/2+.026*(1+Math.cos(4*Math.PI*(x/size+f1)))/2));
    const onLitter=inBank&&(d%8<3 || litter()<.16);
    const columnMineral=1+Number(soil()<.52);
    for(let y=0;y<size;y++){
      const rel=y-h[x],i=x*size+y;
      heat[i]=19-Math.floor((size*.58-h[x])*15/size);
      if(y===size-1)set(x,y,S.Wall);
      else if(rel>=thickness)set(x,y,S.Stone);
      else if(rel>=0){
        // Separate slope, fertilized dry-bank soil, lake sediment and wet litter.
        const water=wet[x]?5:inBank?(rel<5?5:4):d<2*band?3:1+Number(rel>thickness/2);
        const n=wet[x]?4:inBank?6:columnMineral+(d<2*band?2:0);
        if(rel===0&&onLitter){
          set(x,y,S.Organic,(n<<4)|water);ledger.organicCells++;ledger.organicWater+=water;ledger.organicMinerals+=n;
        }else{set(x,y,S.Soil,n,water);ledger.soilWater+=water;ledger.minerals+=n;}
      }else if(wet[x]&&y>=level){set(x,y,S.Water);ledger.liquid++;}
    }
  }
  const free=x=>cells[(x*size+h[x]-1)*4]===0;
  const seedAt=x=>{set(x,h[x]-1,S.Seed,30);ledger.seeds++;ledger.biologicalMinerals++;};
  for(const [edge,sign] of [[first-1,-1],[last+1,1]]){
    // A seed at each shore remains on real, moist substrate even for the driest draw.
    seedAt(edge);
    for(let j=2;j<band;j+=2+(plants()<.40?1:0))seedAt(edge+sign*j);
    for(const id of [S.Fungus,S.TreeSeed]){
      const offset=1+Math.floor(others()*(band-1));
      for(let k=0;k<band;k++){
        const x=edge+sign*((offset+k)%band);
        if(!free(x))continue;
        const ground=cells[(x*size+h[x])*4];
        if(id===S.Fungus&&ground!==S.Organic)continue;
        set(x,h[x]-1,id,id===S.Fungus?55:30,0);
        ledger.biologicalMinerals++; // structural mineral; rb reserves start at zero
        if(id===S.Fungus)ledger.fungi++;else ledger.treeSeeds++;
        break;
      }
    }
  }
  for(let x=1;x<size-1;x++){
    if(wet[x]||eligible(x)||x%3!==0)continue;
    if(plants()<(shoreDistance(x)<2*band ? .57 : .19))seedAt(x);
  }
  return {cells,heat,height:h,waterMask:wet,ledger,terrain:{version:2,seed,environment:"grassland",variant:WET_MEADOW,simulationSeed:hash(seed+"/simulation-init")}};
}
