/* Independent observational native-WASM field diagnosis. New actual map
   openings and all native 8-tick fauna updates within predeclared windows.
   A strict pre/post paid association is NOT a native meal observer. No
   candidate priority code, no fake animal/seed events, no local build. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto"),sha=b=>crypto.createHash("sha256").update(b).digest("hex");
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const engines={
 stock:['sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm','87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'],
 mite:['sand-natural-arrival-run-52092129505/natural-arrival-factor-mite/actual.wasm','a6cc82a7e075a3f8037596d391716413c02ac335f93eb94a3ea691b355eadb31']
};
const [path,wanted]=engines[process.argv[2]]||[];assert(path);
const wasm=fs.readFileSync(path);assert.equal(sha(wasm),wanted);
const mod=new WebAssembly.Module(wasm),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name)}}
const e=new WebAssembly.Instance(mod,imports).exports;
// Pure WORLD-02 terrain kernel. Coordinates follow Sandspiel's column-major storage.
const VERSION = 1;
const range = Object.freeze({
  grassland: { relief: 0.095, soil: 0.13, moisture: 3, fertility: 5, waterDepth: 0.045, seeds: 0.105, temperature: 19 },
  wetland: { relief: 0.072, soil: 0.16, moisture: 5, fertility: 6, waterDepth: 0.085, seeds: 0.085, temperature: 17 },
  mountain: { relief: 0.215, soil: 0.06, moisture: 2, fertility: 3, waterDepth: 0.018, seeds: 0.06, temperature: 11 },
  desert: { relief: 0.12, soil: 0.09, moisture: 0, fertility: 1, waterDepth: 0, seeds: 0, temperature: 30 },
});
function hash(seed) {
  let h=2166136261;
  for (const byte of new TextEncoder().encode(seed)) h=Math.imul(h^byte,16777619);
  return h>>>0;
}
function rng(seed) {
  let state=hash(seed);
  return () => {
    let v=state=(state+0x6d2b79f5)>>>0;
    v=Math.imul(v^v>>>15,v|1);
    v^=v+Math.imul(v^v>>>7,v|61);
    return ((v^v>>>14)>>>0)/4294967296;
  };
}
const clamp=(n,lo,hi)=>Math.min(hi,Math.max(lo,n));
function curve(anchors, x) {
  const i=Math.min(anchors.length-2,Math.floor(x*(anchors.length-1)));
  let t=x*(anchors.length-1)-i;
  t=t*t*(3-2*t);
  return anchors[i]*(1-t)+anchors[i+1]*t;
}
function generateWorld(size, seed, environment, species) {
  if(size!==300&&size!==450) throw new RangeError("Unsupported size");
  if(typeof seed!=="string"||!seed.trim()||seed.length>80) throw new RangeError("Invalid terrain seed");
  if(!Object.hasOwn(range,environment)) throw new RangeError("Unknown terrain environment");
  const p=range[environment], land=rng(seed+"/land"), biology=rng(seed+"/biology");
  const coarse=Array.from({length:8},()=>2*land()-1);
  const detail=Array.from({length:25},()=>2*land()-1);
  const thickness=Array.from({length:11},()=>land());
  const basinCenter=.36+land()*.28;
  const height=new Int16Array(size);
  const wallDepth=new Int16Array(size);
  const waterMask=new Uint8Array(size);
  for(let x=0;x<size;x++){
    const u=x/(size-1), interior=Math.sin(Math.PI*u);
    const lake=Math.max(0,1-Math.abs(u-basinCenter)/.235);
    height[x]=Math.round(size*clamp(.58+interior*p.relief*(.75*curve(coarse,u)+.25*curve(detail,u))+p.waterDepth*lake*lake,.29,.82));
    wallDepth[x]=Math.max(3,Math.round(size*p.soil*(.62+.68*curve(thickness,u))));
  }
  // For each surface column the shallower of the two highest banks limits
  // the liquid level. Unenclosed terrain stays dry, including both edges.
  const left=new Int16Array(size),right=new Int16Array(size);
  let high=size;
  for(let x=0;x<size;x++){high=Math.min(high,height[x]);left[x]=high;}
  high=size;
  for(let x=size-1;x>=0;x--){high=Math.min(high,height[x]);right[x]=high;}
  // Select the deepest enclosed depression, fill it to one horizontal
  // waterline, and stop at the banks. Depth and shoreline are not per-column.
  let valley=-1, depth=1, waterline=size;
  if(p.waterDepth>0){
    for(let x=1;x<size-1;x++){
      const spill=Math.max(left[x],right[x]), d=height[x]-spill;
      if(d>depth){valley=x;depth=d;waterline=Math.max(spill,height[x]-Math.floor(size*p.waterDepth));}
    }
    if(valley>=0&&height[valley]>waterline){
      for(let x=valley;x<size-1&&height[x]>waterline;x++)waterMask[x]=1;
      for(let x=valley-1;x>0&&height[x]>waterline;x--)waterMask[x]=1;
    }
  }
  const cells=new Uint8Array(size*size*4),heat=new Int16Array(size*size);
  const ledger={liquid:0,soilWater:0,minerals:0,seeds:0};
  const set=(x,y,id,a=0,b=0)=>{const i=(x*size+y)*4;cells[i]=id;cells[i+1]=a;cells[i+2]=b;};
  for(let x=0;x<size;x++){
    const top=height[x];
    const wet=waterMask[x]===1;
    const temperature=p.temperature-Math.floor((size*.58-top)*15/size);
    for(let y=0;y<size;y++){
      heat[x*size+y]=temperature;
      if(y===size-1) set(x,y,species.Wall);
      else if(y>=top+wallDepth[x])set(x,y,species.Stone);
      else if(y>=top){
        if(environment==="desert"&&y<top+wallDepth[x]/2)set(x,y,species.Sand);
        else {
          const w=clamp(p.moisture+(wet?1:0)+(p.moisture>0&&y-top>wallDepth[x]/2?1:0),0,6);
          const n=p.fertility;set(x,y,species.Soil,n,w);
          ledger.soilWater+=w;ledger.minerals+=n;
        }
      }else if(wet&&y>=waterline){set(x,y,species.Water);ledger.liquid++;}
    }
    if(!wet&&p.seeds&&x%3===0&&biology()<p.seeds*3){
      // Seeds are separate cells resting on moist soil. No free animal
      // populations or replacement resources are created by the generator.
      set(x,top-1,species.Seed,30); ledger.seeds++;
    }
  }
  return {cells,heat,height,waterMask,ledger,terrain:{version:VERSION,seed,environment,simulationSeed:hash(seed+"/simulation-init")}};
}


const cases={
 'grass-300':{n:300,environment:'grassland',seed:'diet-pressure-observed-grass-20261227',paid:false},
 'fungal-450':{n:450,environment:'wetland',seed:'diet-pressure-observed-fungal-20261227',paid:true}
};
const name=process.argv[3],test=cases[name];assert(test);
const {n,environment,seed,paid}=test,Ncells=n*n,map=generateWorld(n,seed,environment,S),g=map.cells,h=map.height,receipts=[];
const at=(x,y)=>(x*n+y)*4,openingBefore=sha(g);
if(paid){
 const selected=[];
 for(let x=5;x<n-8;x++){
  if(selected.some(a=>Math.abs(a-x)<18))continue;
  const xs=[x,x+1,x+2,x+3];
  if(!xs.every(a=>!map.waterMask[a]&&g[at(a,h[a]-1)]===0&&g[at(a,h[a])]===22&&g[at(a,h[a])+1]>=2&&g[at(a,h[a])+2]>=2&&map.heat[a*n+h[a]-1]>=5))continue;
  if(Math.max(...xs.map(a=>h[a]))-Math.min(...xs.map(a=>h[a]))>1)continue;
  selected.push(x);
  for(const a of xs){const i=at(a,h[a]),j=i-4,old=[...g.slice(i,i+4)];g[i+1]--;g[i+2]--;g.set([18,30,1,0],j);receipts.push({donor:i/4,site:j/4,old,new:[...g.slice(i,i+4)],fungus:[...g.slice(j,j+4)],paid:[1,1]});}
  if(selected.length===4)break;
 }
 assert.equal(receipts.length,16,"four finite actual initial fungus clusters");
}
const W=r=>r&15,N=r=>r>>>4,pack=(w,n)=>(n<<4)|w;
const vec=(u,name)=>{let [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l))}finally{e.__wbindgen_free(p,l*4,4)}};
const cellsView=u=>new Uint8Array(e.memory.buffer,e.universe_cells(u),4*Ncells),stamps=u=>new Uint16Array(e.memory.buffer,e.universe_birth_stamps(u),Ncells),heatView=u=>new Int16Array(e.memory.buffer,e.universe_temperatures(u),Ncells);
const c=(a,i)=>[a[4*i],a[4*i+1],a[4*i+2]],total=a=>a.reduce((x,y)=>x+y,0),events=v=>v.slice(1).reduce((a,x,i)=>a+(i%3===0?0:x),0);
const food=s=>[11,18,19,25,28].includes(s),hazard=s=>[6,8,12,24].includes(s),isSeed=s=>s===19||s===25;
function neighbors(i){const x=(i/n)|0,y=i%n,a=[];for(let dx=-1;dx<=1;dx++)for(let dy=-1;dy<=1;dy++)if((dx||dy)&&x+dx>=0&&x+dx<n&&y+dy>=0&&y+dy<n)a.push((x+dx)*n+y+dy);return a}
function claims(u){
 const a=vec(u,"shared_bed_checkpoint");assert(a.length%3===0);
 let m=new Map();for(let k=0;k<a.length;k+=3)m.set(a[k],{cell:[a[k+1]&255,(a[k+1]>>>8)&255,(a[k+1]>>>16)&255],birth:a[k+2]>>>16});
 return m;
}
const hasSeed=(m,i)=>m.get(i)?.cell[0]===19;
function wholePayment(m,b){
 const dw=Math.min(W(b[2]),6-W(m[2])),dn=Math.min(N(b[2])+1,14-N(m[2]));
 return {E:Math.min(100,m[1]+30),r:pack(W(m[2])+dw,N(m[2])+dn),left:pack(W(b[2])-dw,N(b[2])+1-dn)};
}
function partialPayment(m,b){
 const dw=Math.min(W(b[2]),1,6-W(m[2])),dn=Math.min(N(b[2]),1,14-N(m[2]));
 return {E:Math.min(100,m[1]+24),r:pack(W(m[2])+dw,N(m[2])+dn)};
}
const ready=(q)=>q.E>=72&&W(q.r)>0&&N(q.r)>0;
function preferable(m,b,hidden){
 if(hidden)return false;
 if(b[0]===18)return ready(wholePayment(m,b));
 if((b[0]===11||b[0]===28)&&b[1]>=46)return ready(partialPayment(m,b));
 return false;
}
function sample(u,t){
 const shared=claims(u),q=cellsView(u),birth=stamps(u),heat=heatView(u),observed=[],seal=crypto.createHash("sha256");
 const counts={miteCellsBefore:0,eligibleStableHungryBefore:0,withVisibleOrParkedSeed:0,withPreAdequateAlternative:0,unchangedIdentity:0,paid30Energy:0,wholeMealUnique:0,visibleSeedStrict:0,parkedSeedStrict:0,seedStrictWithStableAdequateAlternative:0,visibleWithAlternative:0,parkedWithAlternative:0,ambiguousWholeCandidates:0,otherWholeUnique:0,seedStrictReady:0};
 const eligible=t% (84*8)!==0;
 counts.maintenanceExcluded=Number(!eligible);
 for(let i=0;i<Ncells;i++)if(q[i*4]===15){
  counts.miteCellsBefore++;if(!eligible)continue;
  const m=c(q,i),b=birth[i],hs=heat[i],adj=neighbors(i);
  if(!b||m[1]===0||m[1]>70||hs<5||hs>45||adj.some(j=>hazard(q[j*4])))continue;
  counts.eligibleStableHungryBefore++;
  const candidates=adj.filter(j=>food(q[j*4])).map(j=>({i:j,cell:c(q,j),birth:birth[j],claim:shared.get(j)||null}));
  const seedEntries=candidates.filter(x=>isSeed(x.cell[0])||x.claim?.cell[0]===19);
  if(!seedEntries.length)continue;
  counts.withVisibleOrParkedSeed++;
  const adequate=candidates.filter(x=>preferable(m,x.cell,x.claim?.cell[0]===19));
  counts.withPreAdequateAlternative+=Number(adequate.length>0);
  observed.push({i,m,b,hs,candidates,adequate:adequate.map(x=>x.i)});
  seal.update(JSON.stringify(observed.at(-1)));
 }
 e.universe_tick(u);assert.equal(e.universe_simulation_ticks(u),t);
 const afterClaim=claims(u),after=cellsView(u),born=stamps(u),eventsOut=[];
 for(const x of observed){
  const m2=c(after,x.i);
  if(m2[0]!==15||born[x.i]!==x.b)continue;
  counts.unchangedIdentity++;
  if(m2[1]!==x.m[1]+30)continue;
  counts.paid30Energy++;
  const matches=[];
  for(const a of x.candidates){
   let k=a.cell[0];
   if(a.claim?.cell[0]===19&&k===11){
    const cost=wholePayment(x.m,a.claim.cell);
    if(cost.left===0&&m2[1]===cost.E&&m2[2]===cost.r&&!afterClaim.has(a.i)&&after[4*a.i]===11&&born[a.i]===a.birth)
     matches.push({kind:'parked',position:a.i,before:a,after:c(after,a.i),expected:cost});
    continue;
   }
   if(!isSeed(k)&&k!==18&&!((k===11||k===28)&&a.cell[1]<46))continue;
   const cost=wholePayment(x.m,a.cell),v=c(after,a.i);
   if(m2[1]===cost.E&&m2[2]===cost.r&&((cost.left===0&&v[0]===0)||(cost.left>0&&v[0]===23&&v[1]===cost.left&&v[2]===0))&&born[a.i]===0)
    matches.push({kind:isSeed(k)?'visible':'other',position:a.i,before:a,after:v,expected:cost});
  }
  if(matches.length!==1){counts.ambiguousWholeCandidates+=Number(matches.length>1);continue}
  counts.wholeMealUnique++;
  const meal=matches[0];
  if(meal.kind==='other'){counts.otherWholeUnique++;continue}
  counts[meal.kind==='visible'?'visibleSeedStrict':'parkedSeedStrict']++;
  counts.seedStrictReady+=Number(ready(meal.expected));
  const stable=x.candidates.filter(a=>a.i!==meal.position&&x.adequate.includes(a.i)&&born[a.i]===a.birth&&after[4*a.i]===a.cell[0]&&preferable(x.m,c(after,a.i),hasSeed(afterClaim,a.i)));
  if(ready(meal.expected)&&stable.length){
   counts.seedStrictWithStableAdequateAlternative++;
   counts[meal.kind==='visible'?'visibleWithAlternative':'parkedWithAlternative']++;
  }
  eventsOut.push({mite:x.i,birth:x.b,temp:x.hs,bodyBefore:x.m,bodyAfter:m2,meal,stableAdequateAlternatives:stable.map(a=>({position:a.i,before:a.cell,after:c(after,a.i),birth:a.birth})),retainedPotential:x.adequate});
  seal.update(JSON.stringify(eventsOut.at(-1)));
 }
 return {tick:t,counts,events:eventsOut,seal:seal.digest("hex")};
}
const opening=sha(g),stops=[9600,19200,38400,57600,76800,96000,115200],u=e.universe_new(n,n),cpu=process.cpuUsage(),ts=Date.now();
try{
 cellsView(u).set(g);e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);e.universe_restore_simulation_ticks(u,0);heatView(u).set(map.heat);e.universe_flush_undos(u);
 const stock=vec(u,"ecology_stats").slice(25,27);
 console.log(JSON.stringify({kind:"plan",engine:process.argv[2],wasmSha256:wanted,name,n,environment,seed,openingBefore,opening,initialSeedCount:map.ledger.seeds,simulationSeed:map.terrain.simulationSeed,receipts,stock,sampleWindowTicks:1024,sampleStops:stops}));
 let tick=0;
 const advance=t=>{for(;tick<t;) {e.universe_tick(u);tick++}};
 for(const stop of stops){
  const from=stop-1024,window=[];
  advance(from-1);
  for(let t=from;t<=stop;t+=8){advance(t-1);const row=sample(u,t);tick=t;window.push(row)}
  const sums={};for(const r of window)for(const [k,v]of Object.entries(r.counts))sums[k]=(sums[k]||0)+v;
  const a=vec(u,"ecology_stats"),w=vec(u,"ecology_water_ledger"),m=vec(u,"ecology_mineral_ledger"),arr=vec(u,"natural_colony_arrivals"),b=vec(u,"animal_birth_observation"),d=vec(u,"animal_death_observation");
  assert.deepEqual([a[25],a[26]],stock);assert.deepEqual([total(w),total(m)],stock);
  const birth=[0,0],deaths=Array(10).fill(0);for(let i=1;i<b.length;i+=3){birth[0]+=b[i+1];birth[1]+=b[i+2]}for(let i=1;i<d.length;i+=11)for(let k=0;k<10;k++)deaths[k]+=d[i+1+k];
  const popResidual=[a[15]-(arr[5]+birth[0]-total(deaths.slice(0,5))),a[24]-(arr[6]+birth[1]-total(deaths.slice(5)))];assert.deepEqual(popResidual,[0,0]);
  console.log(JSON.stringify({kind:"actual-window",stop,window,sums,actualCensus:{grass:a[11],seed:a[19],mite:a[15],predator:a[24],fungus:a[18],parkedSeeds:[...claims(u).values()].filter(x=>x.cell[0]===19).length,grassBirths:events(vec(u,"grass_seed_birth_observation")),germination:events(vec(u,"grass_germination_observation")),trueBirths:birth,naturalArrivals:arr,deathByCause:deaths,popResidual,water:w,minerals:m,cellsSha:sha(Buffer.from(cellsView(u)))}}));
 }
 console.log(JSON.stringify({kind:"real-compute",wallMs:Date.now()-ts,cpu:process.cpuUsage(cpu),peakRssKiB:process.resourceUsage().maxRSS}));
}finally{e.__wbg_universe_free(u,0)}
