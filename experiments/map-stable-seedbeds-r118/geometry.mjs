import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {writeFileSync} from "node:fs";
import {generateWorld} from "../../js/worldgen.mjs";
import {matchedSeedbeds} from "./placement.mjs";
const IDs={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const sha=a=>createHash("sha256").update(a).digest("hex");
function raw(buf){
  const r=new Uint8Array(buf.buffer,buf.byteOffset,buf.byteLength);
  return sha(r);
}
function physics(cells){
  const n=Array(23).fill(0);let soilW=0,soilN=0;
  for(let i=0;i<cells.length;i+=4){
    const s=cells[i];n[s]++;
    if(s===IDs.Soil){soilN+=cells[i+1];soilW+=cells[i+2];}
  }
  return {n,soilW,soilN};
}
const outset=[];
const groups=[];
const modes=["grassland","wetland"];
for(const size of [300,450])for(const type of modes){
  const cases=[];
  for(let index=0;index<8;index++){
    const seed=`R118-opening-pair-prospective-${type}-${size}-n${index}`;
    const original=generateWorld(size,seed,type,IDs),replica=generateWorld(size,seed,type,IDs);
    assert.deepEqual(original,replica);
    const a=matchedSeedbeds(original,size,IDs),b=matchedSeedbeds(replica,size,IDs);
    assert.deepEqual(a,b);
    assert.deepEqual(a.stock,replica.cells);assert.deepEqual(original.cells,replica.cells);
    assert.deepEqual([physics(a.stock),physics(a.stable),physics(a.mirror)],Array(3).fill(physics(original.cells)));
    for(const z of a.choices){
      const {home,good,mirror}=z;
      assert.equal(Math.abs(home.x-good.x),2);assert.equal(home.x-good.x,mirror.x-home.x);
      assert.equal(home.water,good.water);assert.equal(good.water,mirror.water);
      assert.equal(home.minerals,good.minerals);assert.equal(good.minerals,mirror.minerals);
      assert.equal(home.temp,good.temp);assert.equal(good.temp,mirror.temp);
      assert(good.score>=home.score+2&&good.score>=mirror.score+2);
    }
    const sum=key=>a.choices.reduce((x,v)=>x+v[key].score,0);
    const row={seed,size,type,index,opening:a.openingSeeds,matched:a.choices.length,
       siteScores:{stock:sum("home"),stable:sum("good"),mirror:sum("mirror")},
       totalLedger:original.ledger,actualStockDigest:raw(a.stock),actualStableDigest:raw(a.stable),actualMirrorDigest:raw(a.mirror),
       sameHeatDigest:raw(original.heat),sameSurfaceDigest:raw(original.height),sameWaterMaskDigest:raw(original.waterMask),
       sameNativeSimulationSeed:original.terrain.simulationSeed,slots:a.choices,
       completelyUnchangedExceptExactSymmetricSeedMoves:true};
    cases.push(row);outset.push(row);
  }
  const eligible=cases.filter(v=>v.matched>=4&&v.siteScores.stable>v.siteScores.stock);
  groups.push({size,type,attempts:cases.length,geometryQualified:eligible.length,
    matchedTotal:cases.reduce((s,v)=>s+v.matched,0),
    zeroMatches:cases.filter(v=>v.matched===0).length,
    min4AndGeometricGainAcrossSample:eligible.length>=Math.ceil(.60*cases.length)});
}
const summary={classification:groups.every(x=>x.min4AndGeometricGainAcrossSample)
  ?"R118_GEOMETRY_ELIGIBLE_FOR_NATIVE_TEST":"R118_GEOMETRY_TOO_SPARSE",
  unchangedPhysics:true,notNativeEcologyNotRelease:true,groups,rows:outset};
assert.equal(outset.length,32);
writeFileSync(process.argv[2],JSON.stringify(summary, null, 2)+"\n");
console.log("R118_GEOMETRY "+JSON.stringify({classification:summary.classification,groups}));
