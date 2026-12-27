/* New independent four-factor v330 natural-arrival field research.
   Pure committed WORLD-02 generator plus separately paid fungal openings.
   Only run official build-produced/released WASM after digest verification. */
const assert=require("node:assert/strict"),crypto=require("node:crypto"),fs=require("node:fs");
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22},sha=b=>crypto.createHash("sha256").update(b).digest("hex");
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

function pond(u,e,n,map){
const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),n*n*4),w=map.waterMask,h=map.height;let on=0,core=[],all=0;
for(let x=0;x<n;x++)for(let y=0;y<n;y++){const i=x*n+y;if(grid[4*i]!==3)continue;all++;if(w[x]&&y<=h[x]+1&&y>=h[x]-n*.04){on++;core.push(i);}}
let max=0;const vis=new Set;for(const start of core){if(vis.has(start))continue;const q=[start];vis.add(start);for(let head=0;head<q.length;head++){const i=q[head],x=i/n|0,y=i%n;
for(const j of [x?n*(x-1)+y:-1,x+1<n?n*(x+1)+y:-1,y?i-1:-1,y+1<n?i+1:-1]){
 if(j<0||vis.has(j)||grid[4*j]!==3)continue;vis.add(j);q.push(j);}}max=Math.max(max,q.length);}return [on,max,all];
}
// Native colonization substrate and edible-food patch counts sampled from
// actual current terrain. These count physically eligible local ground
// opportunities, NOT visits, births, or an estimate of exact movement paths.
function feedingNeighborhood(grid,heat,n){
 const id=i=>grid[4*i],energy=i=>grid[4*i+1],neighbors=i=>{const x=Math.floor(i/n),y=i%n,q=[];for(let dx=-1;dx<=1;dx++)for(let dy=-1;dy<=1;dy++){if(dx===0&&dy===0)continue;if(x+dx>=0&&x+dx<n&&y+dy>=0&&y+dy<n)q.push((x+dx)*n+y+dy);}return q;};
 const edible=i=>[11,18,19,25,28].includes(id(i)),hazard=i=>[6,8,12].includes(id(i));
 let eligibleGround=0,grassReady=0,foodReady=0,alternativeBlocked=0,leafStemNoPrey=0,mitesNoAdjacentFood=0,mitesAdjacentFungus=0,mitesAdjacentGrass=0,mitesAdjacentSeed=0,mitesW0=0,mitesN0=0,mitesCells=0;
 for(let i=0;i<n*n;i++){
  const s=id(i),x=Math.floor(i/n),y=i%n;
  if(s===15){const adj=neighbors(i);mitesCells++;mitesNoAdjacentFood+=Number(!adj.some(edible));mitesAdjacentFungus+=Number(adj.some(k=>id(k)===18));mitesAdjacentGrass+=Number(adj.some(k=>id(k)===11));mitesAdjacentSeed+=Number(adj.some(k=>id(k)===19||id(k)===25));mitesW0+=Number((grid[4*i+2]&15)===0);mitesN0+=Number((grid[4*i+2]>>>4)===0);}
  if(y===0||id(i-1)!==0||heat[i]<=0||heat[i-1]<5||heat[i-1]>37)continue;
  const W=s===22?grid[4*i+2]:s===23?(grid[4*i+1]&15):0,N=s===22?grid[4*i+1]:s===23?(grid[4*i+1]>>>4):0;if(W===0||N===0)continue;
  if(neighbors(i-1).some(hazard))continue;eligibleGround++;
  let g=0,F=0,L=0,S=0,E=0,M=0,P=0;
  for(let dx=-4;dx<=4;dx++){const xx=x+dx;if(xx<0||xx>=n)continue;const span=4-Math.abs(dx);
   for(let dy=-span;dy<=span;dy++){const yy=y+dy;if(yy<0||yy>=n)continue;const j=xx*n+yy,k=id(j);if(k===11&&energy(j)>=40)g++;if(k===18)F++;if(k===28&&energy(j)>=20)L++;if(k===27)S++;if(k===15)M++;if(k===24)P++;if(edible(j)&&(k!==11||energy(j)>=40))E++;}
  }
  // Exclude the source predator precedence when identifying the alternative
  // food-only block, keeping predator opportunities separately.
  const pred=L>=3&&S>0&&P===0;if(pred&&M===0)leafStemNoPrey++;
  if(!pred&&M<2){if(g>=4)grassReady++;if(E>=4)foodReady++;if(E>=4&&g<4)alternativeBlocked++;}
 }
 return {eligibleGround,grassReady,foodReady,alternativeBlocked,leafStemNoPrey,mitesCells,mitesNoAdjacentFood,mitesAdjacentFungus,mitesAdjacentGrass,mitesAdjacentSeed,mitesW0,mitesN0};
}
function runFoodField(n,map,stops){
 const e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n),ts=Date.now(),tc=process.cpuUsage(),rows=[];
 const vec=name=>{const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}};
 const ev=v=>v.slice(1).reduce((a,x,i)=>a+(i%3===0?0:x),0),sum=a=>a.reduce((x,y)=>x+y,0);
 try{
  new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n).set(map.cells);e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).set(map.heat);e.universe_flush_undos(u);
  let last=0,stock=null;
  for(const tick of stops){for(let j=last;j<tick;j++)e.universe_tick(u);last=tick;assert.equal(e.universe_simulation_ticks(u),tick);
   const s=vec("ecology_stats"),w=vec("ecology_water_ledger"),m=vec("ecology_mineral_ledger"),arr=vec("natural_colony_arrivals"),b=vec("animal_birth_observation"),d=vec("animal_death_observation");if(!stock)stock=[s[25],s[26]];
   assert.deepEqual([s[25],s[26]],stock);assert.deepEqual([sum(w),sum(m)],stock);
   const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),heat=new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n),food=feedingNeighborhood(grid,heat,n);assert.equal(food.mitesCells,s[15]);
   const births=[0,0],death=Array(10).fill(0);for(let k=1;k<b.length;k+=3){births[0]+=b[k+1];births[1]+=b[k+2];}for(let k=1;k<d.length;k+=11)for(let j=0;j<10;j++)death[j]+=d[k+1+j];
   rows.push({tick,germ:ev(vec("grass_germination_observation")),grassBirths:ev(vec("grass_seed_birth_observation")),grass:s[11],seed:s[19],fungus:s[18],mites:s[15],predators:s[24],trees:s.slice(27,31),pool:pond(u,e,n,map),water:w,minerals:m,food,actualArrivals:arr,actualBirthCheckpoint:b,actualBirths:births,actualDeathCheckpoint:d,actualDeathsByCause:death,populationResidual:[s[15]-(arr[5]+births[0]-sum(death.slice(0,5))),s[24]-(arr[6]+births[1]-sum(death.slice(5)))],cellsSha:sha(Buffer.from(grid))});
  }
  assert(rows.every(r=>r.populationResidual.every(x=>x===0)),"actual animal population receipts diverged");
  return {rows,wallMs:Date.now()-ts,cpu:process.cpuUsage(tc),peakRssKiB:process.resourceUsage().maxRSS};
 }finally{e.__wbg_universe_free(u,0);}
}

const cases={
 "grass-300":{n:300,environment:"grassland",seed:"arrival-factor12-grass-01",paid:false,days:12},
 "wet-450":{n:450,environment:"wetland",seed:"arrival-factor12-wet-01",paid:false,days:4},
 "fungal-300":{n:300,environment:"grassland",seed:"arrival-factor12-fungal-01",paid:true,days:4},
 "fungal-450":{n:450,environment:"wetland",seed:"arrival-factor12-fungal-02",paid:true,days:12}
};
const name=process.argv[2],c=cases[name];assert(c,"predeclared map only");
const {n,environment,seed,paid,days}=c;const map=generateWorld(n,seed,environment,S),g=map.cells,h=map.height,receipts=[];
const before=sha(g),at=(x,y)=>(x*n+y)*4;
if(paid){
 const selected=[];
 for(let x=5;x<n-8;x++){
  if(selected.some(a=>Math.abs(a-x)<18))continue;
  const xs=[x,x+1,x+2,x+3];
  if(!xs.every(a=>!map.waterMask[a]&&g[at(a,h[a]-1)]===0&&g[at(a,h[a])]===22&&g[at(a,h[a])+1]>=2&&g[at(a,h[a])+2]>=2&&map.heat[a*n+h[a]-1]>=5))continue;
  if(Math.max(...xs.map(a=>h[a]))-Math.min(...xs.map(a=>h[a]))>1)continue;
  selected.push(x);
  for(const a of xs){
   const i=at(a,h[a]),j=i-4, old=[...g.slice(i,i+4)];
   g[i+1]--;g[i+2]--;g.set([18,30,1,0],j);
   receipts.push({donor:i/4,site:j/4,old,new:[...g.slice(i,i+4)],fungus:[...g.slice(j,j+4)],paid:[1,1]});
  }
  if(selected.length===4)break;
 }
 assert.equal(receipts.length,16,"all four actual paid food clusters required");
}
const stops=[0,256,2048,4096,9600,19200,38400];if(days===12)stops.push(76800,115200);
console.log(JSON.stringify({kind:"plan",name,n,environment,seed,days,openingBefore:before,opening:sha(g),initialSeedCount:map.ledger.seeds,simulationSeed:map.terrain.simulationSeed,receipts}));
if(process.argv.includes("--plan"))process.exit(0);
const p=process.env.SAND_RESEARCH_WASM,wanted=process.env.EXPECT_WASM_SHA;
assert(p&&/^[0-9a-f]{64}$/.test(wanted||""));
const wasm=fs.readFileSync(p);assert.equal(sha(wasm),wanted);
const wm=new WebAssembly.Module(wasm),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(wm)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name);};}
console.log(JSON.stringify({kind:"actual",name,wasmSha256:wanted,...runFoodField(n,map,stops)}));
