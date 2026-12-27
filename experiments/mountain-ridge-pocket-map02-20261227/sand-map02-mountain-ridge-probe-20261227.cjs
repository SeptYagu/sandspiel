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
if(process.argv.includes("--structure")) {let rows=[];for(const n of [300,450])for(const suiteName of ["baseline","holdout"])for(const seed of suite(suiteName,suiteName==="baseline"?16:8)){
 const w=generateWorld(n,seed,"mountain",S),immutable=sha(w.cells);
 let v=ridge(w,n,"pocket"),a=audit(w,v.world,v.meta,n);assert.equal(sha(w.cells),immutable);
 rows.push({n,suiteName,mapSeed:seed,...a});
}console.log("summary",JSON.stringify([300,450].flatMap(n=>["baseline","holdout"].map(s=>{const q=rows.filter(v=>v.n===n&&v.suiteName===s),range=k=>[Math.min(...q.map(x=>x[k])),Math.max(...q.map(x=>x[k]))];return {n,s,pass:q.filter(x=>x.ok).length,count:q.length,outcrop:range("exposed"),deep:range("deep"),seed:range("seed"),gain:range("maxGain"),water:range("wet"),failures:q.filter(x=>!x.ok).map(x=>x.mapSeed)};}))));
console.log("structseal",sha(JSON.stringify(rows)));
console.log("examples",JSON.stringify(rows.filter(x=>x.mapSeed.endsWith("holdout-01")||x.mapSeed.endsWith("holdout-02")||x.mapSeed.endsWith("holdout-03"))));} else if(process.argv.includes("--dry")) {for(const [n,seed]of [[300,"rw2-holdout-01"],[450,"rw2-holdout-01"],[300,"rw2-holdout-02"],[450,"rw2-holdout-02"]]){const w=generateWorld(n,seed,"mountain",S);for(const arm of ["v1","ridge","pocket"]){const q=arm==="v1"?w:ridge(w,n,arm).world;console.log(JSON.stringify({n,seed,arm,...execute(n,q,[0,128,512,2048])}));}}} else if(process.argv.includes("--long")) {for(const [n,seed] of [[300,"rw2-holdout-01"],[450,"rw2-holdout-01"],[300,"rw2-holdout-02"],[450,"rw2-holdout-02"]]){const w=generateWorld(n,seed,"mountain",S),q=ridge(w,n,"pocket").world;for(const arm of ["remote","bed"]){const a=paidBed(q,n,arm);console.log(JSON.stringify({n,seed,arm,dose:a.dose,beds:a.nb,...execute(n,a.world,seed.endsWith('01')?[0,9600,38400]:[0,9600])}));}}} else if(process.argv.includes("--paid")) {for(const [n,seed] of [[300,"rw2-holdout-01"],[450,"rw2-holdout-01"],[300,"rw2-holdout-02"],[450,"rw2-holdout-02"]]){const w=generateWorld(n,seed,"mountain",S),q=ridge(w,n,"pocket").world;for(const arm of ["remote","bed"]){const a=paidBed(q,n,arm);console.log(JSON.stringify({n,seed,arm,dose:a.dose,beds:a.nb,...execute(n,a.world,[0,128,512,2048])}));}}} else{throw Error("Select --structure, --dry, --paid, or --long");}
