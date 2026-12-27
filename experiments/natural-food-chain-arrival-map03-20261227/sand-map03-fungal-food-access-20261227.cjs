/* Independent MAP-02 mountain ridge / paid-pool probe, process-local on the unmodified production v330 WASM. It neither builds nor deploys the game. Supplied WASM must match the pinned production digest below. */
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

function ridge(w,n,arm="ridge") {
  const cells=w.cells.slice(),u=new Uint32Array(cells.buffer),base=new Uint32Array(w.cells.buffer,w.cells.byteOffset,w.cells.length/4),h=w.height;
  const idx=(x,y)=>x*n+y, get=(x,y)=>base[idx(x,y)]&255, xs=Array.from({length:n},(_,x)=>x);
  const dry=x=>x>=4&&x<n-4&&!w.waterMask.slice(x-3,x+4).some(Boolean);
  const seeded=x=>get(x,h[x]-1)===19;
  const anchors=xs.filter(x=>dry(x)&&seeded(x)).sort((x,y)=>h[y]-h[x]||x-y);
  const core=[];
  for(const x of anchors){if(core.every(y=>Math.abs(x-y)>=Math.ceil(n*.10)))core.push(x);if(core.length===5)break;}
  if(core.length<2)return {world:{...w,cells},meta:{fallback:true,core}};
  const distance=x=>Math.min(...core.map(y=>Math.abs(x-y)));
  const recv=xs.filter(x=>dry(x)&&distance(x)<=Math.ceil(n*.045)).sort((x,y)=>distance(x)-distance(y)||h[y]-h[x]||x-y);
  const donors=xs.filter(x=>dry(x)&&!seeded(x)&&distance(x)>Math.ceil(n*.045))
    .sort((x,y)=>h[x]-h[y]||x-y);
  const m=Math.min(Math.round(.08*n),recv.length,donors.length),pairs=[];
  for(let z=0;z<m;z++){
    const x=donors[z],v=recv[z],a=idx(x,h[x]),b=idx(v,h[v]);let d=0,f=0;
    while((u[a+d]&255)===22)d++;while((u[b+f]&255)===22)f++;
    if(!d||!f||h[v]+f+d>=n-1||h[x]>=h[v])continue;
    for(let j=0;j<d;j++){if((u[b+f+j]&255)!==13)throw Error("bedrock unavailable"); const t=u[b+f+j];u[b+f+j]=u[a+j];u[a+j]=t;}
    if(arm==="pocket")for(let j=0;j<Math.min(2,d,f);j++){const top=b+j,deep=b+f+d-1-j;[u[top],u[deep]]=[u[deep],u[top]];}
    pairs.push([x,v,d,f]);
  }
  return {world:{...w,cells},meta:{core,pairs,fallback:false}};
}
const assert=require("node:assert/strict"),crypto=require("node:crypto"),fs=require("node:fs"),S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22},sha=b=>crypto.createHash("sha256").update(b).digest("hex"),suite=(s,n)=>Array.from({length:n},(_,i)=>"rw2-"+s+"-"+String(i+1).padStart(2,"0"));
function audit(w,v,meta,n){
 const src=w.cells,dst=v.cells,h=w.height;
 let exposed=0,deep=[],drybottom=0,maxGain=0,soil0=0,soil1=0,m0=0,m1=0,w0=0,w1=0,wet=0,seed=0,near=0;
 let mat0=new Map,mat1=new Map;const U=new Uint32Array(src.buffer),V=new Uint32Array(dst.buffer);
 for(let i=0;i<U.length;i++){
  mat0.set(U[i],(mat0.get(U[i])||0)+1);mat1.set(V[i],(mat1.get(V[i])||0)+1);
  const j=i*4,x=Math.floor(i/n),y=i%n,a=src[j],b=dst[j];if(a===22){soil0++;m0+=src[j+1];w0+=src[j+2];}if(b===22){soil1++;m1+=dst[j+1];w1+=dst[j+2];}
  if(a===3||b===3){assert.equal(a,b);wet++;}if(a===19||b===19){assert.equal(a,b);assert.equal(dst[j+4],22);assert(dst[j+5]>0&&dst[j+6]>0);seed++;}
  if(w.waterMask[x])assert.equal(U[i],V[i]);if(a===1||b===1)assert.equal(a,b);
 }
 assert.deepEqual(mat0,mat1);assert.equal(soil0,soil1);assert.equal(m0,m1);assert.equal(w0,w1);assert.equal(m0,w.ledger.minerals);assert.equal(w0,w.ledger.soilWater);assert.equal(seed,w.ledger.seeds);assert.equal(wet,w.ledger.liquid);
 const c=(x,y,arr)=>(arr[(x*n+y)*4]);
 for(let x=0;x<n;x++){
  const y=h[x],a=c(x,y,src),b=c(x,y,dst);
  if(b===13&&a===22)exposed++;
  let d=0,e=0;while(c(x,y+d,src)===22)d++;while(c(x,y+e,dst)===22)e++;
  if(c(x,y-1,src)===19&&e>=1.5*d)deep.push(x);
  if(c(x,y-1,src)===19&&dst[(x*n+y)*4+2]>src[(x*n+y)*4+2])near++;
  if(w.waterMask[x]&&(c(x,y-1,dst)!==3||b!==22||dst[(x*n+y)*4+2]===0))drybottom++;
  maxGain=Math.max(maxGain,e-d);
 }
 const ok=exposed>=Math.ceil(n*.06)&&exposed<=Math.ceil(n*.10)&&deep.length>=2&&deep.at(-1)-deep[0]>=Math.ceil(n*.10)&&drybottom===0;
 return {ok,exposed,deep:deep.length,span:deep.length?deep.at(-1)-deep[0]:0,maxGain,wet,seed,near,hash:sha(dst),deepXs:deep};
}
function paidBed(q,n,arm){
 const cells=q.cells.slice(),src=q.cells,h=q.height,mask=q.waterMask;const P=[],D=[],R=[];
 const wetx=Array.from({length:n},(_,x)=>x).filter(x=>mask[x]),l=wetx[0],r=wetx.at(-1);if(l==null)throw Error("no pond");
 for(let dy=0;dy<n;dy++)for(let x=0;x<n;x++){const y=h[x]+dy;if(y>=n-1)continue;const i=(x*n+y)*4;if(src[i]!==22)continue;
 if(mask[x]){if(src[i+2]<6)P.push(i);}
 else if((x<l-4||x>r+4)&&dy>=6){if(x%2===0&&src[i+2]>1)D.push(i);if(x%2===1&&src[i+2]<6)R.push(i);}
 }
 const cap=(arr,side)=>arr.reduce((a,i)=>a+(side===1?src[i+2]-1:6-src[i+2]),0);
 const dose=Math.min(cap(P,0),cap(R,0),cap(D,1));const targets=arm==="bed"?P:R;let rem=dose;
 for(const i of D){if(!rem)break;let a=Math.min(rem,cells[i+2]-1);cells[i+2]-=a;rem-=a;}assert.equal(rem,0);rem=dose;
 for(const i of targets){if(!rem)break;let a=Math.min(rem,6-cells[i+2]);cells[i+2]+=a;rem-=a;}assert.equal(rem,0);
 assert.equal(cap(P,0),dose,"all pond demand paid");return {world:{...q,cells},dose,nb:P.length};
}
function pond(u,e,n,map){
const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),n*n*4),w=map.waterMask,h=map.height;let on=0,core=[],all=0;
for(let x=0;x<n;x++)for(let y=0;y<n;y++){const i=x*n+y;if(grid[4*i]!==3)continue;all++;if(w[x]&&y<=h[x]+1&&y>=h[x]-n*.04){on++;core.push(i);}}
let max=0;const vis=new Set;for(const start of core){if(vis.has(start))continue;const q=[start];vis.add(start);for(let head=0;head<q.length;head++){const i=q[head],x=i/n|0,y=i%n;
for(const j of [x?n*(x-1)+y:-1,x+1<n?n*(x+1)+y:-1,y?i-1:-1,y+1<n?i+1:-1]){
 if(j<0||vis.has(j)||grid[4*j]!==3)continue;vis.add(j);q.push(j);}}max=Math.max(max,q.length);}return [on,max,all];
}
const pdir="sand-r390-r391-r392-evidence-20261227/public-v330/",hashTarget="87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d",wasm=fs.readFileSync(process.env.SAND_V330_WASM||pdir+"867aef13b9199a2a132b.module.wasm");assert.equal(sha(wasm),hashTarget);
const wm=new WebAssembly.Module(wasm),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(wm)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name);};}
function execute(n,map,stops){
const e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n),ts=Date.now(); const vec=name=>{const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}};
const ev=v=>v.slice(1).reduce((a,x,i)=>a+(i%3===0?0:x),0);
try{const cells=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);cells.set(map.cells);
e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).set(map.heat);e.universe_flush_undos(u);
let last=0,initial=null;const rows=[];
for(const t of stops){for(let j=last;j<t;j++)e.universe_tick(u);last=t;assert.equal(e.universe_simulation_ticks(u),t);const a=vec("ecology_stats"),g=ev(vec("grass_germination_observation")),b=ev(vec("grass_seed_birth_observation"));if(!initial)initial=[a[25],a[26]];assert.deepEqual([a[25],a[26]],initial,n+" stock at "+t);rows.push([t,g,b,a[11],a[19],a[3],a[25],a[26],...pond(u,e,n,map)]);}return {rows,ms:Date.now()-ts};
}finally{e.__wbg_universe_free(u,0);}}

// Finite biotic opening from the already retained MAP-02 mountain geometry.
// Compare two independent factors: initial tree seeds and forest litter. The
// matched inactive arm pays the exact same resources but puts them into
// existing surface soil at the same positions. The unmodified pocket is a
// separate real-world control. Never use opening seed counts as births.
function grove(base,n,meta){
 const h=base.height,c=base.cells,at=(x,y)=>(x*n+y)*4,near=(x,rad)=>Array.from({length:2*rad+1},(_,i)=>x+i-rad).some(v=>v>=0&&v<n&&c[at(v,h[v]-1)]===19);
 const valid=(x,w,minerals,minDist=1)=>x>=5&&x<n-5&&!base.waterMask[x]&&c[at(x,h[x]-1)]===0&&c[at(x,h[x])]===22&&c[at(x,h[x])+1]>0&&c[at(x,h[x])+1]+minerals<=15&&c[at(x,h[x])+2]>0&&c[at(x,h[x])+2]+w<=6&&base.heat[x*n+h[x]-1]>=5&&!near(x,minDist);
 const chosen=[],used=new Set();
 const depth=x=>{let d=0;while(h[x]+d<n-1&&c[at(x,h[x]+d)]===22)d++;return d;};
 const deepCore=meta.pairs.map(p=>p[1]);const all=Array.from({length:n},(_,x)=>x),nativeDepth=all.filter(x=>!base.waterMask[x]&&depth(x)>0).map(depth).sort((a,b)=>a-b),median=nativeDepth[Math.floor(nativeDepth.length/2)];
 const deep=all.filter(x=>valid(x,1,1,3)&&depth(x)>=median&&deepCore.some(k=>Math.abs(k-x)<=Math.ceil(n*.065))).sort((a,b)=>depth(b)-depth(a)||h[b]-h[a]||a-b);
 // Two local but not covering existing grass patches. Do not move the
 // original grass seeds or invent mineral/water. Trees are deliberately sparse.
 for(const x of deep){
  if(chosen.some(p=>Math.abs(p.x-x)<Math.ceil(n*.12)))continue;
  const options=[x-2,x+2,x-3,x+3,x-4,x+4].filter(v=>valid(v,2,3,1)&&!used.has(v));
  if(options.length<1)continue;
  const xs=options.slice(0,2);
  chosen.push({x,litter:xs});used.add(x);xs.forEach(i=>used.add(i));if(chosen.length>=4)break;
 }
 const sites=[];
 for(const p of chosen){sites.push({x:p.x,type:"tree",w:1,mineral:1});for(const x of p.litter)sites.push({x,type:"litter",w:2,mineral:3});}
 assert.equal(new Set(sites.map(x=>x.x)).size,sites.length);
 const paid=c.slice(),receipts=[];
 for(const s of sites){
  let w=s.w,m=s.mineral;
  for(let y=h[s.x]+6;y<n-1;y++){if(!w&&!m)break;const i=at(s.x,y);
   if(paid[i]!==22)break;let a=Math.min(w,Math.max(0,paid[i+2]-1)),b=Math.min(m,Math.max(0,paid[i+1]-1));
   if(a||b){const before=[paid[i+1],paid[i+2]];paid[i+2]-=a;paid[i+1]-=b;w-=a;m-=b;receipts.push({x:s.x,y,paidW:a,paidN:b,before,after:[paid[i+1],paid[i+2]]});}
  }
  assert.equal(w+m,0,"Insufficient paid deep soil reserve");
 }
 const arms={pocket:base};
 for(const name of ["soil-only","tree-only","litter-only","tree-litter"]){
  const v=paid.slice();
  for(const s of sites){
   const j=at(s.x,h[s.x]-1),active=s.type==="tree"?name.includes("tree"):name.includes("litter");
   if(active){assert.equal(v[j],0);if(s.type==="tree")v.set([25,25,1,0],j);else v.set([23,50,0,0],j);}
   else{v[j+5]+=s.mineral;v[j+6]+=s.w;}
  }
  arms[name]={...base,cells:v};
 }
 const measure=v=>{let w=0,m=0,seed=0,tree=0,litter=0;
  for(let i=0;i<v.length;i+=4){const id=v[i];if(id===22){w+=v[i+2];m+=v[i+1];}
   if(id===3)w++;
   if(id===19){seed++;w+=v[i+2]&15;m+=1+(v[i+2]>>>4);}
   if(id===25){tree++;w+=v[i+2]&15;m+=1+(v[i+2]>>>4);}
   if(id===23){litter++;w+=v[i+1]&15;m+=v[i+1]>>>4;}
   if(c[i]===3||id===3||c[i]===19||id===19||base.waterMask[Math.floor(i/4/n)])assert.deepEqual([...v.subarray(i,i+4)],[...c.subarray(i,i+4)]);
  }return {w,m,seed,tree,litter};
 };
 const orig=measure(c),audit=Object.fromEntries(Object.entries(arms).map(([name,v])=>[name,measure(v.cells)]));
 for(const q of Object.values(audit)){assert.deepEqual([q.w,q.m,q.seed],[orig.w,orig.m,orig.seed]);}
 return {arms,receipt:{sites,chosen,receipts,audit,treeCount:chosen.length,litterCount:sites.length-chosen.length}};
}
function executeGrove(n,map,stops){
 const e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n),ts=Date.now();
 const vec=name=>{const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}};
 const ev=v=>v.slice(1).reduce((a,x,i)=>a+(i%3===0?0:x),0),sum=a=>a.reduce((x,y)=>x+y,0);
 try{
  new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n).set(map.cells);e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).set(map.heat);e.universe_flush_undos(u);
  let last=0,initial=null,rows=[];
  for(const t of stops){
   for(let j=last;j<t;j++)e.universe_tick(u);last=t;
   assert.equal(e.universe_simulation_ticks(u),t);
   const a=vec("ecology_stats"),g=ev(vec("grass_germination_observation")),b=ev(vec("grass_seed_birth_observation")),w=vec("ecology_water_ledger"),m=vec("ecology_mineral_ledger"),colony=vec("natural_colony_arrivals");
   if(!initial)initial=[a[25],a[26]];assert.deepEqual([a[25],a[26]],initial);
   assert.deepEqual([sum(w),sum(m)],initial);
   rows.push({tick:t,germ:g,births:b,grass:a[11],seed:a[19],fungus:a[18],mites:a[15],predators:a[24],trees:a.slice(27,31),organic:a[23],liquid:a[3],pool:pond(u,e,n,map),water:w,minerals:m,naturalColonyActual:colony,cellsSha:sha(Buffer.from(new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n)))});
  }return {rows,ms:Date.now()-ts,cpu:process.cpuUsage(),peakRssKiB:process.resourceUsage().maxRSS};
 }finally{e.__wbg_universe_free(u,0);}
}

// Independent equal-stock early woody root-access factor from the retained
// prior positive tree-only arm. No new species or injected resources. A
// nearby root bed receives the exact existing W and/or N instead of the
// same respective payment being delivered to far unseeded ordinary soil.
function earlyRootAccess(base,n,sites){
 const h=base.height,src=base.cells,idx=(x,y)=>(x*n+y)*4,roots=sites.filter(s=>s.type==="tree").map(s=>s.x);
 const nearGrass=x=>[-1,0,1].some(d=>x+d>=0&&x+d<n&&src[idx(x+d,h[x+d]-1)]===19);
 const good=(x,y)=>x>0&&x<n-1&&y>=h[x]&&y<n-1&&!base.waterMask[x]&&src[idx(x,y)]===22&&!nearGrass(x);
 const span=n*.065;const remote=[];
 for(let x=1;x<n-1;x++){
  if(roots.some(k=>Math.abs(x-k)<=span))continue;
  for(let d=0;d<3;d++){const y=h[x]+d;if(good(x,y))remote.push({x,y,i:idx(x,y),d});}
 }
 remote.sort((a,b)=>a.d-b.d||Math.min(...roots.map(k=>Math.abs(b.x-k)))-Math.min(...roots.map(k=>Math.abs(a.x-k)))||a.x-b.x);
 const paid=src.slice(),usedR=new Set,plan=[],arms={stock:base};
 for(const x of roots){
  const y=h[x],local=[];
  for(let dx=-3;dx<=3;dx++)for(let dy=-3;dy<=3;dy++){
    if(Math.abs(dx)+Math.abs(dy)>3||x+dx<=0||x+dx>=n-1)continue;
    if(good(x+dx,y+dy))local.push({x:x+dx,y:y+dy,i:idx(x+dx,y+dy),d:Math.abs(dx)+Math.abs(dy)});
  }
  local.sort((a,b)=>a.d-b.d||a.y-b.y||a.x-b.x);
  const available=(list,byte,cap)=>list.reduce((a,z)=>a+Math.max(0,cap-src[z.i+byte]),0),rem=remote.filter(z=>!usedR.has(z.i));
  const doseW=Math.min(8,available(local,2,5),available(rem,2,5)),doseN=Math.min(8,available(local,1,7),available(rem,1,7));
  // Same actual deep donors for each factor arm; preserve >=1 unit.
  let w=doseW,m=doseN;const debits=[];
  for(let d=8;d<n&&(w||m);d++)for(const dx of [0,-1,1]){
   if(!(w||m))break;const xx=x+dx,yy=h[xx]+d,i=idx(xx,yy);
   if(!good(xx,yy))continue;
   const dw=Math.min(w,Math.max(0,paid[i+2]-1)),dn=Math.min(m,Math.max(0,paid[i+1]-1));
   if(dw||dn){const before=[paid[i+1],paid[i+2]];paid[i+2]-=dw;paid[i+1]-=dn;w-=dw;m-=dn;debits.push({i,paidW:dw,paidN:dn,before,after:[paid[i+1],paid[i+2]]});}
  }
  assert.equal(w+m,0,"finite existing deep reserve unavailable");
  // Distribute one unit per eligible physical soil cell before using its
  // second unit, avoiding an artificial all-at-one-point fertility pile.
  const fill=(list,dose,byte,cap)=>{let left=dose;const q=list.map(z=>({i:z.i,old:src[z.i+byte],value:src[z.i+byte]}));while(left){let prior=left;for(const z of q){if(!left)break;if(z.value>=cap)continue;z.value++;left--;}assert(left<prior);}return q.filter(z=>z.value>z.old).map(z=>({i:z.i,byte,old:z.old,value:z.value}));};
  const localW=fill(local,doseW,2,5),localN=fill(local,doseN,1,7),remoteW=fill(rem,doseW,2,5),remoteN=fill(rem,doseN,1,7);
  [...remoteW,...remoteN].forEach(z=>usedR.add(z.i));
  plan.push({x,y,doseW,doseN,debits,localW,localN,remoteW,remoteN});
 }
 for(const arm of ["all-remote","W-local","N-local","WN-local"]){
  const v=paid.slice();
  for(const p of plan)for(const sp of [
   ...(arm.startsWith("W")?p.localW:p.remoteW),
   ...(arm.startsWith("N")||arm==="WN-local"?p.localN:p.remoteN)]){
      assert.equal(v[sp.i+sp.byte],sp.old);v[sp.i+sp.byte]=sp.value;
   }
  arms[arm]={...base,cells:v};
 }
 const budget=w=>{let W=0,N=0,originalGrass=0,tree=0;for(let i=0;i<w.cells.length;i+=4){const a=w.cells[i],s=src[i];assert.equal(s,a,"cell identity changed");if(a===22){W+=w.cells[i+2];N+=w.cells[i+1];assert(w.cells[i+2]<=6&&w.cells[i+1]<=15);}
  else {assert.equal(new Uint32Array(w.cells.buffer)[i/4],new Uint32Array(src.buffer)[i/4]);if(a===3)W++;if(a===19||a===25){W+=w.cells[i+2]&15;N+=1+(w.cells[i+2]>>>4);if(a===19)originalGrass++;else tree++;}}
  const x=Math.floor(i/4/n);if(base.waterMask[x])assert.equal(new Uint32Array(w.cells.buffer)[i/4],new Uint32Array(src.buffer)[i/4]);
  if(a===22&&nearGrass(x)&&i/4%n<=h[x]+3)assert.equal(new Uint32Array(w.cells.buffer)[i/4],new Uint32Array(src.buffer)[i/4]);
 }return [W,N,originalGrass,tree];};
 const ref=budget(base);for(const v of Object.values(arms))assert.deepEqual(budget(v),ref);
 return {arms,receipt:{sites:roots,plan,openingBudget:ref,dose:[plan.reduce((a,z)=>a+z.doseW,0),plan.reduce((a,z)=>a+z.doseN,0)]}};
}
// Derived counts of actual physical cells and four-connected woody
// tissues; not tree individual survival/maternal labels.
function woodyContacts(grid,n,sites){
 const isT=i=>grid[i*4]>=26&&grid[i*4]<=28,soil=i=>grid[i*4]===22,org=i=>grid[i*4]===23;
 const neigh=i=>{const x=Math.floor(i/n),y=i%n;return [y>0?i-1:-1,y+1<n?i+1:-1,x>0?i-n:-1,x+1<n?i+n:-1].filter(i=>i>=0);};
 let roots=0,zeroW=0,zeroN=0,leaf=0,stem=0,rootsNoWetSoil=0,rootsNoRichSoil=0,rootsNoSoil=0,rootE=0,leafE=0;
 const sc=[],seen=new Set,comps=[];
 for(let i=0;i<n*n;i++){
   const a=grid[i*4];if(!isT(i))continue;
   if(a===26){roots++;rootE+=grid[i*4+1];zeroW+=Number((grid[i*4+2]&15)===0);zeroN+=Number((grid[i*4+2]>>>4)===0);
    const near=neigh(i).filter(soil);rootsNoWetSoil+=Number(!near.some(j=>grid[j*4+2]>0));rootsNoRichSoil+=Number(!near.some(j=>grid[j*4+1]>0));rootsNoSoil+=Number(!near.length);
   }else if(a===27)stem++;else if(a===28){leaf++;leafE+=grid[i*4+1];}
   if(seen.has(i))continue;const q=[i];seen.add(i);let R=0,S=0,L=0,support=false;
   for(let k=0;k<q.length;k++){const j=q[k],a=grid[j*4],near=neigh(j);
    if(a===26){R++;support ||= near.some(z=>soil(z)||org(z));}else if(a===27)S++;else L++;
    for(const z of near)if(isT(z)&&!seen.has(z)){seen.add(z);q.push(z);}
   }
   comps.push([R,S,L,support?1:0]);
 }
 for(const x of sites){let W=0,N=0,wt=0,tree=0,root=0;for(let a=Math.max(0,x-4);a<=Math.min(n-1,x+4);a++)for(let y=0;y<n;y++){
  const i=a*n+y;if(soil(i)){W+=grid[i*4+2];N+=grid[i*4+1];wt+=Number(grid[i*4+2]>0);}
  if(isT(i)){tree++;root+=Number(grid[i*4]===26);}
 }sc.push({x,soilW:W,soilN:N,wetSoil:wt,woodyCellsIn9Columns:tree,rootCellsIn9Columns:root});}
 return {roots,leaf,stem,zeroW,zeroN,rootsNoWetSoil,rootsNoRichSoil,rootsNoSoil,rootEnergy:rootE,leafEnergy:leafE,components:comps,sites:sc};
}
function runRootField(n,map,stops,sites){
 const e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n),ts=Date.now(),tc=process.cpuUsage(),rows=[];
 const vec=name=>{const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}};
 const ev=v=>v.slice(1).reduce((a,x,i)=>a+(i%3===0?0:x),0),sum=a=>a.reduce((x,y)=>x+y,0);
 try{
  new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n).set(map.cells);e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).set(map.heat);e.universe_flush_undos(u);
  let last=0,stock=null;
  for(const tick of stops){for(let j=last;j<tick;j++)e.universe_tick(u);last=tick;assert.equal(e.universe_simulation_ticks(u),tick);
   const s=vec("ecology_stats"),w=vec("ecology_water_ledger"),m=vec("ecology_mineral_ledger");if(!stock)stock=[s[25],s[26]];
   assert.deepEqual([s[25],s[26]],stock);assert.deepEqual([sum(w),sum(m)],stock);
   const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),contacts=woodyContacts(grid,n,sites);
   assert.deepEqual([contacts.roots,contacts.stem,contacts.leaf],s.slice(28,31));
   rows.push({tick,germ:ev(vec("grass_germination_observation")),births:ev(vec("grass_seed_birth_observation")),grass:s[11],seed:s[19],mites:s[15],fungus:s[18],predator:s[24],trees:s.slice(27,31),pool:pond(u,e,n,map),water:w,minerals:m,contacts,cellsSha:sha(Buffer.from(grid))});
  }
  return {rows,wallMs:Date.now()-ts,cpu:process.cpuUsage(tc),peakRssKiB:process.resourceUsage().maxRSS};
 }finally{e.__wbg_universe_free(u,0);}
}

/* Independent new paid hydrated soil reservoir and mineral orientation:
   shallow horizontally connected fertilizer beside existing roots versus
   deeper mineral with identical W field and stock. V330 engine is fixed. */
function mineralNativeFixture(orientation,wet,source,target){
 const n=11,e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n);
 const vec=name=>{const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}};
 const i=5*n+5,j=(orientation==="horizontal"?6*n+5:5*n+6);
 try{
  const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);
  for(let k=0;k<n*n;k++)grid.set([1,0,0,0],4*k);
  grid.set([22,source,wet?3:0,0],4*i);grid.set([22,target,wet?3:0,0],4*j);
  e.universe_seed_initial_simulation(u,39193);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  let first=null,last=0,rows=[];
  for(const t of [0,8,64,512,2048]){
    for(let k=last;k<t;k++)e.universe_tick(u);last=t;
    const a=vec("ecology_stats");if(!first)first=[a[25],a[26]];
    assert.deepEqual([a[25],a[26]],first);
    const g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);
    for(let k=0;k<n*n;k++)assert.equal(g[4*k],k===i||k===j?22:1);
    rows.push([t,g[4*i+1],g[4*j+1],g[4*i+2],g[4*j+2],a[25],a[26]]);
  }
  return {orientation,wet,source,target,rows};
 }finally{e.__wbg_universe_free(u,0);}
}
function reservoir(base,n,sites){
 const src=base.cells,h=base.height,idx=(x,y)=>(x*n+y)*4;
 const roots=sites.filter(s=>s.type==="tree").map(s=>s.x),grassNear=x=>[-1,0,1].some(k=>x+k>=0&&x+k<n&&src[idx(x+k,h[x+k]-1)]===19);
 const good=(x,y)=>x>0&&x<n-1&&y>=h[x]&&y<n-1&&!base.waterMask[x]&&src[idx(x,y)]===22&&!grassNear(x);
 const P=[],usedFar=new Set,usedLocal=new Set;
 for(const x of roots){
  const y=h[x],q=[{x,y,d:0}],seen=new Set([idx(x,y)]);assert(good(x,y));
  for(let k=0;k<q.length;k++){
   const a=q[k];if(a.d>=10)continue;
   for(const [xx,yy] of [[a.x-1,a.y],[a.x+1,a.y],[a.x,a.y-1],[a.x,a.y+1]]){
    if(Math.abs(xx-x)>6||yy-y>10||!good(xx,yy))continue;
    const j=idx(xx,yy);if(seen.has(j))continue;
    seen.add(j);q.push({x:xx,y:yy,d:a.d+1});
   }
  }
  const cells=q.map(a=>({...a,i:idx(a.x,a.y)})).sort((a,b)=>a.d-b.d||a.y-b.y||a.x-b.x);
  // Near root, a horizontal corridor exists only when every intervening
  // original soil cell in its own row is physically present and eligible.
  const lateral=cells.filter(a=>Math.abs(a.x-x)>=1&&Math.abs(a.y-y)<=2&&Array.from({length:Math.abs(a.x-x)+1},(_,k)=>x+Math.sign(a.x-x)*k).every(xx=>good(xx,a.y))).sort((a,b)=>a.d-b.d||a.y-b.y||a.x-b.x);
  // Retain actual connected below-root stock separately for an orientation
  // control. Receipt geometry is distinct; it is not a mere dose change.
  const vertical=cells.filter(a=>Math.abs(a.x-x)<=3&&a.y>=y+4).sort((a,b)=>a.d-b.d||a.y-b.y||a.x-b.x);
  if(!lateral.length||!vertical.length) {P.push({x,y,reason:"no actual connected lateral or below-root soil strip",dW:0,dN:0,water:[],lateral:[],vertical:[],far:[],debits:[]});continue;}
  const cap=(list,byte,limit)=>list.reduce((a,z)=>a+Math.max(0,limit-src[z.i+byte]),0);
  const far=[];for(let xx=1;xx<n-1;xx++)if(roots.every(k=>Math.abs(k-xx)>Math.ceil(n*.075)))for(let dd=0;dd<4;dd++){
   const yy=h[xx]+dd,i=idx(xx,yy);if(good(xx,yy)&&!usedFar.has(i))far.push({x:xx,y:yy,i,d:dd});
  }
  far.sort((a,b)=>a.d-b.d||Math.min(...roots.map(k=>Math.abs(b.x-k)))-Math.min(...roots.map(k=>Math.abs(a.x-k)))||a.x-b.x);
  const dW=Math.min(96,cap(cells,2,5)),dN=Math.min(48,cap(lateral,1,12),cap(vertical,1,12),cap(far,1,12));
  // Maintain a shared hydrologic reservoir beyond the one-cell contact
  // zone. Fill actual soil in nearest-first BFS order, to wet capacity 5,
  // avoiding adding isolated saturated free liquid.
  const fill=(list,dose,byte,capacity)=>{let remain=dose;const writes=[];
   for(const a of list){if(!remain)break;const old=src[a.i+byte],z=Math.min(remain,Math.max(0,capacity-old));if(z){writes.push({i:a.i,byte,old,value:old+z});remain-=z;}}
   assert.equal(remain,0);return writes;
  };
  const a={x,y,dW,dN,connectedCells:cells.length,lateralCells:lateral.length,verticalCells:vertical.length,water:fill(cells,dW,2,5),lateral:fill(lateral,dN,1,12),vertical:fill(vertical,dN,1,12),far:fill(far,dN,1,12),debits:[]};
  const region=new Set(cells.map(z=>z.i));
  assert([...region].every(i=>!usedLocal.has(i)));region.forEach(i=>usedLocal.add(i));
  a.far.forEach(z=>usedFar.add(z.i));P.push(a);
 }
 const paid=src.slice();
 // Common distant deep donor pool; no same recipient or ordinary grass/pond
 // support can be debited. Existing soil water and mineral are left >=1.
 const donors=[];
 for(let x=1;x<n-1;x++){
  if(roots.some(k=>Math.abs(k-x)<=Math.ceil(n*.075)))continue;
  for(let y=h[x]+7;y<n-1;y++){
   if(!good(x,y))continue;const i=idx(x,y);
   if(usedLocal.has(i)||usedFar.has(i))continue;
   donors.push({x,y,i,d:y-h[x]});
  }
 }
 donors.sort((a,b)=>a.d-b.d||a.x-b.x);
 for(const p of P){
  let W=p.dW,N=p.dN;
  for(const d of donors){
   if(!W&&!N)break;const i=d.i,w=Math.min(W,Math.max(0,paid[i+2]-1)),m=Math.min(N,Math.max(0,paid[i+1]-1));
   if(!w&&!m)continue;const old=[paid[i+1],paid[i+2]];
   paid[i+1]-=m;paid[i+2]-=w;N-=m;W-=w;
   p.debits.push({i,paidW:w,paidN:m,before:old,after:[paid[i+1],paid[i+2]]});
  }
  assert.equal(W+N,0,"No actual donor capacity");
 }
 const arms={stock:base};
 for(const name of ["N-far","N-lateral","N-vertical"]){
  const v=paid.slice();
  for(const p of P)for(const z of [...p.water,...p[name.slice(2)]]){
   assert.equal(v[z.i+z.byte],z.old);v[z.i+z.byte]=z.value;
  }
  arms[name]={...base,cells:v};
 }
 const budget=w=>{const u=new Uint32Array(w.cells.buffer),v=new Uint32Array(src.buffer);let W=0,N=0,grass=0,tree=0;
  for(let i=0;i<u.length;i++){
   const k=4*i,id=w.cells[k],x=Math.floor(i/n),y=i%n;assert.equal(id,src[k]);
   if(id===22){W+=w.cells[k+2];N+=w.cells[k+1];assert(w.cells[k+2]<=6&&w.cells[k+1]<=15);}else{
    assert.equal(u[i],v[i]);if(id===3)W++;if(id===19||id===25){W+=w.cells[k+2]&15;N+=1+(w.cells[k+2]>>>4);if(id===19)grass++;else tree++;}
   }
   if(base.waterMask[x]||(grassNear(x)&&y<=h[x]+3))assert.equal(u[i],v[i]);
  }return [W,N,grass,tree];
 };
 const B=budget(base);for(const a of Object.values(arms))assert.deepEqual(budget(a),B);
 // Exact W field equality across all three mineral placement variants.
 for(let i=0;i<src.length;i+=4)if(src[i]===22){assert.equal(arms["N-far"].cells[i+2],arms["N-lateral"].cells[i+2]);assert.equal(arms["N-far"].cells[i+2],arms["N-vertical"].cells[i+2]);}
 return {arms,receipt:{sites:roots,plan:P,budget:B,dose:[P.reduce((a,z)=>a+z.dW,0),P.reduce((a,z)=>a+z.dN,0)],sameWField:true}};
}

// Independent delayed nutrient release factor: pack existing wet lateral
// Soil material into supported Organic, preserving exact water/minerals.
// Compare existing soil and same Organic cells at distinct real decay
// progress states rather than adding/removing resources or organisms.
function soilOrganicTiming(kind,wet,progress){
 const n=11,e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n),i=5*n+5,j=6*n+5,rows=[];
 try{
  const g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let k=0;k<n*n;k++)g.set([1,0,0,0],4*k);
  const W=wet?3:0;g.set(kind==="soil"?[22,12,W,0]:[23,12*16+W,progress,0],4*i);g.set([22,1,W,0],4*j);
  e.universe_seed_initial_simulation(u,21791);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  let firstSoil=kind==="soil"?0:null,firstN=null,last=0;
  for(const tick of [0,8,64,256,1024,2048,4096,6144,9600]){
   for(let t=last+1;t<=tick;t++){
    e.universe_tick(u);const q=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);
    if(q[4*i]===22&&firstSoil===null)firstSoil=t;
    if(q[4*j+1]>1&&firstN===null)firstN=t;
   }last=tick;
   const q=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),[p,l]=e.universe_ecology_stats(u),a=Array.from(new Uint32Array(e.memory.buffer,p,l));e.__wbindgen_free(p,l*4,4);
   assert.deepEqual([a[25],a[26]],[2*W,13]);assert.equal(q[4*j],22);
   for(let k=0;k<n*n;k++)if(k!==i&&k!==j)assert.equal(q[4*k],1);
   rows.push({tick,source:[...q.subarray(4*i,4*i+4)],neighbor:[...q.subarray(4*j,4*j+4)],stock:[a[25],a[26]],temp:new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n)[i]});
  }return {kind,wet,progress,firstSoil,firstN,rows};
 }finally{e.__wbg_universe_free(u,0);}
}

function relay(base,n,reservoirReceipt){
 const src=base.cells,h=base.height,idx=(x,y)=>(x*n+y)*4,points=[];
 const nearGrass=x=>[-1,0,1].some(k=>x+k>=0&&x+k<n&&src[idx(x+k,h[x+k]-1)]===19);
 for(const p of reservoirReceipt.plan){
  const {x,y}=p;
  // Keep the physical initial seed support Soil, all original grass
  // and actual pool columns; no direct grass seed support changes.
  const candidates=p.lateral.map(z=>({i:z.i,x:Math.floor(z.i/4/n),y:z.i/4%n})).filter(q=>{
    const dist=Math.abs(q.x-x)+Math.abs(q.y-y);
    return dist>=1&&dist<=4&&src[q.i]===22&&src[q.i+1]>0&&src[q.i+1]<=14&&src[q.i+2]>0&&src[q.i+2]<=6&&!base.waterMask[q.x]&&!nearGrass(q.x)&&q.x!==x&&q.y<n-2&&src[q.i+4]===22;
  }).sort((a,b)=>Math.abs(a.x-x)+Math.abs(a.y-y)-Math.abs(b.x-x)-Math.abs(b.y-y)||b.y-a.y||a.x-b.x);
  // One immediate lateral contact plus one sheltered further cell if
  // available. Distinct native support under the initial root is untouched.
  const near=candidates.find(q=>Math.abs(q.x-x)+Math.abs(q.y-y)===1);
  const other=candidates.find(q=>q!==near&&Math.abs(q.x-x)+Math.abs(q.y-y)>=2);
  const chosen=[near,other].filter(Boolean);
  if(!chosen.length&&candidates.length)chosen.push(candidates[0]);
  for(const q of chosen)points.push({...q,treeX:x,treeY:y,N:src[q.i+1],W:src[q.i+2]});
 }
 assert.equal(new Set(points.map(p=>p.i)).size,points.length);
 const arms={soil:base};for(const progress of [0,48,95]){
  const v=src.slice();for(const p of points)v.set([23,p.N*16+p.W,progress,0],p.i);arms["organic-"+progress]={...base,cells:v};
 }
 const budget=w=>{let W=0,N=0,grass=0,tree=0,organic=0;const altered=new Set(points.map(z=>z.i)),v=new Uint32Array(w.cells.buffer),u=new Uint32Array(src.buffer);
  for(let k=0;k<v.length;k++){let i=k*4,id=w.cells[i],x=Math.floor(k/n),y=k%n;
   if(!altered.has(i))assert.equal(v[k],u[k]);
   if(base.waterMask[x]||(nearGrass(x)&&y<=h[x]+3))assert.equal(v[k],u[k]);
   if(id===3)W++;else if(id===22){W+=w.cells[i+2];N+=w.cells[i+1];}
   else if(id===19||id===25){W+=w.cells[i+2]&15;N+=1+(w.cells[i+2]>>>4);if(id===19)grass++;else tree++;}
   else if(id===23){organic++;W+=w.cells[i+1]&15;N+=w.cells[i+1]>>>4;}
  }return {W,N,grass,tree,organic};
 };
 const stock=budget(base),audits={};for(const [name,v]of Object.entries(arms)){
  const q=budget(v);assert.deepEqual([q.W,q.N,q.grass,q.tree],[stock.W,stock.N,stock.grass,stock.tree]);
  assert.equal(q.organic,name==="soil"?0:points.length);audits[name]=q;
 }
 return {arms,receipt:{points,treeSites:reservoirReceipt.sites,unchangedSeedAndWaterRecords:true,audits,paidMaterial:[points.reduce((a,p)=>a+p.W,0),points.reduce((a,p)=>a+p.N,0)]}};
}
function runRelayField(n,map,stops,sites,points){
 const e=new WebAssembly.Instance(wm,imports).exports,u=e.universe_new(n,n),ts=Date.now(),tc=process.cpuUsage(),rows=[];
 const vec=name=>{const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}};
 const ev=v=>v.slice(1).reduce((a,x,i)=>a+(i%3===0?0:x),0),sum=a=>a.reduce((x,y)=>x+y,0);
 try{
  new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n).set(map.cells);e.universe_seed_initial_simulation(u,map.terrain.simulationSeed);e.universe_restore_simulation_ticks(u,0);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).set(map.heat);e.universe_flush_undos(u);
  let last=0,stock=null;
  for(const tick of stops){for(let j=last;j<tick;j++)e.universe_tick(u);last=tick;assert.equal(e.universe_simulation_ticks(u),tick);
   const s=vec("ecology_stats"),w=vec("ecology_water_ledger"),m=vec("ecology_mineral_ledger");if(!stock)stock=[s[25],s[26]];
   assert.deepEqual([s[25],s[26]],stock);assert.deepEqual([sum(w),sum(m)],stock);
   const grid=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),contacts=woodyContacts(grid,n,sites),heat=new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n);
   assert.deepEqual([contacts.roots,contacts.stem,contacts.leaf],s.slice(28,31));
   const fixedRelayCoordinates=points.map(z=>({i:z.i,at:[...grid.slice(z.i,z.i+4)],temp:heat[z.i/4]}));
   // Coordinates are fixed physical observation sites, never asserted to
   // follow an organic individual if native movement occurs.
   rows.push({tick,germ:ev(vec("grass_germination_observation")),births:ev(vec("grass_seed_birth_observation")),grass:s[11],seed:s[19],mites:s[15],fungus:s[18],predator:s[24],trees:s.slice(27,31),organic:s[23],pool:pond(u,e,n,map),water:w,minerals:m,contacts,fixedRelayCoordinates,cellsSha:sha(Buffer.from(grid))});
  }
  return {rows,wallMs:Date.now()-ts,cpu:process.cpuUsage(tc),peakRssKiB:process.resourceUsage().maxRSS};
 }finally{e.__wbg_universe_free(u,0);}
}

// Independent decomposer-food accessibility candidate from the fresh delayed
// litter arm. Pay exactly one real W and one structural N per new initial
// Fungus; same original debit and return to actual organic in matched control.
// Neither a mite nor predator is preplaced, and no runtime injection follows.
function fungalInoculum(base,n,relayReceipt){
 const src=base.cells,h=base.height,idx=(x,y)=>(x*n+y)*4,chosen=[];
 const seeds=relayReceipt.treeSites;
 for(const treeX of seeds){
  const ps=relayReceipt.points.filter(z=>z.treeX===treeX&&z.y===h[z.x]&&src[z.i]===23&&src[z.i-4]===0&&(src[z.i+1]&15)<6&&(src[z.i+1]>>>4)<14&&base.heat[z.i/4]>0);
  if(!ps.length)continue;chosen.push(ps[0]);
 }
 const paid=src.slice(),receipts=[];
 for(const z of chosen){let W=1,N=1;
  for(let dy=6;dy<n&&(W||N);dy++){
   const y=h[z.x]+dy,i=idx(z.x,y);if(y>=n-1)break;if(paid[i]!==22)continue;
   const dw=Math.min(W,Math.max(0,paid[i+2]-1)),dn=Math.min(N,Math.max(0,paid[i+1]-1));
   if(!dw&&!dn)continue;const old=[paid[i+1],paid[i+2]];paid[i+2]-=dw;paid[i+1]-=dn;W-=dw;N-=dn;receipts.push({i,x:z.x,y,dw,dn,before:old,after:[paid[i+1],paid[i+2]]});
  }assert.equal(W+N,0,"No actual paid deep soil resource");
 }
 const reserve=paid.slice(),fungus=paid.slice();for(const p of chosen){
  const old=src[p.i+1],w=old&15,m=old>>>4;reserve[p.i+1]=(m+1)*16+(w+1);
  fungus.set([18,30,1,0],p.i-4);
 }
 const arms={fresh:base,reserve:{...base,cells:reserve},fungus:{...base,cells:fungus}};
 const audit=q=>{const v=q.cells,u=new Uint32Array(v.buffer),o=new Uint32Array(src.buffer);let W=0,N=0,F=0,grass=0,tree=0,mites=0,pred=0;
  for(let k=0;k<u.length;k++){const i=k*4,id=v[i],old=src[i],x=Math.floor(k/n);if(base.waterMask[x]||old===19||old===25||id===19||id===25)assert.equal(u[k],o[k]);
   if(id===3)W++;else if(id===22){W+=v[i+2];N+=v[i+1];}else if(id===23){W+=v[i+1]&15;N+=v[i+1]>>>4;}else if(id===19||id===25||id===18){W+=v[i+2]&15;N+=1+(v[i+2]>>>4);if(id===19)grass++;else if(id===25)tree++;else F++;}else if(id===15)mites++;else if(id===24)pred++;
  }return {W,N,F,grass,tree,mites,pred};
 };
 const origin=audit(base),audits={};for(const [name,map]of Object.entries(arms)){const q=audit(map);assert.deepEqual([q.W,q.N,q.grass,q.tree,q.mites,q.pred],[origin.W,origin.N,origin.grass,origin.tree,0,0]);assert.equal(q.F,name==="fungus"?chosen.length:0);audits[name]=q;}
 return {arms,receipt:{siteChoices:chosen,receipts,audits,actualInitialFungi:chosen.length,payment:[chosen.length,chosen.length]}};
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
   for(let dy=-span;dy<=span;dy++){const yy=y+dy;if(yy<0||yy>=n)continue;const j=xx*n+yy,k=id(j);if(k===11&&energy(j)>=40)g++;if(k===18)F++;if(k===28&&energy(j)>=20)L++;if(k===27)S++;if(k===15)M++;if(k===24)P++;if(edible(j))E++;}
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
  return {rows,wallMs:Date.now()-ts,cpu:process.cpuUsage(tc),peakRssKiB:process.resourceUsage().maxRSS};
 }finally{e.__wbg_universe_free(u,0);}
}
const n=Number(process.argv[2]),seed=process.argv[3],arm=process.argv[4];if(![300,450].includes(n)||!/^map03-fungal-food-0[12]$/.test(seed)||!["fresh","reserve","fungus"].includes(arm))throw Error("Explicit independent fixed sample and arm required");
const ordinary=generateWorld(n,seed,"mountain",S),p=ridge(ordinary,n,"pocket"),g=grove(p.world,n,p.meta),r=reservoir(g.arms["tree-only"],n,g.receipt.sites),q=relay(r.arms["N-lateral"],n,r.receipt),z=fungalInoculum(q.arms["organic-0"],n,q.receipt);
console.log(JSON.stringify({kind:"plan",n,seed,arm,priorGrove:g.receipt,priorReservoir:r.receipt,priorRelay:q.receipt,newFungi:z.receipt,opening:sha(z.arms[arm].cells)}));if(process.argv.includes("--plan"))process.exit(0);
const stops=seed.endsWith("01")?[0,256,2048,4096,9600,38400]:[0,256,2048,4096,9600];console.log(JSON.stringify({kind:"actual",n,seed,arm,...runFoodField(n,z.arms[arm],stops)}));

