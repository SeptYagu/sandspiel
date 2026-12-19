// MAP-02 development only: does absorption at the inside, receiving shore
// mask standing water? One pre-registered, inventory-preserving bed exchange.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { terracedFixture } from "./terraced-fixture.mjs";
import { compactSaddle } from "./compact-saddle.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
import { mirror,bands } from "./mirror-crossover.mjs";
import { retainedBalance,pulseBalance } from "./parity-split.mjs";
import { assay } from "./water-pulse.mjs";
const pins={"300/01/0":["84c7120713879d57cfc9dfe8aff9b947d229339b63121a5b34f29fadaeca27f1","70ada570e474f26128898540a114aa8a294e10741c4b39b08d89268fb2e8fb86","e30acac06b37ae4f222bf6231f2496ddbfa6693bb86710cf57e26f478eba47a0",651,0,true],"300/01/1":["2516719c994e93fc3f36b9571e71f14c09b660ffb98ccd8b29efaed867461866","a1d03abfb33cffd27941288bf5cd83d72d9e775a8bb5f9cd4f2c5b9476599f72","690e0a0de65fef697352ff5385d9276123476efd484ecc155e4215cfe3e6bac3",651,0,true],"300/07/0":["59658c0d3dd263d069695ee799925d04cf6dd3f1aca06c232e562c42bc373b7d","08eb1a56ee421b3d6e0a2e2930c45b0355d7f6d3686be8189439d1d58db56f82","bda767010daa4caa33ccb9ec1cd4d801e7e06749c9399b53ca3d184827d88e9a",648,0,true],"300/07/1":["6af61abd4463cdb9dbbac2f6445fcdc6b94f2ecba80c769a52554d2ed05b591a","17dd9aa72305c7258c8e71fc792caed9f92b84e5305fbc62fda1fe8e115de147","16680d3877f1afbbbb160e8ed2b55d9af47ba5b2f1a463b701d8375e9b239614",648,-3,true],"450/01/0":["d204b6f870a387fa89728487fe0db51256fa7c74d1e135e2448edf7fbf69eb64","4a9992c67c113c89681ed36c99e3d1f0312ab4f35dcaee79f81a1eac17ad2fbf","4b2a4a25fca72b1592bb6964540962877376d16374ac06df2bf4f0353d8340af",1278,0,true],"450/01/1":["df3b50182080ea7ad034e57698421ad410a75286f94ae9dd3870b326cfb789de","1d6042d2f41aeafe3539dd4e0b2a4d2b5c60b96cc956fb4e99d58290ff853b64","42580cd03d4eeb93314b2db1a39fcb828d8c071a276bfeff5e6a1754ce4c296c",1278,0,true],"450/07/0":["dc4995304a252cdc34840f474a78a65fa54755c98594c106d7d1b96a86a0b479","851e90ab3ed8aa0ccc98f7520ca8f50e04b1ccc3ea2dbf2c40b860085a2c0e35","e304aa5eac597c04fc05c3a94816f1ebf52246e895e946339ffa63ba303259a6",1230,13,true],"450/07/1":["2cb530154ffa9ff28a9858e9bad8bb3c487d41bbc75e075b2008740bc9abf1cb","c8f5a01a4e96eadc13ad9ce89bf43b07c92a91fced139f2a1c30cb946082fde3","0f2dcfcc8497da40f006579cbbf0101038516542eb8be7087261e93ea183330d",1230,6,false]};
const SOIL=22,STONE=13,WATER=3,WALL=1, H=640, late=512;
const samples=new Set([0,16,32,64,128,256,512,H]);
const hash=x=>createHash("sha256").update(x).digest("hex");
function receiver(n,board,g){
  const mouth=g.direction===1?g.down.lo:g.down.hi;
  const width=Math.ceil(.035*n), columns=[], bed=[];
  for(let x=g.down.lo;x<=g.down.hi;x++){
    let y=g.down.line;
    for(;y<n&&board[(x*n+y)*4]===WATER;y++);
    assert.ok(y>g.down.line&&y<n-1);
    assert.equal(board[(x*n+y)*4],SOIL);
    columns.push({x,top:y,p:(x*n+y)*4,near:Math.abs(x-mouth)<width});
  }
  for(const col of columns.filter(k=>k.near)){
    let s=col.p;
    for(;s<4*((col.x+1)*n-1)&&board[s]===SOIL;s+=4);
    assert.equal(board[s],STONE);
    bed.push([col.p,s]);
  }
  assert.equal(bed.length,width);
  return {width,bed,columns};
}
function cap(board,bed) {
  const out=board.slice();
  // All four bytes stay together, including soil moisture and nutrients.
  for(const [a,b] of bed){
    assert.equal(board[a],SOIL);assert.equal(board[b],STONE);
    out.set(board.subarray(b,b+4),a);out.set(board.subarray(a,a+4),b);
  }
  return out;
}
function meter(n,layout,g){
  const values=[];
  const observe=(tick,b)=>{
    if(!samples.has(tick)&&tick<late)return;
    let standing=0,nearWater=0,nearSoilWater=null;
    if(samples.has(tick))nearSoilWater=0;
    for(const {x,top,p,near} of layout.columns){
      // Count ONLY liquid stacked up from an actual substrate surface,
      // within this original wet column and its subwaterline envelope.
      // Air-separated, flying, above-rim, slope and exterior cells cannot count.
      if([SOIL,STONE,WALL].includes(b[p])){
        for(let y=top-1;y>=g.down.line&&b[(x*n+y)*4]===WATER;y--){
          standing++;if(near)nearWater++;
        }
      }
      if(near&&nearSoilWater!==null)
        for(let y=top;y<n-1;y++){
          const j=(x*n+y)*4;
          if(b[j]===SOIL)nearSoilWater+=b[j+2];
        }
    }
    values.push({tick,standing,nearWater,nearSoilWater});
  };
  return {values,observe};
}
function compare(a,b){
  const d=(a,b,k)=>b[k]-a[k];
  assert.equal(a.length,b.length);
  return a.map((x,i)=>{
    const z=b[i];assert.equal(x.tick,z.tick);
    return {tick:x.tick,standing:d(x,z,"standing"),nearWater:d(x,z,"nearWater"),
       nearSoilWater:x.nearSoilWater===null?null:d(x,z,"nearSoilWater")};
  });
}
function reportArm(a,m) {
  return {digest:a.digestAtHorizon,ledger:a.checkpoints.map(c=>({tick:c.tick,water:c.water,unaccounted:c.unaccounted})),
    spill:a.crossingBand,sideEdge:a.first.sideEdge,readings:m.values.filter(v=>samples.has(v.tick))};
}
const records=[];
for(const n of [300,450])for(const id of [1,7]){
  const sid=String(id).padStart(2,"0"), seed="rw2-baseline-"+sid, sim=0x4d415000+id;
  const {cells:frozen,budget}=compactSaddle(n,terracedFixture(n,seed),"thin-bedrock-thread");
  const pre=inspectTerraces(n,frozen), orig=receiver(n,frozen,pre), referenceCap=cap(frozen,orig.bed);
  for(const mirrored of [false,true]){
    const board=mirrored?mirror(n,frozen):frozen,g=inspectTerraces(n,board);
    const layout=receiver(n,board,g), modified=cap(board,layout.bed);
    assert.deepEqual(modified,mirrored?mirror(n,referenceCap):referenceCap);
    assert.deepEqual(inspectTerraces(n,modified),g);
    const pin=pins[[n,sid,+mirrored].join("/")], results=[];
    const bc=bands(n,g,board);
    for(const [type,s] of [["original",board],["capped",modified]]){
      const {out,before,lower}=retainedBalance(n,s,g,mirrored,true);
      const {at,counts}=pulseBalance(g,mirrored,true), c=meter(n,layout,g), p=meter(n,layout,g);
      const start=hash(out);
      const ctrl=assay(n,out,g,sim,false,{bands:bc,observe:c.observe});
      const test=assay(n,out,g,sim,true,{bands:bc,observe:p.observe,pulseParityAt:at});
      assert.equal(start,hash(out));assert.equal(ctrl.added,0);assert.equal(test.added,pin[3]);
      assert.deepEqual(ctrl.initial,test.initial);
      assert.equal(ctrl.startTotal,budget.liquid+budget.soilWater);
      for(const a of [ctrl,test])for(const v of a.checkpoints)assert.equal(v.unaccounted,0);
      assert.equal(c.values[0].standing,g.down.volume);assert.deepEqual(c.values[0],p.values[0]);
      const {crest,landing}=test.crossingBand;
      const bandCross=crest!==null&&landing!==null&&crest<=landing+1&&ctrl.crossingBand.crest===null&&ctrl.crossingBand.landing===null&&test.first.sideEdge===null;
      const legacy=test.bowlHistory.at(-1)-ctrl.bowlHistory.at(-1);
      if(type==="original")assert.deepEqual([start,ctrl.digestAtHorizon,test.digestAtHorizon,test.added,legacy,bandCross],pin);
      const paired=compare(c.values,p.values), end=paired.at(-1), last=paired.filter(v=>v.tick>=late);
      assert.equal(end.tick,H);assert.equal(last.length,H-late+1);
      const lateMin=Math.min(...last.map(v=>v.standing)), clean=ctrl.first.sideEdge===null&&test.first.sideEdge===null;
      const row={type,hash:start,initial:ctrl.initial,added:test.added,upperParity:before,pulseParity:counts,lowerParity:lower,
        bandCross,clean,legacy,terminal:end.standing,
        strictTerminal:bandCross&&clean&&end.standing>0,strictLate:bandCross&&clean&&lateMin>0,lateMin,
        latePositive:last.filter(v=>v.standing>0).length,
        paired:paired.filter(v=>samples.has(v.tick)),ctrl:reportArm(ctrl,c),test:reportArm(test,p)};
      results.push(row);
    }
    const [a,b]=results;
    for(const k of ["initial","added","upperParity","pulseParity","lowerParity"])assert.deepEqual(a[k],b[k],k);
    assert.deepEqual(a.ctrl.readings[0],b.ctrl.readings[0],"tick-0 standing stock changed");
    const row={n,sid,mirrored,direction:g.direction,width:layout.width,results,
      deltaOfDeltas:b.terminal-a.terminal};
    records.push(row); console.log("MAP02_MARGIN "+JSON.stringify(row));
  }
}
const groups=Object.fromEntries(["original","capped"].map((type,i)=>{
  const rows=records.map(r=>r.results[i]);return [type,{
    total:rows.length,clean:rows.filter(a=>a.clean).length,cross:rows.filter(a=>a.bandCross).length,
    strictTerminal:rows.filter(a=>a.strictTerminal).length,strictLate:rows.filter(a=>a.strictLate).length,
    standing:rows.map(a=>a.terminal),lateMin:rows.map(a=>a.lateMin)}];
}));
console.log("MAP02_MARGIN_SUMMARY "+JSON.stringify({groups,deltaOfDeltas:records.map(r=>r.deltaOfDeltas)}));
