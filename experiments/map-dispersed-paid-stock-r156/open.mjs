import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
import {generateWorld} from "../../js/worldgen.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const main={
 "g300-s":[300,"grassland","spring","R156-seasonal-dispersed-paid-meadow-spring-300"],
 "w300-u":[300,"wetland","summer","R156-seasonal-dispersed-paid-wetland-summer-300"],
 "g450-a":[450,"grassland","autumn","R156-seasonal-dispersed-paid-meadow-autumn-450"],
 "w450-s":[450,"wetland","spring","R156-seasonal-dispersed-paid-wetland-spring-450"],
};
const sha=x=>createHash("sha256").update(x).digest("hex");
function counters(cells) {
  let W=0,N=0,Seed=0,Water=0;const roster=[];
  for(let i=0;i<cells.length;i+=4){
   const k=cells[i];assert(Object.values(ids).includes(k));
   if(k===ids.Water){W++;Water++;}
   else if(k===ids.Soil){W+=cells[i+2];N+=cells[i+1];}
   else if(k===ids.Seed){Seed++;N+=1;assert.equal(cells[i+2],0);roster.push(i/4);}
  }
  return {W,N,Seed,Water,roster};
}
function terrainHeat(heat){
  const b=Buffer.alloc(2*heat.length);heat.forEach((v,i)=>b.writeInt16LE(v,2*i));return b;
}
function plan(info, noSeeds=false){
 const [n,env,season,seed]=info;
 const old=generateNewWorld(n,seed,env,ids,season,undefined,noSeeds);
 const oldAgain=generateNewWorld(n,seed,env,ids,season,undefined,noSeeds);
 assert.deepEqual(old,oldAgain);
 const before=counters(old.cells), target=Math.floor(n/25);
 if(!noSeeds){
   const v1=generateWorld(n,seed,env,ids);assert.deepEqual(old.cells,v1.cells);
   assert.equal(old.terrain.simulationSeed,v1.terrain.simulationSeed);
 }
 const cells=Buffer.from(old.cells), added=[];
 const options=[];
 const starts=before.roster.map(i=>Math.floor(i/n));
 if(starts.length && !noSeeds){
  for(let x=2;x<n-2;x++){
   let y=0;
   while(y<n&&cells[(x*n+y)*4]===ids.Empty)y++;
   if(y<2||y>=n-2) continue;
   const b=x*n+y, c=b-1, below=b+1;
   if(cells[b*4]!==ids.Soil||cells[below*4]!==ids.Soil||cells[b*4+1]<3||
      cells[b*4+2]<3||cells[below*4+2]<2||old.heat[below]<=0||old.heat[b]<=0||
      old.heat[c]<3||old.heat[c]>42)continue;
   if(starts.some(k=>Math.abs(k-x)<4))continue;
   options.push({x,bed:b,position:c,originalN:cells[b*4+1],W:cells[b*4+2]});
  }
 }
 const used=new Set(starts);
 while(added.length<target&&options.length){
   const gap=x=>Math.min(...Array.from(used,k=>Math.abs(k-x)));
   options.sort((a,b)=>gap(b.x)-gap(a.x)||b.W-a.W||a.x-b.x);
   const s=options.shift();
   if(gap(s.x)<4)break;
   // One real existing mineral: preserve the original wet soil
   // position, Water, heat, RNG and every original source-grain.
   cells[s.bed*4+1]-=1;
   cells[s.position*4]=ids.Seed;
   cells[s.position*4+1]=30;
   cells[s.position*4+2]=0;
   cells[s.position*4+3]=0;
   used.add(s.x);added.push(s);
 }
 const after=counters(cells);assert.equal(after.W,before.W);assert.equal(after.N,before.N);
 assert.equal(after.Water,before.Water);assert.equal(after.Seed-before.Seed,added.length);
 assert(before.roster.every(x=>after.roster.includes(x)));
 const expected=new Set(added.flatMap(({bed,position})=>[bed*4+1,position*4,position*4+1]));
 const diff=[];
 for(let i=0;i<cells.length;i++)if(old.cells[i]!==cells[i]){
    assert(expected.delete(i));diff.push(i);
 }
 assert(!expected.size&&diff.length===added.length*3);
 for(const s of added){
   assert.equal(cells[s.bed*4+1],s.originalN-1);assert(cells[s.bed*4+1]>=2);
   assert.equal(cells[s.bed*4+2],s.W);assert(s.W>=3);
 }
 if(noSeeds||!starts.length)assert(!added.length&&Buffer.from(old.cells).equals(cells));
 return {old,cells,before,after,target,added,heap:terrainHeat(old.heat),differences:diff.length};
}
const [label,out,arm]=process.argv.slice(2);
if(label==="geometry"){
 const results=[];
 for(const n of [300,450]) for(const env of ["grassland","wetland"]) for(let h=0;h<12;h++){
  const season=["spring","summer","autumn"][h%3];
  const x=plan([n,env,season,"R156-independent-starter-geometry-"+env+"-"+n+"-case-"+h]);
  const repeat=plan([n,env,season,"R156-independent-starter-geometry-"+env+"-"+n+"-case-"+h]);
  assert.deepEqual(x.cells,repeat.cells);assert.deepEqual(x.added,repeat.added);
  results.push({n,env,season,sourceCount:x.before.Seed,added:x.added.length,closed:true,changes:x.differences,water:x.before.Water});
 }
 const negative=[];
 for(const n of [300,450]){
   const x=plan([n,"grassland","spring","R156-no-seed-opening-negative-"+n],true);
   const d=plan([n,"desert","summer","R156-ordinary-desert-negative-"+n]);
   for(const m of [x,d]) {assert.equal(m.added.length,0);assert.equal(m.differences,0);}
   negative.push({n,noStartingSeeds:x.added.length,desert:d.added.length});
 }
 for(const n of [300,450])for(const e of ["grassland","wetland"]){
   assert(results.filter(x=>x.n===n&&x.env===e&&x.added>=Math.floor(n/50)).length>=10);
 }
 const fixed=Object.entries(main).map(([label,v])=>{
   const m=plan(v);assert(m.added.length>=Math.floor(v[0]/50));
   return {label,count:m.added.length};
 });
 writeFileSync(out,JSON.stringify({sameWaterMinerals:true,v1Unchanged:true,results,negative,fixed},null,2)+"\n");
}else{
 assert(Object.hasOwn(main,label));assert(["stock","paid-start"].includes(arm));
 const info=main[label], x=plan(info), [n,env,season,seed]=info;
 const c=arm==="stock"?x.old.cells:x.cells, total=arm==="stock"?x.before:x.after;
 const m={label,arm,n,env,season,seed,added:x.added,v1Seeds:x.before.roster,
    nativeInitialSeeds:total.roster,soilStock0:x.before.N-x.before.Seed,
    nativeSoilStock:total.N-total.Seed,W:total.W,N:total.N,Seed:total.Seed,Water:total.Water,
    start:x.old.openingTicks??0,evolution:x.old.terrain.simulationSeed,
    stockCells:sha(x.old.cells),modifiedCells:sha(x.cells),ShaCells:sha(c),ShaHeat:sha(x.heap)};
 mkdirSync(out,{recursive:true});writeFileSync(join(out,"cells.bin"),c);writeFileSync(join(out,"heat.bin"),x.heap);
 writeFileSync(join(out,"open.json"),JSON.stringify(m,null,2)+"\n");
}
