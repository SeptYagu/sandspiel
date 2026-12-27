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
const engine=process.argv[2],[path,wanted]=engines[engine]||[];assert(path);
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
 assert(name==="wet-300"&&engine==="stock","one additional actual diagnostic only");const sequence=[start,...Array.from({length:3},(_,i)=>start+(i+1)*9600)];
 console.log(JSON.stringify({kind:"plan",engine,wasmSha256:wanted,name,n,environment,seed,simulationSeed:map.terrain.simulationSeed,start,normalExpiry,founderStamp:stamp,assignedNormalPhaseCount:normalExpiry/phase,normalLifeRemainingTicks:normalExpiry-start,founders:100,initialAnimals:0,initialSeeds:0,originTerrainSHA:rawOpening,opening,birthOpening,retiredInitialNaturalSeeds:returned,receipts,stock:before,candidateGroundColumns:xs.length,stops:sequence,
 scope:"actual native total true grass seed births across all parents; F0 tissue with unique native stamp tracked separately; no claim individual founder count/true F0 births"}));
 if(process.argv.includes("--plan"))process.exit(0);
 let tick=start,firstNoFounder=null;
 const sumEvent=v=>v.slice(1).reduce((x,y,i)=>x+(i%3===0?0:y),0);
 for(const stop of sequence){
  for(;tick<stop;tick++)e.universe_tick(u);
  const a0=vector(u,"ecology_stats"),w=vector(u,"ecology_water_ledger"),m=vector(u,"ecology_mineral_ledger"),germ=vector(u,"grass_germination_observation"),seedBirth=vector(u,"grass_seed_birth_observation"),arr=vector(u,"natural_colony_arrivals"),b=vector(u,"animal_birth_observation"),death=vector(u,"animal_death_observation"),park=vector(u,"shared_bed_checkpoint");
  assert.equal(e.universe_simulation_ticks(u),stop);assert.deepEqual([a0[25],a0[26]],before);assert.deepEqual([total(w),total(m)],before);

  // New read-only native blocker ABI. Verify not consuming RNG and
  // exact per-position native report against the native aggregate.
  const rngBefore=vector(u,"simulation_random_state"),nativeConditions=vector(u,"grass_seed_conditions");
  assert.equal(nativeConditions.length,9); // eighth deterministic visible blockers plus actual parked seed count
  const [cp,cl]=e.universe_grass_seed_condition_map(u);let conditionMap;
  try{conditionMap=new Uint8Array(e.memory.buffer,cp,cl).slice()}finally{e.__wbindgen_free(cp,cl,1)}
  assert.equal(conditionMap.length,num);assert.deepEqual(vector(u,"simulation_random_state"),rngBefore);
  const candidateGrid=cells(u),candidateHeat=heat(u),gateRows=[],computed=Array(8).fill(0),noBedBelow={},canopyDepth={},adjacentActualBed={count:0,wetMineral:0},canopySoil={count:0,wetMineral:0};
  for(let i=0;i<num;i++){
   const code=conditionMap[i];
   if(candidateGrid[4*i]!==19){assert.equal(code,0);continue}
   assert(code>=1&&code<=8);computed[code-1]++;
   const below=i%n+1<n?i+1:null,kind=below===null?-1:candidateGrid[4*below],cell=below===null?null:read(candidateGrid,below);
   let adj=[],depth=0,terminal=null,sideRoutes=[];
   if(code===2){
     noBedBelow[kind]=(noBedBelow[kind]||0)+1;
     const xx=Math.floor(i/n),yy=i%n;
     for(let dx=-1;dx<=1;dx++)for(let dy=-1;dy<=1;dy++){
      if(!(dx||dy)||xx+dx<0||xx+dx>=n||yy+dy<0||yy+dy>=n)continue;
      const j=(xx+dx)*n+yy+dy,sp=candidateGrid[j*4];
      if(sp!==22&&sp!==23)continue;
      const a=read(candidateGrid,j);
      adj.push({position:j,cell:a,temperature:candidateHeat[j],W:sp===22?a[2]:W(a[1]),N:sp===22?a[1]:N(a[1])})
     }
     adjacentActualBed.count+=Number(adj.length>0);adjacentActualBed.wetMineral+=Number(adj.some(a=>a.W>0&&a.N>0&&a.temperature>0));

     const sides=[];
     for(const dx of [-1,1]){
      if(xx+dx<0||xx+dx>=n||yy+1>=n)continue;
      const side=(xx+dx)*n+yy,target=side+1;
      const s=read(candidateGrid,side),t=read(candidateGrid,target);
      const open=[0,18].includes(s[0])&&[0,18].includes(t[0]);
      let terminal=null,dropDepth=0;
      if(open){
       let z=target;while(z<num&&z%n!==0&&[0,18].includes(candidateGrid[z*4])){z++;dropDepth++}
       if(z<num&&z%n!==0){
        const body=read(candidateGrid,z);terminal={position:z,cell:body,temperature:candidateHeat[z],W:body[0]===22?body[2]:body[0]===23?W(body[1]):0,N:body[0]===22?body[1]:body[0]===23?N(body[1]):0};
       }
      }
      sides.push({dx,side,sideCell:s,diagonal:target,diagonalCell:t,open,dropDepth,terminal});
     }
     sideRoutes=sides;
     let q=i+1;while(q%n!==0&&q<num&&candidateGrid[4*q]===11){depth++;q++}
     if(depth>0){
      canopyDepth[depth]=(canopyDepth[depth]||0)+1;
      if(q<num&&q%n!==0&&[22,23].includes(candidateGrid[q*4])){
       const a=read(candidateGrid,q);terminal={position:q,cell:a,temperature:candidateHeat[q],W:a[0]===22?a[2]:W(a[1]),N:a[0]===22?a[1]:N(a[1])};
       canopySoil.count++;canopySoil.wetMineral+=Number(terminal.W>0&&terminal.N>0&&terminal.temperature>0)
      }
     }
   }
   gateRows.push({position:i,code,cell:read(candidateGrid,i),below:cell,temperature:candidateHeat[i],adjacentActualBed:adj,canopyDepth:depth,terminalBed:terminal,sideRoutes});
  }
  assert.deepEqual(computed,nativeConditions.slice(0,8));const sharedRows=[];
  for(let k=0;k<park.length;k+=3){
   if((park[k+1]&255)!==19)continue;
   let i=park[k],a=read(candidateGrid,i+1),above=read(candidateGrid,i-1),host=read(candidateGrid,i);
   let water=a[0]===22?a[2]:a[0]===23?W(a[1]):0,minerals=a[0]===22?a[1]:a[0]===23?N(a[1]):0;
   sharedRows.push({position:i,claim:park.slice(k,k+3),host,above,bed:a,temperature:candidateHeat[i],bedTemperature:candidateHeat[i+1],water,minerals,
    physicalOverheadBlocked:above[0]!==0,bedPhysicallyPresent:[22,23].includes(a[0]),dry:water===0,noMinerals:minerals===0});
  }
  assert.equal(sharedRows.length,nativeConditions[8]);
  const routes={onPlantNoBed:0,oneStepLocalClearance:0,openDirectionCount:0,actualChuteToWetMineralBed:0,actualChuteToDryOrMineralPoorBed:0,actualChuteStopsAtPlant:0};
  for(const row of gateRows)if(row.code===2&&row.below?.[0]===11){
   routes.onPlantNoBed++;
   const r=row.sideRoutes.filter(x=>x.open);
   routes.oneStepLocalClearance+=Number(r.length>0);routes.openDirectionCount+=r.length;
   routes.actualChuteToWetMineralBed+=Number(r.some(x=>x.terminal&&[22,23].includes(x.terminal.cell[0])&&x.terminal.W>0&&x.terminal.N>0&&x.terminal.temperature>0));
   routes.actualChuteToDryOrMineralPoorBed+=Number(r.some(x=>x.terminal&&[22,23].includes(x.terminal.cell[0])&&(x.terminal.W===0||x.terminal.N===0)));
   routes.actualChuteStopsAtPlant+=Number(r.some(x=>x.terminal?.cell[0]===11));
  }
  const seedDiagnostic={nativeConditions,gateRows,noBedBelow,adjacentActualBed,canopyDepth,canopySoil,sharedRows,localPhysicalSideClearance:routes,conditionMapSHA256:sha(Buffer.from(conditionMap)),readOnlyRngUnchanged:true};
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
  const cb=[0,0],deaths=Array(10).fill(0);for(let i=1;i<b.length;i+=3){cb[0]+=b[i+1];cb[1]+=b[i+2]}for(let i=1;i<death.length;i+=11)for(let k=0;k<10;k++)deaths[k]+=death[i+1+k];
  const residual=[a0[15]-(arr[5]+cb[0]-total(deaths.slice(0,5))),a0[24]-(arr[6]+cb[1]-total(deaths.slice(5)))];assert.deepEqual(residual,[0,0]);
  const kinds=[];for(let i=0;i<park.length;i+=3)kinds.push(park[i+1]&255);
  const terminal=seedBirth.slice(1).reduce((x,y,i)=>x+(i%3===1?y:0),0),side=seedBirth.slice(1).reduce((x,y,i)=>x+(i%3===2?y:0),0);
  console.log(JSON.stringify({kind:"actual-day",tick:stop,elapsedDays:(stop-start)/9600,seedDiagnostic,F0CohortTissue:{liveCells:F0,rootedCells:F0rooted,energy:F0energy,water:F0water,mineral:F0mineral,unknownBirthPlant:zero,otherPlantCells:other,firstSampledNoFounderCohort:firstNoFounder},
   totalTrueGrassSeedsAllParents:sumEvent(seedBirth),terminalTrueSeedsAllParents:terminal,sideTrueSeedsAllParents:side,germination:sumEvent(germ),grass:a0[11],visibleSeed:seedCount,parkedSeed:kinds.filter(x=>x===19).length,mites:a0[15],predators:a0[24],fungus:a0[18],naturalArrivals:arr,trueAnimalBirths:cb,deathByCause:deaths,popResidual:residual,water:w,minerals:m,seedBirthObserver:seedBirth,germinationObserver:germ,animalBirthObserver:b,animalDeathObserver:death,cellsSha:sha(Buffer.from(grid)),birthSha:sha(Buffer.from(births.buffer,births.byteOffset,births.byteLength)),observedWallMs:Date.now()-ts}));
 }
 console.log(JSON.stringify({kind:"real-compute",wallMs:Date.now()-ts,cpu:process.cpuUsage(cpu),peakRssKiB:process.resourceUsage().maxRSS}));
}finally{e.__wbg_universe_free(u,0)}
