// Draft: discrete independent watersheds on existing grassland profile.
// Does not edit original world, does not create running water, does not change v1.
import {prewetPool} from './pool.mjs';
export function terraceCandidate(v1,n,S){
 const bed=prewetPool(v1,n,S,'bed').world;
 const {height:h}=v1;
 const dry={...v1,cells:v1.cells.slice(),waterMask:new Uint8Array(n),ledger:{...v1.ledger,liquid:0}};
 let dryW=0;const increments=[0],seedX=[];
 for(let x=0;x<n;x++){
  let add=0;
  for(let y=0;y<n;y++){
   const i=x*n+y,k=i*4;
   if(dry.cells[k]===S.Water){dry.cells[k]=S.Empty;continue;}
   if(dry.cells[k]===S.Seed)seedX.push(x);
   if(dry.cells[k]===S.Soil){
    const q=dry.cells[k+2]-(v1.waterMask[x]?1:0);
    if(q<0||q>6)throw Error('Original grassland Soil is invalid');
    dry.cells[k+2]=q;dryW+=q;add+=6-q;
   }
  }
  increments.push(increments.at(-1)+add);
 }
 dry.ledger.soilWater=dryW;
 const target=bed.ledger.liquid+bed.ledger.soilWater,need=target-dryW;
 const lo=Math.min(...h),hi=Math.max(...h),minWidth=Math.ceil(n*.025),minDepth=Math.ceil(n*.008),space=Math.ceil(n*.06);
 const list=[];
 for(let y=lo;y<hi;y++){
  let x=0;
  while(x<n){if(h[x]<=y){x++;continue;}const a=x;while(x<n&&h[x]>y)x++;const b=x-1;
   if(a===0||b===n-1||b-a+1<minWidth)continue;
   const span=h.slice(a,b+1),d=Math.max(...span)-y,vol=span.reduce((s,v)=>s+v-y,0);
   if(d<minDepth)continue;
   list.push({a,b,y,d,vol,wetIncrease:increments[b+1]-increments[a],seedDisplacements:seedX.filter(k=>k>=a&&k<=b).length});
  }
 }
 let best=null;
 for(let i=0;i<list.length;i++)for(let j=i+1;j<list.length;j++){
  const a=list[i],b=list[j];if(a.b+space>=b.a&&b.b+space>=a.a)continue;
  const delta=a.vol+b.vol+a.wetIncrease+b.wetIncrease-need;
  const displaced=a.seedDisplacements+b.seedDisplacements,small=Math.min(a.vol,b.vol);
  const score=[Math.abs(a.vol+b.vol-v1.ledger.liquid),Math.abs(delta),displaced,-small,a.a,b.a,a.y,b.y];
  if(!best||score.some((v,k)=>v<best.score[k]&&score.slice(0,k).every((v,l)=>v===best.score[l])))best={pair:[a,b].sort((x,y)=>x.a-y.a),delta,score};
 }
 if(!best||v1.ledger.liquid===0)return {world:bed,equal:bed,pair:[],fallback:true,seedMoves:[],equalWater:0,candidateWater:0,equalPaid:[],candidatePaid:[],score:null};
 const {pair,delta}=best;const moved=[];
 for(const b of pair){
  for(let x=b.a;x<=b.b;x++){
   dry.waterMask[x]=1;
   for(let y=b.y;y<h[x];y++){
    const k=(x*n+y)*4;
    if(dry.cells[k]===S.Seed){moved.push(x);dry.cells[k+1]=dry.cells[k+2]=0;}
    else if(dry.cells[k]!==S.Empty)throw Error('Real pool blocked by nonempty nonseed material');
    dry.cells[k]=S.Water;dry.ledger.liquid++;
   }
   for(let y=h[x];y<n;y++){const k=(x*n+y)*4;if(dry.cells[k]===S.Soil){dry.ledger.soilWater+=6-dry.cells[k+2];dry.cells[k+2]=6;}}
  }
 }
 const moves=[];
 for(const from of moved){
  const available=[...h.keys()].filter(x=>!dry.waterMask[x]&&dry.cells[4*(x*n+h[x]-1)]===S.Empty&&dry.cells[4*(x*n+h[x])]===S.Soil&&dry.cells[4*(x*n+h[x])+1]>0&&dry.cells[4*(x*n+h[x])+2]>0).sort((a,b)=>Math.abs(a-from)-Math.abs(b-from)||a-b);
  if(!available.length)throw Error('No actual dry seed support');const to=available[0],k=4*(to*n+h[to]-1);dry.cells[k]=S.Seed;dry.cells[k+1]=30;moves.push([from,to]);
 }
 const pairRaw=dry.ledger.liquid+dry.ledger.soilWater;
 if(pairRaw-target!==delta)throw Error('Water topology ledger mismatch');
 const common=Math.max(pairRaw,target);
 function pad(world,dose){
  const v={...world,cells:world.cells.slice(),ledger:{...world.ledger}};
  const cols=[...world.waterMask.keys()].filter(x=>world.waterMask[x]);
  const dist=x=>cols.length?Math.min(...cols.map(y=>Math.abs(y-x))):n;
  const order=[...h.keys()].filter(x=>!world.waterMask[x]).sort((a,b)=>dist(b)-dist(a)||a-b);
  let remain=dose;const paid=[];
  for(const x of order){if(!remain)break;for(let y=n-2;y>=h[x]+4;y--){const i=x*n+y,k=4*i;if(v.cells[k]!==S.Soil)continue;const old=v.cells[k+2],d=Math.min(remain,Math.max(0,6-old));if(!d)continue;v.cells[k+2]+=d;v.ledger.soilWater+=d;remain-=d;paid.push([i,old,v.cells[k+2]]);if(!remain)break;}}
  if(remain!==0||v.ledger.soilWater+v.ledger.liquid!==common)throw Error('Insufficient actual deep dry soil capacity for equal finite water');
  return {world:v,paid};
 }
 const a=pad(bed,common-target),b=pad(dry,common-pairRaw);
 return {world:b.world,equal:a.world,pair,fallback:false,seedMoves:moves,equalWater:common-target,candidateWater:common-pairRaw,equalPaid:a.paid,candidatePaid:b.paid,score:best.score,rawPairWater:pairRaw,originalBedWater:target};
}
