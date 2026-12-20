// Independent structural readout. No Universe/physics/browser/renderer.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {generateWorld} from "../../js/worldgen.mjs";
import {generateFromRecipe,generateNewWorld} from "../../js/worldgen-recipe.mjs";
import {formatBackup,parseBackup} from "../../js/world-backup.mjs";
import {generatePreview,generateTwin,newTwinRecipe,TWIN} from "./prototype.mjs";
import {formatPreviewBackup,parsePreviewBackup} from "./save-contract.mjs";

const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const seq=(p,n)=>Array.from({length:n},(_,i)=>p+String(i+1).padStart(2,"0"));
const development=seq("rw2-baseline-",16), frozen=seq("rw2-holdout-",8);
const fresh=seq("terraced-twin-pools-20261220-fresh-",8);
const sizes=[300,450],envs=["grassland","wetland","mountain","desert"];
const H=(...buffers)=>{const h=createHash("sha256");for(const a of buffers)h.update(a);return h.digest("hex");};
const txt=x=>JSON.stringify(x);
const int16=x=>{const b=Buffer.alloc(x.length*2);for(let i=0;i<x.length;i++)b.writeInt16LE(x[i],2*i);return b;};
const sig=w=>H(w.cells,int16(w.heat),int16(w.height),w.waterMask,txt(w.ledger),txt(w.terrain));

function inspect(w,n){
 const v=(x,y,k=0)=>w.cells[(x*n+y)*4+k];
 const L={liquid:0,soilWater:0,minerals:0,seeds:0},counts={soil:0,stone:0,wall:0};
 const height=[],waterCols=[],seeds=[],soilStacks=[];
 for(let x=0;x<n;x++){
  assert.equal(v(x,n-1),S.Wall);counts.wall++;
  let ground=-1,stop=-1,wet=false,run=[];
  for(let y=0;y<n-1;y++){
   const species=v(x,y);
   if(species===S.Soil){
    assert.equal(stop,-1,"disconnected soil in a column");if(ground===-1)ground=y;
    assert.ok(v(x,y,1)>=1&&v(x,y,1)<=15&&v(x,y,2)>0&&v(x,y,2)<=6);
    run.push([v(x,y,1),v(x,y,2),v(x,y,3)]);
    counts.soil++;L.minerals+=v(x,y,1);L.soilWater+=v(x,y,2);
   }else if(species===S.Stone){if(stop===-1)stop=y;counts.stone++;assert.notEqual(ground,-1);}
   else if(species===S.Water){assert.equal(ground,-1);L.liquid++;wet=true;}
   else if(species===S.Seed){
    assert.equal(ground,-1);assert.equal(v(x,y+1),S.Soil);assert.equal(v(x,y-1),S.Empty);
    assert.ok(w.heat[x*n+y]>=3&&w.heat[x*n+y]<=42);
    L.seeds++;seeds.push([x,y,v(x,y,1),v(x,y,2),v(x,y,3)]);
   }else{assert.equal(species,S.Empty);assert.equal(ground,-1);}
  }
  assert.ok(ground>=3&&stop>ground);height.push(ground);waterCols.push(Number(wet));soilStacks.push(run);
 }
 assert.deepEqual(counts.wall,n);assert.deepEqual([...w.height],height);assert.deepEqual([...w.waterMask],waterCols);
 assert.deepEqual(w.ledger,L);
 const seen=new Uint8Array(n*n);const groups=[];
 for(let x=0;x<n;x++)for(let y=0;y<n;y++){
  const first=x*n+y;if(v(x,y)!==S.Water||seen[first])continue;
  const queue=[first],tops=new Map(),bottoms=new Map();seen[first]=1;
  for(let q=0;q<queue.length;q++){
   const i=queue[q],xx=Math.floor(i/n),yy=i%n;
   tops.set(xx,Math.min(tops.get(xx)??n,yy));bottoms.set(xx,Math.max(bottoms.get(xx)??-1,yy));
   for(const [nx,ny] of [[xx-1,yy],[xx+1,yy],[xx,yy-1],[xx,yy+1]]){
    if(nx<0||nx>=n||ny<0||ny>=n||v(nx,ny)!==S.Water||seen[nx*n+ny])continue;
    seen[nx*n+ny]=1;queue.push(nx*n+ny);
   }
  }
  const cols=[...tops.keys()].sort((a,b)=>a-b), lines=[...new Set(tops.values())];
  assert.equal(lines.length,1);const line=lines[0],lo=cols[0],hi=cols.at(-1);
  assert.ok(lo>1&&hi<n-2);
  assert.ok(v(lo-1,line)===S.Soil&&v(hi+1,line)===S.Soil,"both real soil banks contact liquid");
  assert.equal(cols.length,hi-lo+1);
  let maxDepth=0,observed=0;
  for(const xx of cols){
   const end=bottoms.get(xx);assert.equal(v(xx,end+1),S.Soil);
   for(let y=line;y<=end;y++){assert.equal(v(xx,y),S.Water);observed++;}
   assert.equal(v(xx,line-1),S.Empty);
   maxDepth=Math.max(maxDepth,end-line+1);
  }
  assert.equal(observed,queue.length);
  groups.push({lo,hi,line,maxDepth,volume:queue.length});
 }
 return {L,counts,height,waterCols,seeds,soilStacks,groups};
}
function checkShape(base,cand,n){
 const b=inspect(base,n),p=inspect(cand,n);
 assert.deepEqual(p.L,b.L);
 assert.deepEqual(p.counts,b.counts);
 assert.deepEqual(p.soilStacks,b.soilStacks,"relocate actual existing per-column Soil/store inventory");
 assert.deepEqual(cand.heat,base.heat,"paired experiment isolates topology/placement from heat");
 const material=g=>g.seeds.map(x=>txt(x.slice(2))).sort();
 assert.deepEqual(material(p),material(b),"every physical seed's bytes conserved");
 const span=Math.ceil(n*.04);
 assert.equal(p.groups.length,2);
 const [left,right]=p.groups;
 assert.ok(right.lo-left.hi-1>=Math.ceil(n*.1));
 const bank=[];
 for (let k=0;k<2;k++){
  const u=p.groups[k],cols=Array.from({length:span},(_,i)=>k===0?u.lo-1-i:u.hi+1+i);
  assert.ok(u.hi-u.lo+1>=Math.ceil(n*.12)&&u.hi-u.lo+1<=Math.floor(n*.25));
  assert.ok(u.maxDepth<=Math.floor(n*.065));
  assert.ok(u.volume>=.45*p.L.liquid-1&&u.volume<=.55*p.L.liquid+1);
  assert.equal(u.volume,cand.audit.layout[k].volume);
  assert.ok(cols.every(x=>p.height[x]===u.line&&!p.waterCols[x]&&p.soilStacks[x][0][0]>0&&p.soilStacks[x][0][1]>0&&cand.heat[x*n+p.height[x]]>0&&cand.heat[x*n+p.height[x]-1]>=3&&cand.heat[x*n+p.height[x]-1]<=42));
  const seen=p.seeds.filter(([x])=>cols.includes(x));assert.ok(seen.length>=1);
  bank.push({length:cols.length,seeded:seen.length,edge:cols[0],x:seen.map(v=>v[0])});
 }
 assert.notDeepEqual(base.height,cand.height);
 const retained=p.seeds.filter(([x])=>b.seeds.some(([k])=>x===k)).length;
 const earth=p.height.map((y,x)=>y-b.height[x]);
 const cut=earth.reduce((a,d)=>a+Math.max(0,d),0),fill=earth.reduce((a,d)=>a+Math.max(0,-d),0);
 const grade=Math.max(...p.height.slice(1).map((y,x)=>Math.abs(y-p.height[x])));
 assert.ok(cut===fill&&cut>0&&grade<=12,"bounded grades and actual equal cut/fill");
 return {pools:p.groups,banks:bank,retained,seedCount:p.seeds.length,totals:p.L,cut,fill,grade};
}

function checkBackup(n,seed,recipe,v1,board){
 const orig={size:n,simulationTicks:0,randomState:[recipe.simulationSeed,0x734f6b89,0],
    fineClock:0,observations:{grass:[1,0]},sharedBed:[],cells64:Buffer.from(board.cells).toString("base64"),
    heat64:int16(board.heat).toString("base64")};
 const edited=Buffer.from(orig.cells64,"base64");edited[(n+3)*4]=S.Stone;
 const late={...orig,cells64:edited.toString("base64"),simulationTicks:4123,randomState:[305001234,255602,2],
              sharedBed:[n+4,19+(30<<8),1179649],observations:{grass:[1,0,2,19],birth:[1,2,3]},fineClock:27};
 // These are synthetic snapshots and do not exercise IndexedDB or runtime restoration.
 for(const snap of [orig,late]){
  const t=formatPreviewBackup("池塘试验",snap,recipe), n=parsePreviewBackup(t);
  assert.deepEqual(n.snapshot,snap);assert.deepEqual(n.terrain,recipe);
  assert.deepEqual(parseBackup(t).snapshot,snap);assert.equal(parseBackup(t).terrain,null);
  let obj=JSON.parse(t);obj.terrain.variant="unknown-future";
  assert.deepEqual(parsePreviewBackup(txt(obj)).snapshot,snap);assert.equal(parsePreviewBackup(txt(obj)).terrain,null);
  assert.throws(()=>generatePreview(snap.size,obj.terrain,S),/unknown version or variant/);
  obj=JSON.parse(t);obj.terrain.simulationSeed=-1;
  assert.deepEqual(parsePreviewBackup(txt(obj)).snapshot,snap);assert.equal(parsePreviewBackup(txt(obj)).terrain,null);
 }
 assert.equal(parsePreviewBackup(formatBackup("old",late,v1.terrain)).terrain.version,1);
 assert.deepEqual(parsePreviewBackup(formatBackup("none",late)).snapshot,late);
 assert.throws(()=>parsePreviewBackup("{") );
 assert.throws(()=>generatePreview(orig.size,{...recipe,environment:"wetland"},S));
}

const receipt={goldenLegacyCount:0,panel:[],generatorVersions:{unchangedDefault:1,preview:2},backupScope:"synthetic raw envelope only; no browser or simulation"};
for(const size of sizes)for(const environment of envs)for(const seed of [...development,...frozen]){
 const base=generateWorld(size,seed,environment,S);
 assert.equal(sig(base),sig(generateNewWorld(size,seed,environment,S)));
 assert.equal(sig(base),sig(generatePreview(size,base.terrain,S)));
 receipt.goldenLegacyCount++;
}
assert.equal(receipt.goldenLegacyCount,192);
for(const size of sizes){
 const freshSignatures=new Set(),volumes=new Set();
 for(const [family, keys] of [["development",development],["fresh",fresh]]){
  for(const seed of keys){
   const recipe=newTwinRecipe(size,seed,S), b=generateFromRecipe(size,{version:1,environment:"grassland",seed},S);
   const x=generatePreview(size,recipe,S),y=generateTwin(size,recipe,S);
   assert.equal(sig(x),sig(y));assert.equal(x.terrain.simulationSeed,b.terrain.simulationSeed);
   const independent=generatePreview(size,{...recipe,simulationSeed:1_770_357_529},S);
   assert.deepEqual(independent.cells,x.cells);assert.deepEqual(independent.heat,x.heat);
   assert.equal(independent.terrain.simulationSeed,1_770_357_529);
   const gates=checkShape(b,x,size);checkBackup(size,seed,recipe,b,x);
   if(family==="fresh"){
    freshSignatures.add(txt(gates.pools.map(o=>[o.hi-o.lo+1,o.line,o.maxDepth])));
    volumes.add(txt(gates.pools.map(o=>o.volume)));
   }
   receipt.panel.push({size,family,seed,recipe,old:sig(b),preview:sig(x),...gates});
  }
 }
 assert.ok(freshSignatures.size>=6&&volumes.size>=6,"not just renamed palettes or mirrored locations");
}
assert.throws(()=>generatePreview(300,{version:3,seed:"valid",simulationSeed:4},S));
assert.throws(()=>newTwinRecipe(301,"valid",S));
assert.throws(()=>newTwinRecipe(300,"",S));
assert.throws(()=>newTwinRecipe(300,"valid",S,-1));
assert.equal(receipt.panel.length,48);
const e=txt(receipt)+"\n";
if(process.argv[2])writeFileSync(process.argv[2],e);
console.log("MAP02_STATIC_TWIN",{maps:receipt.panel.length,legacy:receipt.goldenLegacyCount,sha256:H(e),
 fresh:receipt.panel.filter(v=>v.family==="fresh").length,allSameRealWater:true,allSeedBytesConserved:true,gameplay:false});
