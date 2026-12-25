// Pure, opt-in grassland basin planning; no default-world or saved-recipe mutation.
// These opening computations preserve the validated R266/R275/R279/R280 mechanisms.
// Do not interpret experimental candidate geometry as a released ecological default.
const invariant=(condition,message='Invalid finite basin geometry')=>{if(!condition)throw new RangeError(message);};
const equal=(a,b)=>invariant(a===b,"Inconsistent finite basin ledger");
// Optional finite init only. Retain literal liquid, geometry, heat, and opening
// plants exactly. Only existing Soil's true water byte may change.
function prewetPool(world,size,S,mode){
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

// Draft: discrete independent watersheds on existing grassland profile.
// Does not edit original world, does not create running water, does not change v1.
function terraceCandidate(v1,n,S,bed){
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

// Physical basin-pair ranking within the actual old pair's equal-W allowance.
// No new terrain material, no extra W budget or artificial shore wall.
function balancedPair(v1,n,S,old,remote,heatOffset){
 const {height:h}=v1;
 const dry={...v1,cells:v1.cells.slice(),waterMask:new Uint8Array(n),ledger:{...v1.ledger,liquid:0}};
 let dryW=0;const inc=[0],seedX=[];
 for(let x=0;x<n;x++){
  let add=0;for(let y=0;y<n;y++){
   const k=4*(x*n+y),id=dry.cells[k];
   if(id===S.Water){dry.cells[k]=S.Empty;continue;}
   if(id===S.Seed)seedX.push(x);
   if(id===S.Soil){const v=dry.cells[k+2]-(v1.waterMask[x]?1:0);invariant(v>=0&&v<=6);dry.cells[k+2]=v;dryW+=v;add+=6-v;}
  }inc.push(inc.at(-1)+add);
 }
 dry.ledger.soilWater=dryW;
 const common=remote.stock.water;
 if(old.allocation.fallback)return {alias:true,reason:'preserved previous natural fallback',oldRisk:null,newRisk:null};
 equal(old.basins.length,2);invariant(common>=old.stock.water);
 const warm=i=>v1.heat[i]+heatOffset>0,soil=i=>i>=0&&i<n*n&&dry.cells[4*i]===S.Soil;
 function rim(a,b,level){
  const first=new Set(),outer=new Set(),side=new Set();
  for(const [x,xx]of [[a,a-1],[b,b+1]])for(let y=level;y<n;y++){
   const i=x*n+y,j=xx*n+y;
   if(y>=h[x]&&!(soil(i)&&warm(i)))continue;
   if(soil(j)&&warm(j)){first.add(j);if(y<h[x])side.add(j);}
  }
  for(const i of first){const x=Math.floor(i/n),y=i%n;for(const [xx,yy]of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(xx>=0&&xx<n&&yy>=0&&yy<n&&(xx<a||xx>b)){
   const j=xx*n+yy;if(soil(j)&&warm(j)&&!first.has(j))outer.add(j);
  }}
  const target=new Set([...first,...outer]);const dose=[...first].reduce((s,i)=>s+Math.max(0,5-dry.cells[4*i+2]),0)+[...outer].reduce((s,i)=>s+Math.max(0,4-dry.cells[4*i+2]),0);
  return {dose,target,first:first.size,outer:outer.size,side:side.size};
 }
 const list=[];
 for(let y=Math.min(...h);y<Math.max(...h);y++){
  let x=0;while(x<n){
   if(h[x]<=y){x++;continue;}const a=x;while(x<n&&h[x]>y)x++;const b=x-1;
   if(a===0||b===n-1||b-a+1<Math.ceil(n*.025))continue;
   const span=h.slice(a,b+1),d=Math.max(...span)-y,vol=span.reduce((s,u)=>s+u-y,0);
   if(d<Math.ceil(n*.008))continue;
   const q=rim(a,b,y);
   list.push({a,b,y,d,vol,wetIncrease:inc[b+1]-inc[a],seedDisplacements:seedX.filter(k=>k>=a&&k<=b).length,...q});
  }
 }
 const space=Math.ceil(n*.06),oldVol=old.stock.liquid;
 const prior=old.basins.map(p=>{const v=list.find(x=>x.a===p.x0&&x.b===p.x1&&x.y===p.level);invariant(v&&v.vol===p.area);return v;});
 const ratio=(a,b)=>a.dose*b.vol>=b.dose*a.vol?a:b;
 const ord=(a,b)=>a.dose*b.vol-b.dose*a.vol;
 const risk=p=>{const w=ratio(...p);return {numerator:w.dose,denominator:w.vol,pores:p.map(v=>[v.dose,v.vol,v.first,v.outer,v.side])};};
 const oldRisk=risk(prior);let best=null,eligible=0;
 for(let i=0;i<list.length;i++)for(let j=i+1;j<list.length;j++){
  const a=list[i],b=list[j];if(a.b+space>=b.a&&b.b+space>=a.a)continue;
  const literal=a.vol+b.vol,raw=dryW+literal+a.wetIncrease+b.wetIncrease;
  if(literal<oldVol||raw>common)continue;
  eligible++;const w=ratio(a,b);const combined={dose:a.dose+b.dose,vol:literal};
  const key=[-Math.min(a.vol,b.vol),a.seedDisplacements+b.seedDisplacements,literal-oldVol,common-raw,a.a,b.a,a.y,b.y];
  const lex=(l,r)=>l.some((v,k)=>v<r[k]&&l.slice(0,k).every((x,i)=>x===r[i]));
  if(!best||ord(w,best.w)<0||(ord(w,best.w)===0&&(ord(combined,best.combined)<0||(ord(combined,best.combined)===0&&lex(key,best.key)))))best={pair:[a,b].sort((x,y)=>x.a-y.a),w,combined,key,raw};
 }
 invariant(best&&eligible>0,'old prior pair itself must be feasible');
 const {pair,raw}=best,newRisk=risk(pair);
 invariant(newRisk.numerator*oldRisk.denominator<=oldRisk.numerator*newRisk.denominator);
 const same=pair.every((p,i)=>p.a===prior[i].a&&p.b===prior[i].b&&p.y===prior[i].y);
 // No geometry gain => exact actual old equal-W remote alias, not an unnecessary new run.
 if(same||newRisk.numerator*oldRisk.denominator===oldRisk.numerator*newRisk.denominator)return {alias:true,reason:'no strict worst physical ratio improvement',oldRisk,newRisk:oldRisk,eligible};
 for(const b of pair)for(let x=b.a;x<=b.b;x++){
  dry.waterMask[x]=1;
  for(let y=b.y;y<h[x];y++){const k=(x*n+y)*4;if(dry.cells[k]===S.Seed){dry.cells[k+1]=dry.cells[k+2]=0;}else equal(dry.cells[k],S.Empty);dry.cells[k]=S.Water;dry.ledger.liquid++;}
  for(let y=h[x];y<n;y++){const k=(x*n+y)*4;if(dry.cells[k]===S.Soil){dry.ledger.soilWater+=6-dry.cells[k+2];dry.cells[k+2]=6;}}
 }
 const displaced=seedX.filter(x=>dry.waterMask[x]);const moves=[];
 for(const from of displaced){
  const available=[...h.keys()].filter(x=>!dry.waterMask[x]&&dry.cells[4*(x*n+h[x]-1)]===S.Empty&&dry.cells[4*(x*n+h[x])]===S.Soil&&dry.cells[4*(x*n+h[x])+1]>0&&dry.cells[4*(x*n+h[x])+2]>0).sort((a,b)=>Math.abs(a-from)-Math.abs(b-from)||a-b);
  invariant(available.length);const to=available[0],k=4*(to*n+h[to]-1);dry.cells[k]=S.Seed;dry.cells[k+1]=30;moves.push([from,to]);
 }
 equal(dry.ledger.liquid+dry.ledger.soilWater,raw);
 const wet=[...h.keys()].filter(x=>dry.waterMask[x]),shore=new Set(pair.flatMap(v=>[...v.target]));const dose=common-raw,paid=[];
 const dist=x=>Math.min(...wet.map(y=>Math.abs(x-y)));
 const order=[...h.keys()].filter(x=>!dry.waterMask[x]).sort((a,b)=>dist(b)-dist(a)||a-b);
 let remaining=dose;for(const x of order){if(!remaining)break;for(let y=n-2;y>=h[x]+4;y--){const i=x*n+y,k=4*i;if(!soil(i)||!warm(i)||shore.has(i))continue;const old=dry.cells[k+2],add=Math.min(remaining,6-old);if(add){dry.cells[k+2]+=add;dry.ledger.soilWater+=add;remaining-=add;paid.push([i,old,old+add]);}if(!remaining)break;}}
 equal(remaining,0);equal(dry.ledger.liquid+dry.ledger.soilWater,common);
 return {alias:false,world:dry,pair:pair.map(({a,b,y,d,vol})=>({a,b,y,d,vol})),oldRisk,newRisk,eligible,raw,dose,paid,moves};
}

// Actual connected horizontal pool descriptions. The returned plan is opening
// data only, with no v1 terrain descriptor being passed off as another recipe.
function physicalBasins(w,n,S){
 const out=[];let x=0;
 while(x<n){
  if(!w.waterMask[x]){x++;continue;}
  const a=x;while(x<n&&w.waterMask[x])x++;const b=x-1;
  const first=Array.from({length:n},(_,y)=>w.cells[4*(a*n+y)]).findIndex(id=>id===S.Water);
  invariant(first>=0&&a>0&&b<n-1);let area=0,depth=0;
  for(let col=a;col<=b;col++){
   invariant(w.height[col]>first&&w.cells[4*(col*n+w.height[col]) ]===S.Soil);
   for(let y=first;y<w.height[col];y++){equal(w.cells[4*(col*n+y)],S.Water);area++;}
   depth=Math.max(depth,w.height[col]-first);
  }
  out.push({x0:a,x1:b,level:first,area,depth});
 }return out;
}
function initialWater(w){return w.ledger.liquid+w.ledger.soilWater;}
function finiteShoulders(pair,n,S,basins,fallback,heatOffset){
 const {cells,height,waterMask}=pair,wet=new Set([...waterMask.keys()].filter(x=>waterMask[x])),active=basins.length===2&&!fallback,targets=new Map(),shore=[];
 const warm=i=>pair.heat[i]+heatOffset>0,soil=i=>i>=0&&i<n*n&&cells[4*i]===S.Soil;
 if(active)for(const b of basins){
  const first=new Set(),waterFace=new Set();
  for(let x=b.x0;x<=b.x1;x++)for(let y=0;y<n;y++){
   const i=x*n+y,id=cells[4*i];
   if(id!==S.Water&&!(id===S.Soil&&cells[4*i+2]===6&&warm(i)))continue;
   for(const xx of [x-1,x+1])if(xx>=0&&xx<n&&!wet.has(xx)){
    const j=xx*n+y;if(!soil(j)||!warm(j))continue;
    first.add(j);if(id===S.Water)waterFace.add(j);
   }
  }
  const outer=new Set();for(const i of first){
   const x=Math.floor(i/n),y=i%n;
   for(const [xx,yy]of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(xx>=0&&xx<n&&yy>=0&&yy<n&&!wet.has(xx)){
    const j=xx*n+yy;if(soil(j)&&warm(j)&&!first.has(j))outer.add(j);
   }
  }
  invariant([...first,...outer].every(i=>!targets.has(i)));
  for(const i of first)targets.set(i,5);for(const i of outer)targets.set(i,4);
  shore.push({area:b.area,first:[...first].sort((a,b)=>a-b),outer:[...outer].sort((a,b)=>a-b),waterFace:[...waterFace].sort((a,b)=>a-b),sideDeficit:[...first].filter(i=>cells[4*i+2]<5).length,dose:[...first].reduce((s,i)=>s+Math.max(0,5-cells[4*i+2]),0)+[...outer].reduce((s,i)=>s+Math.max(0,4-cells[4*i+2]),0)});
 }
 const rim={...pair,cells:cells.slice(),ledger:{...pair.ledger}},remote={...pair,cells:cells.slice(),ledger:{...pair.ledger}},payments=[],far=[];
 let dose=0;for(const [i,t]of [...targets].sort((a,b)=>a[0]-b[0])){
  invariant(soil(i)&&!wet.has(Math.floor(i/n))&&warm(i));const old=rim.cells[4*i+2],v=Math.max(old,t);if(v>old){rim.cells[4*i+2]=v;dose+=v-old;payments.push([i,old,v]);}
 }
 equal(shore.reduce((s,b)=>s+b.dose,0),dose);
 const dist=x=>wet.size?Math.min(...[...wet].map(y=>Math.abs(y-x))):n;
 const xs=[...height.keys()].filter(x=>!waterMask[x]).sort((a,b)=>dist(b)-dist(a)||a-b);
 let left=dose;for(const x of xs){if(!left)break;for(let y=n-2;y>=height[x]+4;y--){
  const i=x*n+y;if(!soil(i)||!warm(i)||targets.has(i))continue;
  const old=remote.cells[4*i+2],add=Math.min(left,6-old);if(add){remote.cells[4*i+2]+=add;left-=add;far.push([i,old,old+add]);}if(!left)break;
 }}
 equal(left,0);equal(far.reduce((s,p)=>s+p[2]-p[1],0),dose);
 rim.ledger.soilWater+=dose;remote.ledger.soilWater+=dose;
 equal(initialWater(rim),initialWater(remote));
 return {rim,remote,dose,shore,payments,far};
}
function checkBase(base,size,S,temperatureOffset){
 invariant([300,450].includes(size)&&base&&base.terrain?.version===1&&base.terrain.environment==='grassland','Basin plans currently support exact v1 grassland inputs');
 invariant(base.cells instanceof Uint8Array&&base.cells.length===size*size*4&&base.height.length===size&&base.heat.length===size*size&&base.waterMask.length===size);
 invariant(Number.isInteger(temperatureOffset),'A finite integer opening temperature offset is required');
 invariant(['Empty','Wall','Sand','Water','Stone','Seed','Soil'].every(k=>Number.isInteger(S[k])));
}
function opening(w){
 // Never return a v1 terrain identifier for modified geometry. A caller
 // must explicitly adopt and version a draft recipe before saving it.
 const {terrain,...data}=w;return data;
}
/** Exact one-time existing-pool Soil-water plan; the v1 input is untouched. */
export function planPoolBed(base,size,S){
 checkBase(base,size,S,0);
 const q=prewetPool(base,size,S,'bed');
 return {baseTerrain:{...base.terrain},draftRecipe:'pool-bed-water-v0',opening:opening(q.world),addedWater:q.added,filledSoilCells:q.filled};
}
/** Reusable explicitly opt-in opening plans; no default or save integration. */
export function planFiniteBasinOpenings(base,size,S,{temperatureOffset=0}={}){
 checkBase(base,size,S,temperatureOffset);
 const bed=prewetPool(base,size,S,'bed').world,reference=terraceCandidate(base,size,S,bed),pair=reference.world,basins=physicalBasins(pair,size,S);
 const q=finiteShoulders(pair,size,S,basins,reference.fallback,temperatureOffset);
 const old={basins,stock:{liquid:pair.ledger.liquid,water:initialWater(pair)},allocation:{fallback:reference.fallback}};
 const remote={stock:{water:initialWater(q.remote)}};
 const balanced=balancedPair(base,size,S,old,remote,temperatureOffset);
 const selected=balanced.alias?q.remote:balanced.world;
 equal(initialWater(selected),initialWater(q.remote));equal(selected.ledger.minerals,pair.ledger.minerals);equal(selected.ledger.seeds,pair.ledger.seeds);
 return {baseTerrain:{...base.terrain},draftRecipe:'finite-balanced-basins-v0',
  openings:{bed:opening(bed),pair:opening(pair),rim:opening(q.rim),remote:opening(q.remote),balanced:opening(selected)},
  metrics:{fallback:reference.fallback,referenceSeedMoves:reference.seedMoves,referenceBasins:basins,addedShoulderWater:q.dose,shore:q.shore,rimPaid:q.payments,remotePaid:q.far,
  balancedAlias:balanced.alias?'remote':null,balancedRiskBefore:balanced.oldRisk,balancedRiskAfter:balanced.newRisk,balancedSeedMoves:balanced.moves??[],balancedBasins:physicalBasins(selected,size,S),balancedPaid:balanced.alias?q.far:balanced.paid}};
}

// The already finite balanced recipe's extra paid deep-soil water is available
// when opening a producer-focused world. Use exactly those original receipts.
function prioritizeSeedbedsFromReference(ref,source,size,S,offset=0,targetWater=5){
 invariant(targetWater===4||targetWater===5,"Unknown seedbed water target");
 const w={...ref,cells:ref.cells.slice(),ledger:{...ref.ledger}},target=[];
 const cells=w.cells;
 // Actual germination uses exactly one W from an existing warm fertile soil bed.
 // Restore the existing remote deep-soil *extra* toward real seedbeds, not original pore water.
 // One unit to all qualifying beds before a second unit; stable geometry order, no outcome selection.
 let available=0;const donorIds=new Set();
 for(const [i,old,newValue]of source){
  invariant(!donorIds.has(i)&&cells[i*4]===S.Soil&&cells[i*4+2]===newValue&&old<newValue&&newValue<=6);
  invariant(i%size>=w.height[Math.floor(i/size)]+4&&!w.waterMask[Math.floor(i/size)]);donorIds.add(i);available+=newValue-old;
 }
 for(let i=0;i<size*size;i++){
  if(cells[i*4]!==S.Seed||i%size+1>=size)continue;const j=i+1,k=j*4;
  if(cells[k]!==S.Soil||cells[k+1]===0||cells[k+2]===0||w.heat[j]+offset<=0||cells[k+2]>=targetWater)continue;
  invariant(!donorIds.has(j));
  target.push({i:j,before:cells[k+2],after:cells[k+2]});
 }
 let spent=0;
 // Equal priority across the actual existing seedbeds. No seed moved or created.
 while(spent<available){
  let used=0;for(const q of target){if(spent===available)break;if(q.after>=targetWater)continue;q.after++;spent++;used++;}
  if(!used)break;
 }
 const receipts=[];let left=spent;
 for(const [i,old,newValue]of [...source].reverse()){
  if(!left)break;const take=Math.min(left,newValue-old);cells[i*4+2]-=take;left-=take;receipts.push([i,newValue,newValue-take,old]);
 }
 invariant(left===0);
 let got=0;for(const q of target){const k=q.i*4+2;cells[k]=q.after;got+=q.after-q.before;}
 invariant(got===spent&&receipts.reduce((a,r)=>a+r[1]-r[2],0)===spent);
 return {opening:w,draftRecipe:'finite-balanced-basins-seedbed-v0',
  metrics:{originalRemoteBurden:available,waterTransferred:spent,donorReceipts:receipts,seedbedReceipts:target.filter(q=>q.after>q.before).map(q=>[q.i,q.before,q.after])}};
}

/** Optional same-basin preparation; the default V1 world and save recipe are unchanged. */
export function planFiniteBasinSeedbeds(base,size,S,{temperatureOffset=0,targetWater=5}={}){
 const plan=planFiniteBasinOpenings(base,size,S,{temperatureOffset});
 const result=prioritizeSeedbedsFromReference(plan.openings.balanced,plan.metrics.balancedPaid,size,S,temperatureOffset,targetWater);
 return {baseTerrain:plan.baseTerrain,...result};
}

/** Versioned wet-meadow opening, derived from the measured R274 nearwet arm.
 * The caller adopts it explicitly. Only finite initial water and mineral
 * stores of existing Soil change; terrain, seeds and heat do not move. */
export function planWetShoreMeadow(base,size,S){
  const plan=planPoolBed(base,size,S);
  const w=plan.opening, {height,waterMask,cells,ledger}=w;
  const hasPond=waterMask.some(Boolean);
  let minerals=0,water=0;
  if(hasPond){
    const seeded=x=>x>=0&&x<size&&!waterMask[x]&&cells[4*(x*size+height[x]-1)]===S.Seed;
    for(let x=0;x<size;x++){
      if(waterMask[x]||![x-1,x,x+1].some(seeded))continue;
      for(let dy=0;dy<3&&height[x]+dy<size;dy++){
        const i=4*(x*size+height[x]+dy);
        if(cells[i]!==S.Soil||cells[i+2]===0||cells[i+1]>=9)continue;
        minerals+=9-cells[i+1];water+=6-cells[i+2];
        cells[i+1]=9;cells[i+2]=6;
      }
    }
  }
  ledger.minerals+=minerals;ledger.soilWater+=water;
  return {opening:w,addedPoolWater:plan.addedWater,addedPocketWater:water,addedMinerals:minerals};
}
