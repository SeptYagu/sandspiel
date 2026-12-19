// Experimental initialization only: no imports from any live entry point.
import {generateWorld} from '../../js/worldgen.mjs';
export const S=Object.freeze({Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22});
function rng(tag){let h=2166136261;for(const b of new TextEncoder().encode(tag))h=Math.imul(h^b,16777619);return()=>{h=(Math.imul(h,1664525)+1013904223)>>>0;return h/4294967296}}
function allot(total,weights){
  const sum=weights.reduce((a,b)=>a+b,0);const raw=weights.map(v=>total*v/sum),n=raw.map(Math.floor);
  const remaining=total-n.reduce((a,b)=>a+b,0);
  raw.map((v,i)=>[v-n[i],i]).sort((a,b)=>b[0]-a[0]||a[1]-b[1]).slice(0,remaining).forEach(([,i])=>n[i]++);return n;
}
export function stock(N,seed){return generateWorld(N,seed,'grassland',S)}
export function zones(N,seed,arm,budget){
  if(!['B','C'].includes(arm)||![300,450].includes(N))throw Error('prototype supports B/C, 300/450 only');
  const rn=rng('z1/'+arm+'/land/'+seed),bio=rng('z1/'+arm+'/seed/'+seed);
  const scaled=(a,b)=>Math.round(N*(a+(b-a)*rn()));
  const phase=rn()*Math.PI*2, phase2=rn()*Math.PI*2;
  const lakes=[];
  function lake(center,width,line,leftBank,rightBank,tilt){
    const left=center-Math.floor(width/2);lakes.push({left,right:left+width-1,line,leftBank,rightBank,tilt});
  }
  if(arm==='B')lake(scaled(.43,.57),scaled(.19,.25),scaled(.54,.61),scaled(.099,.137),scaled(.091,.114),.60+rn()*.6);
  else{
    lake(scaled(.235,.30),scaled(.09,.14),scaled(.51,.545),scaled(.032,.048),scaled(.041,.058),.7+rn()*.6);
    lake(scaled(.685,.765),scaled(.105,.15),scaled(.59,.625),scaled(.038,.055),scaled(.031,.049),.65+rn()*.65);
  }
  const wet=new Uint8Array(N),bank=new Uint8Array(N),height=new Int16Array(N),lineAt=new Int16Array(N);
  const volumes=allot(budget.liquid,lakes.map(k=>(k.right-k.left+1)*(.9+rn()*.2)));
  for(const [j,k] of lakes.entries()){
    const width=k.right-k.left+1,vol=volumes[j];if(vol<width)throw Error('no finite water budget for basin width');
    const shell=allot(vol-width,Array.from({length:width},(_,i)=>{const u=(i+.5)/width;return .03+Math.sin(Math.PI*u)**1.4*(1+(k.tilt-1)*(2*u-1))}));
    for(let x=k.left;x<=k.right;x++){height[x]=k.line+1+shell[x-k.left];wet[x]=1;lineAt[x]=k.line}
    for(let x=k.left-k.leftBank;x<k.left;x++){bank[x]=1;height[x]=k.line}
    for(let x=k.right+1;x<=k.right+k.rightBank;x++){bank[x]=1;height[x]=k.line}
  }
  // Extend dry highlands smoothly from each shelf shoulder. Between terraces interpolate
  // their distinct base levels, with a ridge that has zero height and slope at each shoulder.
  const H=(x)=>.073+.017*Math.sin(2*Math.PI*x/N+phase)+.008*Math.cos(6*Math.PI*x/N+phase2);
  const left=k=>k.left-k.leftBank,right=k=>k.right+k.rightBank;
  const smooth=t=>{t=Math.max(0,Math.min(1,t));return t*t*(3-2*t)};
  for(let x=0;x<N;x++)if(!wet[x]&&!bank[x]){
    const k0=lakes[0],k1=lakes.at(-1);
    if(x<left(k0))height[x]=Math.round(k0.line-N*H(x)*smooth((left(k0)-x)/(.16*N)));
    else if(x>right(k1))height[x]=Math.round(k1.line-N*H(x)*smooth((x-right(k1))/(.16*N)));
    else{const u=(x-right(k0))/(left(k1)-right(k0));height[x]=Math.round(k0.line+(k1.line-k0.line)*smooth(u)-N*(.095+.014*Math.cos(4*Math.PI*u+phase))*Math.sin(Math.PI*u)**2)}
  }
  // Rebuild soil depth with an exact, finite amount of real soil (v1 grassland
  // has a mineral payload of 5 per soil cell; caller independently counts soil).
  const thick=allot(budget.soilCells-4*N,Array.from(height,(h,x)=>(bank[x]?1.4:wet[x]?1.05:.85)*(1+.12*Math.sin(2*Math.PI*x/N+phase2)))).map(v=>v+4);
  const cells=new Uint8Array(4*N*N),heat=new Int16Array(N*N);const idx=(x,y)=>4*(x*N+y);
  let water=0,mineral=0;
  for(let x=0;x<N;x++){
    const top=height[x],end=top+thick[x];if(top<=2||end>N-1)throw Error('substrate out of bounds');
    const temp=19-Math.floor((N*.58-top)*15/N);
    for(let y=0;y<N;y++){const i=idx(x,y);heat[i/4]=temp;
      if(y===N-1)cells[i]=S.Wall;else if(y>=end)cells[i]=S.Stone;
      else if(y>=top){const surface=y<top+3;
        const w=surface?(bank[x]?6:wet[x]?5:0):3,n=surface?(bank[x]?7:wet[x]?6:3):5;
        cells[i]=S.Soil;cells[i+1]=n;cells[i+2]=w;water+=w;mineral+=n;
      }else if(wet[x]&&y>=lineAt[x])cells[i]=S.Water;
    }
  }
  // Deep layers (>2 below surface) buffer spatial redistribution, never an
  // after-the-fact transfer of wet surface cells or whole stock columns.
  function balance(ch,total,goal,cap){
    let rem=goal-total;const sign=Math.sign(rem);for(let step=0;rem!==0&&step<cap;step++){
      const shift=Math.floor(rn()*N);
      for(let d=Math.max(...thick)-1;d>=3&&rem!==0;d--)for(let j=0;j<N&&rem!==0;j++){
        const x=(j+shift)%N;if(d>=thick[x])continue;const i=idx(x,height[x]+d)+ch;
        if(cells[i]+sign<0||cells[i]+sign>cap)continue;cells[i]+=sign;rem-=sign;
      }
    }if(rem!==0)throw Error('finite subsoil allocation infeasible');
  }
  balance(1,mineral,budget.minerals,7);balance(2,water,budget.soilWater,6);
  const ranks=Array.from({length:N},()=>bio());const placed=new Set();
  function plant(x){placed.add(x);const i=idx(x,height[x]-1);cells[i]=S.Seed;cells[i+1]=30}
  for(const k of lakes)for(const [a,b] of [[left(k),k.left-1],[k.right+1,right(k)]])plant(a+Math.floor(bio()*(b-a+1)));
  if(placed.size>budget.seeds)throw Error('insufficient founding seeds');
  const order=Array.from({length:N},(_,x)=>x).filter(x=>!wet[x]&&!placed.has(x)).sort((a,b)=>ranks[a]-ranks[b]||a-b);
  for(const x of order)if(placed.size<budget.seeds)plant(x);
  return {cells,heat,height}; // no live v1 metadata/ABI; not a saved world
}
