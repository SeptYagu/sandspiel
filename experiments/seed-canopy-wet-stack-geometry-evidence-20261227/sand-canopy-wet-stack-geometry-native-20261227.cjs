/* Independent actual 100-founder normal-cycle comparison. No source build
   or artificial births. Initial mothers are deliberately placed through
   native brush; exact finite W/N debited from underlying real soil.
   Full native grass birth observer counts all parents. Cohort tissue
   birth stamp is observed separately, NOT individual founder IDs. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto"),sha=b=>crypto.createHash("sha256").update(b).digest("hex"),S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const engines={
 stock:['sand-r390-r391-r392-evidence-20261227/public-v330/867aef13b9199a2a132b.module.wasm','87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d'],
 mite:['sand-natural-arrival-run-52092129505/natural-arrival-factor-mite/actual.wasm','a6cc82a7e075a3f8037596d391716413c02ac335f93eb94a3ea691b355eadb31']
};
const engine=process.argv[2],path=process.env.SAND_RESEARCH_WASM,wanted=process.env.EXPECT_WASM_SHA;assert(path&&/^[0-9a-f]{64}$/.test(wanted||"")&&["canopy","both"].includes(engine));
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
 'grass-300':{n:300,environment:'grassland',seed:'native-mother-cycle-grass-20261227-01'},
 'wet-300':{n:300,environment:'wetland',seed:'native-mother-cycle-wet-20261227-01'}
};
const name=process.argv[3],q=cases[name];assert(q);
const {n,environment,seed}=q,map=generateWorld(n,seed,environment,S),num=n*n;
const at=(x,y)=>x*n+y,g=map.cells,h=map.height,W=r=>r&15,N=r=>r>>>4,total=a=>a.reduce((x,y)=>x+y,0);
const start=1199,phase=1200,stamp=1,normalExpiry=331200;
assert.equal(((Math.imul(stamp,0x97f4a7c1)>>>16)%32+256)*phase,normalExpiry);
function vector(u,name){let [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l))}finally{e.__wbindgen_free(p,l*4,4)}}
const cells=u=>new Uint8Array(e.memory.buffer,e.universe_cells(u),4*num),born=u=>new Uint16Array(e.memory.buffer,e.universe_birth_stamps(u),num),heat=u=>new Int16Array(e.memory.buffer,e.universe_temperatures(u),num);
const read=(a,i)=>Array.from(a.slice(i*4,i*4+4)),stock=u=>vector(u,"ecology_stats").slice(25,27);
const u=e.universe_new(n,n),ts=Date.now(),cpu=process.cpuUsage();
try{
 e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);
 e.universe_restore_simulation_ticks(u,start);
 cells(u).set(g);heat(u).set(map.heat);const rawOpening=sha(Buffer.from(cells(u))),before=stock(u);
 const returned=[];let a=cells(u);
 for(let i=0;i<num;i++)if(a[4*i]===19){
  assert(i%n+1<n&&a[4*(i+1)]===22&&a[4*(i+1)+1]<15);const src=read(a,i),bed=read(a,i+1);assert.deepEqual(src.slice(0,3),[19,30,0]);
  a[4*i]=a[4*i+1]=a[4*i+2]=a[4*i+3]=0;a[4*(i+1)+1]++;
  returned.push({site:i,old:src,bedBefore:bed,bedAfter:read(a,i+1),returned:[0,1]});
 }
 assert.equal(returned.length,map.ledger.seeds);assert.deepEqual(stock(u),before);
 const xs=[];
 for(let x=2;x<n-2;x++){
  const b=at(x,h[x]);if(!map.waterMask[x]&&a[b*4]===22&&a[b*4+1]>=3&&a[b*4+2]>=2&&a[(b-1)*4]===0&&map.heat[b-1]>=5)xs.push(x);
 }
 assert(xs.length>=100,"exact 100 supported actual mother positions needed");
 const selected=Array.from({length:100},(_,i)=>xs[Math.floor((i+0.5)*xs.length/100)]);assert.equal(new Set(selected).size,100);
 const receipts=[];
 for(const x of selected){
  const bed=at(x,h[x]),site=bed-1,old=read(cells(u),bed);
  e.universe_paint(u,x,h[x]-1,1,11);
  a=cells(u);assert.equal(a[site*4],11);
  a[site*4+1]=70;a[site*4+2]=17;
  a[bed*4+1]-=2;a[bed*4+2]-=1;
  assert.equal(born(u)[site],stamp,"native actual initial founder stamp");
  receipts.push({site,bed,old,bedAfter:read(a,bed),mother:read(a,site),nativeBirthStamp:born(u)[site],paid:[1,2]});
 }
 a=cells(u);const founders=[];for(let i=0;i<num;i++)if(a[4*i]===11)founders.push(i);
 assert.equal(founders.length,100);assert.equal(vector(u,"ecology_stats")[19],0);assert.equal(vector(u,"ecology_stats")[15],0);
 assert.deepEqual(stock(u),before);e.universe_flush_undos(u);
 const opening=sha(Buffer.from(cells(u)));const birthOpening=sha(Buffer.from(born(u).buffer,born(u).byteOffset,born(u).byteLength));
 const sequence=[start,...Array.from({length:12},(_,i)=>start+(i+1)*9600)];
 console.log(JSON.stringify({kind:"plan",engine,wasmSha256:wanted,name,n,environment,seed,simulationSeed:map.terrain.simulationSeed,start,normalExpiry,founderStamp:stamp,assignedNormalPhaseCount:normalExpiry/phase,normalLifeRemainingTicks:normalExpiry-start,founders:100,initialAnimals:0,initialSeeds:0,originTerrainSHA:rawOpening,opening,birthOpening,retiredInitialNaturalSeeds:returned,receipts,stock:before,candidateGroundColumns:xs.length,stops:sequence,
 scope:"actual native total true grass seed births across all parents; F0 tissue with unique native stamp tracked separately; no claim individual founder count/true F0 births"}));
 if(process.argv.includes("--plan"))process.exit(0);

 // The real native birth/death/germination ring retains only 28 days;
 // grass seed births 56. Preserve each actual day by key, replacing the
 // still-open partial day once a later actual snapshot finalizes it.
 // Never add an old ring sum twice, never reconstruct a missing row.
 const accumulators=new Map();
 function mergeActualDays(label,input,width,tick){
  assert.equal(input[0],start,label+" actual observation coverage start");
  assert.equal((input.length-1)%(width+1),0);
  let holder=accumulators.get(label);
  if(!holder){holder={rows:new Map(),last:-1,first:null};accumulators.set(label,holder)}
  let firstNow=null,lastNow=null;
  for(let i=1;i<input.length;i+=width+1){
   const day=input[i],vals=input.slice(i+1,i+1+width);
   if(firstNow===null)firstNow=day;
   if(lastNow!==null)assert.equal(day,lastNow+1,label+" contiguous native exported keys");
   lastNow=day;if(holder.first===null)holder.first=day;
   const old=holder.rows.get(day);
   if(old){
    assert(vals.every((v,k)=>v>=old[k]),label+" cumulative day did not decrease");
    if(day<holder.last)assert.deepEqual(vals,old,label+" earlier finalized day changed");
   }
   holder.rows.set(day,vals);
  }
  assert(lastNow>=holder.last,label+" calendar monotonic");holder.last=lastNow;
  const complete=[];
  for(let day=holder.first;day<=lastNow;day++){
   const row=holder.rows.get(day);assert(row,label+" missing actual day key "+day);complete.push([day,...row]);
  }
  const totals=Array(width).fill(0);for(const row of complete)for(let j=0;j<width;j++)totals[j]+=row[j+1];
  return {totals,complete,firstNativeExport:firstNow,lastNativeExport:lastNow,oldestEver:holder.first,actualTick:tick};
 }
 const comparator=engine==="canopy"?"stock":"mite";const previousFile=`sand-mite-100mother-continuous-${comparator}-${name}-actual-20261227.ndjson`;
 const prev=fs.readFileSync(previousFile,"utf8").trim().split(/\n/).map(JSON.parse);
 const previousPlan=prev[0];assert.equal(previousPlan.opening,opening);assert.equal(previousPlan.birthOpening,birthOpening);assert.deepEqual(previousPlan.stock,before);assert.deepEqual(previousPlan.receipts,receipts);
 const previousRows=new Map(prev.slice(1).filter(x=>x.kind==="actual-day").map(x=>[x.tick,x]));let pairedMatched=0;assert(prev.at(-1).kind==="real-compute");
 const exactCandidateFile=`sand-canopy-factor-normal-${engine}-${name}-attempt2-20261227-actual.ndjson`;
 const exactCandidate=fs.readFileSync(exactCandidateFile,"utf8").trim().split(/\n/).map(JSON.parse);assert.equal(exactCandidate[0].opening,opening);assert.equal(exactCandidate[0].birthOpening,birthOpening);assert.equal(exactCandidate[0].wasmSha256,wanted);const candidateRows=new Map(exactCandidate.filter(x=>x.kind==="actual-day").map(x=>[x.tick,x]));
 let tick=start,firstNoFounder=null;
 const sumEvent=v=>v.slice(1).reduce((x,y,i)=>x+(i%3===0?0:y),0);
 for(const stop of sequence){
  for(;tick<stop;tick++)e.universe_tick(u);
  const a0=vector(u,"ecology_stats"),w=vector(u,"ecology_water_ledger"),m=vector(u,"ecology_mineral_ledger"),germ=vector(u,"grass_germination_observation"),seedBirth=vector(u,"grass_seed_birth_observation"),arr=vector(u,"natural_colony_arrivals"),b=vector(u,"animal_birth_observation"),death=vector(u,"animal_death_observation"),park=vector(u,"shared_bed_checkpoint");
  assert.equal(e.universe_simulation_ticks(u),stop);assert.deepEqual([a0[25],a0[26]],before);assert.deepEqual([total(w),total(m)],before);

  const rngBefore=vector(u,"simulation_random_state"),nativeConditions=vector(u,"grass_seed_conditions");
  assert.equal(nativeConditions.length,9);
  const [cp,cl]=e.universe_grass_seed_condition_map(u);let conditionMap;
  try{conditionMap=new Uint8Array(e.memory.buffer,cp,cl).slice()}finally{e.__wbindgen_free(cp,cl,1)}
  assert.equal(conditionMap.length,num);assert.deepEqual(vector(u,"simulation_random_state"),rngBefore);
  const sg=cells(u),ht=heat(u),brn=born(u),bins=Array(8).fill(0),visibleRows=[],hiddenRows=[];
  const physical={noBedOnPlant:0,openSideAndDiagonal:0,directOpenChuteWetMineral:0};
  // New diagnostic only: true geometry of every visible no-bed Seed and live canopy.
  const blockedStackRows=[],claimPositions=new Set();for(let k=0;k<park.length;k+=3)claimPositions.add(park[k]);
  for(let i=0;i<num;i++){
   const code=conditionMap[i];
   if(sg[4*i]!==19){assert.equal(code,0);continue}
   assert(code>=1&&code<=8);bins[code-1]++;
   const x=Math.floor(i/n),y=i%n,below=y+1<n?read(sg,i+1):null,sides=[];
   if(code===2&&below?.[0]===11){
    physical.noBedOnPlant++;
    for(const dx of [-1,1]){
     if(x+dx<0||x+dx>=n||y+1>=n)continue;
     const side=(x+dx)*n+y,diag=side+1;const sa=read(sg,side),da=read(sg,diag);
     const open=[0,18].includes(sa[0])&&[0,18].includes(da[0]);let terminal=null;
     if(open){let z=diag;while(z<num&&z%n!==0&&[0,18].includes(sg[4*z]))z++;
      if(z<num&&z%n!==0){const a=read(sg,z);terminal={position:z,cell:a,temperature:ht[z],W:a[0]===22?a[2]:a[0]===23?W(a[1]):0,N:a[0]===22?a[1]:a[0]===23?N(a[1]):0}}
     }
     sides.push({dx,side:sa,diag:da,open,terminal});
    }
    physical.openSideAndDiagonal+=Number(sides.some(z=>z.open));
    physical.directOpenChuteWetMineral+=Number(sides.some(z=>z.open&&z.terminal&&[22,23].includes(z.terminal.cell[0])&&z.terminal.W>0&&z.terminal.N>0&&z.terminal.temperature>0));
   }
   if(code===2){
    const exits=[];let columnDepth=0;let z=i+1;
    while(z<num&&z%n!==0&&[11,19].includes(sg[4*z])){columnDepth++;z++;}
    const lower=z<num&&z%n!==0?{position:z,cell:read(sg,z),temperature:ht[z]}:null;
    for(const dx of [-1,1]){
     if(x+dx<0||x+dx>=n||y+1>=n)continue;
     const side=(x+dx)*n+y,diag=side+1;const sa=read(sg,side),da=read(sg,diag);
     const open=[0,18].includes(sa[0])&&[0,18].includes(da[0]);
     const pending=claimPositions.has(i)||claimPositions.has(side)||claimPositions.has(diag);
     let terminal=null;let k=diag;
     if(open&&!pending){while(k<num&&k%n!==0&&[0,18].includes(sg[4*k]))k++;
      if(k<num&&k%n!==0){const a=read(sg,k);terminal={position:k,cell:a,temperature:ht[k],W:a[0]===22?a[2]:a[0]===23?W(a[1]):0,N:a[0]===22?a[1]:a[0]===23?N(a[1]):0}}
     }
     exits.push({dx,side:sa,diag:da,open,pending,terminal});
    }
    blockedStackRows.push({position:i,birth:brn[i],cell:read(sg,i),below,columnDepth,lower,exits});
   }
   visibleRows.push({position:i,cell:read(sg,i),birth:brn[i],nativeCode:code,below,sides});
  }
  assert.deepEqual(bins,nativeConditions.slice(0,8));
  for(let k=0;k<park.length;k+=3){
   if((park[k+1]&255)!==19)continue;
   const i=park[k],a=read(sg,i+1);
   hiddenRows.push({position:i,claim:park.slice(k,k+3),host:read(sg,i),above:read(sg,i-1),below:a,water:a[0]===22?a[2]:a[0]===23?W(a[1]):0,minerals:a[0]===22?a[1]:a[0]===23?N(a[1]):0});
  }
  assert.equal(hiddenRows.length,nativeConditions[8]);
  const seedDiagnostic={nativeConditions,visibleRows,hiddenRows,physical,conditionMapSHA256:sha(Buffer.from(conditionMap)),readOnlyRngUnchanged:true};
  const grid=cells(u),births=born(u);let F0=0,other=0,zero=0,F0energy=0,F0water=0,F0mineral=0,F0rooted=0,seedCount=0;
  for(let i=0;i<num;i++){
   const id=grid[4*i],bs=births[i];
   if(id===11){
    if(bs===stamp){F0++;F0energy+=grid[4*i+1];F0water+=W(grid[4*i+2]);F0mineral+=N(grid[4*i+2]);if(i%n+1<n&&[22,23,26].includes(grid[4*(i+1)]))F0rooted++}
    else if(bs===0)zero++;else other++;
   }
   if(id===19)seedCount++;
  }
  // stamp 1 cannot identify individual F0 mothers, only tissue from the
  // common birth phase. No natural arrivals before the next phase start,
  // no initial seeds, no claims that all 100 separate mothers survive.
  if(F0===0&&firstNoFounder===null)firstNoFounder=stop;
  const birthLedger=mergeActualDays("birth",b,2,stop),deathLedger=mergeActualDays("death",death,10,stop),germLedger=mergeActualDays("germination",germ,2,stop),seedLedger=mergeActualDays("seed",seedBirth,2,stop);
  const cb=birthLedger.totals,deaths=deathLedger.totals;
  const residual=[a0[15]-(arr[5]+cb[0]-total(deaths.slice(0,5))),a0[24]-(arr[6]+cb[1]-total(deaths.slice(5)))];assert.deepEqual(residual,[0,0]);
  const kinds=[];for(let i=0;i<park.length;i+=3)kinds.push(park[i+1]&255);
  const terminal=seedLedger.totals[0],side=seedLedger.totals[1];assert.equal(terminal+side,sumEvent(seedBirth),"seed 56-day ring still complete within 42-day experiment");
  const result={kind:"actual-day",tick:stop,elapsedDays:(stop-start)/9600,seedDiagnostic,F0CohortTissue:{liveCells:F0,rootedCells:F0rooted,energy:F0energy,water:F0water,mineral:F0mineral,unknownBirthPlant:zero,otherPlantCells:other,firstSampledNoFounderCohort:firstNoFounder},
   totalTrueGrassSeedsAllParents:terminal+side,terminalTrueSeedsAllParents:terminal,sideTrueSeedsAllParents:side,germination:total(germLedger.totals),fullActualDailyLedgers:{birth:birthLedger,death:deathLedger,germination:germLedger,seed:seedLedger},grass:a0[11],visibleSeed:seedCount,parkedSeed:kinds.filter(x=>x===19).length,mites:a0[15],predators:a0[24],fungus:a0[18],naturalArrivals:arr,trueAnimalBirths:cb,deathByCause:deaths,popResidual:residual,water:w,minerals:m,seedBirthObserver:seedBirth,germinationObserver:germ,animalBirthObserver:b,animalDeathObserver:death,cellsSha:sha(Buffer.from(grid)),birthSha:sha(Buffer.from(births.buffer,births.byteOffset,births.byteLength)),observedWallMs:Date.now()-ts};
  const previous=previousRows.get(stop);
  assert(previous,"complete actual comparator checkpoint exists");
  assert.equal(result.tick,previous.tick);assert.equal(total(result.water),total(previous.water));assert.equal(total(result.minerals),total(previous.minerals));
  result.previousActualComparator={factor:comparator,cellsSha:previous.cellsSha,birthSha:previous.birthSha,germination:previous.germination,trueGrassSeedsAllParents:previous.totalTrueGrassSeedsAllParents,trueAnimalBirths:previous.trueAnimalBirths,naturalArrivals:previous.naturalArrivals,grass:previous.grass,mites:previous.mites,F0CohortTissue:previous.F0CohortTissue};
  const same=candidateRows.get(stop);assert(same,"actual same-candidate checkpoint exists");
  for(const k of Object.keys(result))if(k!=="observedWallMs")assert.deepEqual(result[k],same[k],"existing actual candidate checkpoint "+k+" tick="+stop);
  assert.equal(blockedStackRows.length,nativeConditions[1]);
  const newStack={byBelow:{},openByBelow:{},wetMineralByBelow:{},blockedStackRows};
  for(const row of blockedStackRows){const id=row.below?.[0]??"edge";newStack.byBelow[id]=(newStack.byBelow[id]||0)+1;
   if(row.exits.some(z=>z.open&&!z.pending))newStack.openByBelow[id]=(newStack.openByBelow[id]||0)+1;
   if(row.exits.some(z=>z.open&&!z.pending&&z.terminal&&[22,23].includes(z.terminal.cell[0])&&z.terminal.W>0&&z.terminal.N>0&&z.terminal.temperature>0))newStack.wetMineralByBelow[id]=(newStack.wetMineralByBelow[id]||0)+1;
  }
  result.newReadOnlyStackDiagnostic=newStack;
  pairedMatched++;
  console.log(JSON.stringify(result));
 }
 assert.equal(pairedMatched,sequence.length,"all new 13 checkpoints exactly match existing actual same candidate");
 console.log(JSON.stringify({kind:"real-compute",wallMs:Date.now()-ts,cpu:process.cpuUsage(cpu),peakRssKiB:process.resourceUsage().maxRSS,previousActualComparatorCheckpoints:pairedMatched,nativeDayLedger:"complete keyed actual daily exports, including aged out days"}));
}finally{e.__wbg_universe_free(u,0)}
