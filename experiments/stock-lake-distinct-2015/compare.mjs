import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {generateWorld} from "../../js/worldgen.mjs";
import {OPENING_PRESETS} from "../../js/world-presets.mjs";

const h=x=>createHash("sha256").update(x).digest("hex");
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const existing=OPENING_PRESETS.find(x=>x.id==="wetland");
assert.deepEqual(OPENING_PRESETS.map(x=>x.id),["meadow","wetland","ridge"]);
assert.equal(existing.size,450);assert.equal(existing.environment,"wetland");
const n=450, env="wetland", known="dry-ridges-native-heldout-20261221-01";
function analyse(label,seed){
  const a=generateWorld(n,seed,env,ids);
  assert.deepEqual(generateWorld(n,seed,env,ids),a); // deterministic opening; no native runtime here
  const cells=a.cells, water=new Set(), species=i=>cells[4*i];
  assert.equal(cells.length,4*n*n);assert.equal(a.heat.length,n*n);
  assert.equal(a.terrain.version,1);
  const soilUnderRealWater=[],openSurface=[],uDepth=[],wetSeeds=[];
  for(let x=0;x<n;x++){
    const runs=[];
    for(let y=0;y<n;y++){
      const k=x*n+y, s=species(k);
      if(s===ids.Water){
        water.add(k);
        if(y>0&&species(k-1)!==ids.Water)runs.push({start:y,end:y,open:species(k-1)===ids.Empty});
        else if(runs.length>0)runs[runs.length-1].end=y;
      }
      if(s===ids.Seed&&y+1<n&&species(k+1)===ids.Soil&&a.heat[k]>=3&&a.heat[k+1]>0&&
           cells[4*(k+1)+1]>0&&cells[4*(k+1)+2]>0)wetSeeds.push({x,y});
    }
    for(const r of runs){
      uDepth.push(r.end-r.start+1);
      const bottom=x*n+r.end;
      assert.equal(species(bottom),ids.Water);
      if(r.end+1<n&&species(bottom+1)===ids.Soil)soilUnderRealWater.push(x);
      if(r.open)openSurface.push(x);
    }
  }
  assert.equal(water.size,a.ledger.liquid);
  const left=new Set(water), comps=[];
  while(left.size){
    const k=left.values().next().value;
    left.delete(k);
    const q=[k];
    for(const at of q){
      const x=Math.floor(at/n),y=at%n;
      const near=[x>0?at-n:-1,x+1<n?at+n:-1,y>0?at-1:-1,y+1<n?at+1:-1];
      for(const j of near)if(left.delete(j))q.push(j);
    }
    comps.push(q);
  }
  comps.sort((x,y)=>y.length-x.length);
  const c=comps[0], cx=c.map(i=>Math.floor(i/n)),cy=c.map(i=>i%n);
  const heat=Buffer.alloc(2*a.heat.length);a.heat.forEach((v,i)=>heat.writeInt16LE(v,2*i));
  const lakespan=[Math.min(...cx),Math.max(...cx)], yspan=[Math.min(...cy),Math.max(...cy)];
  const under=c.filter(i=>i%n+1<n&&species(i+1)!==ids.Water);
  assert.ok(under.length>0 && under.every(i=>species(i+1)===ids.Soil));
  return {label,seed,terrain:a.terrain,ledger:a.ledger,cells:h(cells),base64Cells:h(Buffer.from(cells).toString("base64")),heat:h(heat),
    dominantComponent:c.length,componentSizes:comps.map(x=>x.length),lakespan,yspan,
    width:lakespan[1]-lakespan[0]+1,maxDepth:Math.max(...uDepth),
    meanDepthNumerator:uDepth.reduce((a,b)=>a+b,0),meanDepthDenominator:uDepth.length,
    surfaceColumns:new Set(openSurface).size,naturalSoilFooterColumns:new Set(soilUnderRealWater).size,
    physicallyEligibleOpeningGrass:wetSeeds.length,stockPhysicsAndTopology:true};
}
const a=analyse("existingWetlandShallows",existing.seed), b=analyse("prespecifiedUnmodifiedV1Lake",known);
assert.equal(a.base64Cells,"c7bf2c1a5a1b6da2b34a6f6271808a21db42edeb9d0864f0ac3107dd1825239d");
assert.deepEqual(a.ledger,{liquid:2572,soilWater:185714,minerals:195138,seeds:17});
assert.equal(b.cells,"d4d271e821787fe1a37210824b7268d25a8b57f4ec7ada918bce1ef2aeb1b456");
assert.equal(b.heat,"d44f972170c51b9b43be60b11d95414ff78f4d5e6a01e12d01db33bdfdf4a64f");
assert.deepEqual(b.ledger,{liquid:2455,soilWater:178340,minerals:190266,seeds:32});
assert.equal(b.terrain.simulationSeed,1876263625);
const key={
 actualContinuousLake:b.dominantComponent*10>=b.ledger.liquid*9 && b.width>=80 && b.maxDepth>=25 && b.surfaceColumns>=70,
 shoreGrass:b.physicallyEligibleOpeningGrass>=24 && b.physicallyEligibleOpeningGrass>=a.physicallyEligibleOpeningGrass+10,
 physicallyDistinctDepth:b.maxDepth>=a.maxDepth+4 ||
     b.meanDepthNumerator*a.meanDepthDenominator*100>=a.meanDepthNumerator*b.meanDepthDenominator*115,
 physicalNaturalFooter:b.naturalSoilFooterColumns>=b.width*0.9
};
const newShape=Object.values(key).every(Boolean);
const result={stockUnchanged:true,classification:newShape?"OPENS_DISTINCT_NATIVE_LAKE_FOLLOWUP_REQUIRED":"NO_DISTINCT_LAKE_PRESET_DO_NOT_PROMOTE",
  controls:key,old:a,proposed:b,noRuntimeSimulation:true,noPublication:true};
writeFileSync(process.argv[2],JSON.stringify(result,null,2)+"\n");
console.log("STOCK_LAKE_OPENING "+JSON.stringify(result));
