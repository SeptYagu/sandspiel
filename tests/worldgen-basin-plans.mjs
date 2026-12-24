import assert from 'node:assert/strict';
import {readFileSync} from 'node:fs';import {createHash} from 'node:crypto';
import {generateWorld} from '../js/worldgen.mjs';import {openingSeason} from '../js/opening-season.mjs';
import {planPoolBed,planFiniteBasinOpenings} from '../js/worldgen-basin-plans.mjs';
const species={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const sha=b=>createHash('sha256').update(b).digest('hex');
const fixtures=JSON.parse(readFileSync(new URL('./worldgen-basin-plans-fixtures.json',import.meta.url),'utf8'));
assert.equal(fixtures.length,56);assert.equal(new Set(fixtures.map(v=>v.case)).size,56);
function actual(w,n,temp){
 let water=0,soilWater=0,mineral=0,grass=0;
 for(let i=0;i<n*n;i++){
  const k=i*4,s=w.cells[k],a=w.cells[k+1],b=w.cells[k+2];
  assert.equal(w.cells[k+3],0);
  if(s===species.Water)water++;
  if(s===species.Soil){soilWater+=b;mineral+=a;assert.ok(b<=6&&a<=15);}
  if(s===species.Seed){grass++;assert.equal(w.cells[k+4],species.Soil);assert.ok(w.cells[k+5]>0&&w.cells[k+6]>0);assert.ok(w.heat[i+1]+temp>0);}
 }
 assert.deepEqual(w.ledger,{liquid:water,soilWater,minerals:mineral,seeds:grass});
 const heat=Buffer.alloc(n*n*2);w.heat.forEach((v,i)=>heat.writeInt16LE(v+temp,2*i));
 const basins=[];for(let x=0;x<n;){if(!w.waterMask[x]){x++;continue;}const a=x;while(x<n&&w.waterMask[x])x++;const b=x-1,level=Array.from({length:n},(_,y)=>w.cells[4*(a*n+y)]).findIndex(id=>id===species.Water);
  let area=0,depth=0;for(let x=a;x<=b;x++){for(let y=level;y<w.height[x];y++){assert.equal(w.cells[4*(x*n+y)],species.Water);area++;}depth=Math.max(depth,w.height[x]-level);assert.equal(w.cells[4*(x*n+w.height[x])],species.Soil);}basins.push([a,b,level,area,depth]);}
 return {cells:sha(w.cells),temperature:sha(heat),water:water+soilWater,mineral:mineral+grass,liquid:water,grass,basins};
}
for(const f of fixtures){
 const n=f.size,{heatOffset}=openingSeason(f.season),base=generateWorld(n,f.seed,'grassland',species);
 const original=actual(base,n,heatOffset);assert.deepEqual(original,f.arms.v1,f.case+' original frozen V1');
 const plan=planFiniteBasinOpenings(base,n,species,{temperatureOffset:heatOffset});
 assert.equal(plan.draftRecipe,'finite-balanced-basins-v0');assert.deepEqual(plan.baseTerrain,base.terrain);assert.equal(base.terrain.version,1);
 assert.equal(plan.metrics.balancedAlias,f.balancedAlias);assert.deepEqual(plan.metrics.balancedRiskBefore,f.beforeRisk);assert.deepEqual(plan.metrics.balancedRiskAfter,f.afterRisk);
 for(const a of ['bed','pair','rim','remote','balanced']){
  const w=plan.openings[a];assert.ok(!Object.hasOwn(w,'terrain'));assert.deepEqual(w.height,base.height);assert.deepEqual(w.heat,base.heat);
  assert.deepEqual(actual(w,n,heatOffset),f.arms[a],f.case+' '+a+' actual previously verified opening');
 }
 const standalone=planPoolBed(base,n,species);assert.equal(standalone.draftRecipe,'pool-bed-water-v0');assert.deepEqual(actual(standalone.opening,n,heatOffset),f.arms.bed);
 assert.deepEqual(actual(base,n,heatOffset),original,'pure planner must not mutate the original world');
 const b=plan.openings.balanced,r=plan.openings.remote,ri=plan.openings.rim;
 assert.equal(b.ledger.liquid+b.ledger.soilWater,r.ledger.liquid+r.ledger.soilWater);assert.equal(ri.ledger.liquid+ri.ledger.soilWater,r.ledger.liquid+r.ledger.soilWater);
 assert.equal(b.ledger.minerals,base.ledger.minerals);assert.equal(b.ledger.seeds,base.ledger.seeds);
}
for(const environment of ['wetland','mountain','desert']){
 const a=generateWorld(300,'v1 untouched',environment,species);const hash=sha(a.cells);
 assert.throws(()=>planFiniteBasinOpenings(a,300,species),RangeError);assert.equal(sha(a.cells),hash);
}
const a=generateWorld(300,'v1 unchanged', 'grassland',species);assert.throws(()=>planFiniteBasinOpenings(a,300,species,{temperatureOffset:0.5}),RangeError);
console.log('56 exact archived actual geometry cases / 280 source-produced opening arrays; equal finite W, original V1 untouched, no draft terrain version masquerade');
