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
const engine=process.argv[2],path=process.env.SAND_RESEARCH_WASM,wanted=process.env.EXPECT_WASM_SHA;assert(path&&/^[0-9a-f]{64}$/.test(wanted||"")&&["priority","stock"].includes(engine));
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
 'grass-300':{n:300,environment:'grassland',seed:'native-mother-cycle-grass-20261227-02'},
 'wet-300':{n:300,environment:'wetland',seed:'native-mother-cycle-wet-20261227-02'}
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
 const sequence=[start,...Array.from({length:34},(_,i)=>start+(i+1)*9600),normalExpiry,start+35*9600,start+36*9600,start+38*9600,start+42*9600];
 console.log(JSON.stringify({kind:"plan",engine,wasmSha256:wanted,name,n,environment,seed,simulationSeed:map.terrain.simulationSeed,start,normalExpiry,founderStamp:stamp,assignedNormalPhaseCount:normalExpiry/phase,normalLifeRemainingTicks:normalExpiry-start,founders:100,initialAnimals:0,initialSeeds:0,originTerrainSHA:rawOpening,opening,birthOpening,retiredInitialNaturalSeeds:returned,receipts,stock:before,candidateGroundColumns:xs.length,stops:sequence,
 scope:"actual native total true grass seed births across all parents; F0 tissue with unique native stamp tracked separately; no claim individual founder count/true F0 births"}));
 if(process.argv.includes("--native-opening")){
   const out=process.env.SAND_NATIVE_OPENING_OUT;assert(out);
   fs.mkdirSync(out,{recursive:false});
   const capture=(name,p,len)=>{const b=Buffer.from(new Uint8Array(e.memory.buffer,p,len));fs.writeFileSync(out+"/"+name,b,{flag:"wx"});return {bytes:b.length,sha256:sha(b)}};
   const files={cells:capture("cells.bin",e.universe_cells(u),4*num),birth:capture("birth.bin",e.universe_birth_stamps(u),2*num),temperature:capture("temperature.bin",e.universe_temperatures(u),2*num),wind:capture("wind.bin",e.universe_winds(u),4*num),burn:capture("burn.bin",e.universe_burns(u),4*num)};
   assert.equal(files.cells.sha256,opening);assert.equal(files.birth.sha256,birthOpening);
   const rng=vector(u,"simulation_random_state"),weather=vector(u,"weather_checkpoint").map(v=>v|0);
   assert.equal(e.universe_simulation_ticks(u),start);
   fs.writeFileSync(out+"/opening.json",JSON.stringify({engine,wanted,name,n,start,normalExpiry,founders,receipts,opening,birthOpening,stock:before,simulationSeed:map.terrain.simulationSeed,rng,weather,files,observations:{seed:vector(u,"grass_seed_birth_observation"),germ:vector(u,"grass_germination_observation"),birth:vector(u,"animal_birth_observation"),death:vector(u,"animal_death_observation"),arrivals:vector(u,"natural_colony_arrivals"),shared:vector(u,"shared_bed_checkpoint"),water:vector(u,"ecology_water_ledger"),minerals:vector(u,"ecology_mineral_ledger")}},null,2)+"\n",{flag:"wx"});
   process.exit(0);
 }
 throw Error("Opening-export mode required");
}finally{e.__wbg_universe_free(u,0)}
