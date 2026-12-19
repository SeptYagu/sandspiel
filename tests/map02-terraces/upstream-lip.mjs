// MAP-02 isolated proof. Placement of a single existing bedrock layer is
// the only change. Use predecessor's Rust-verified disjoint census.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { terracedFixture } from "./terraced-fixture.mjs";
import { compactSaddle } from "./compact-saddle.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
import { mirror,bands } from "./mirror-crossover.mjs";
import { retainedBalance,pulseBalance } from "./parity-split.mjs";
import { receiver,regions,collect,keyCounts } from "./receiver-budget.mjs";
import { assay } from "./water-pulse.mjs";

const pins={"300/01/0":["84c7120713879d57cfc9dfe8aff9b947d229339b63121a5b34f29fadaeca27f1","70ada570e474f26128898540a114aa8a294e10741c4b39b08d89268fb2e8fb86","e30acac06b37ae4f222bf6231f2496ddbfa6693bb86710cf57e26f478eba47a0",651,{"crest":null,"landing":null},{"crest":16,"landing":17},null,null,0,0],"300/01/1":["2516719c994e93fc3f36b9571e71f14c09b660ffb98ccd8b29efaed867461866","a1d03abfb33cffd27941288bf5cd83d72d9e775a8bb5f9cd4f2c5b9476599f72","690e0a0de65fef697352ff5385d9276123476efd484ecc155e4215cfe3e6bac3",651,{"crest":null,"landing":null},{"crest":9,"landing":10},null,null,0,0],"300/07/0":["59658c0d3dd263d069695ee799925d04cf6dd3f1aca06c232e562c42bc373b7d","08eb1a56ee421b3d6e0a2e2930c45b0355d7f6d3686be8189439d1d58db56f82","bda767010daa4caa33ccb9ec1cd4d801e7e06749c9399b53ca3d184827d88e9a",648,{"crest":null,"landing":null},{"crest":15,"landing":16},null,null,0,0],"300/07/1":["6af61abd4463cdb9dbbac2f6445fcdc6b94f2ecba80c769a52554d2ed05b591a","17dd9aa72305c7258c8e71fc792caed9f92b84e5305fbc62fda1fe8e115de147","16680d3877f1afbbbb160e8ed2b55d9af47ba5b2f1a463b701d8375e9b239614",648,{"crest":null,"landing":null},{"crest":16,"landing":17},null,null,-3,-6],"450/01/0":["d204b6f870a387fa89728487fe0db51256fa7c74d1e135e2448edf7fbf69eb64","4a9992c67c113c89681ed36c99e3d1f0312ab4f35dcaee79f81a1eac17ad2fbf","4b2a4a25fca72b1592bb6964540962877376d16374ac06df2bf4f0353d8340af",1278,{"crest":null,"landing":null},{"crest":35,"landing":36},null,null,0,0],"450/01/1":["df3b50182080ea7ad034e57698421ad410a75286f94ae9dd3870b326cfb789de","1d6042d2f41aeafe3539dd4e0b2a4d2b5c60b96cc956fb4e99d58290ff853b64","42580cd03d4eeb93314b2db1a39fcb828d8c071a276bfeff5e6a1754ce4c296c",1278,{"crest":null,"landing":null},{"crest":31,"landing":32},null,null,0,0],"450/07/0":["dc4995304a252cdc34840f474a78a65fa54755c98594c106d7d1b96a86a0b479","851e90ab3ed8aa0ccc98f7520ca8f50e04b1ccc3ea2dbf2c40b860085a2c0e35","e304aa5eac597c04fc05c3a94816f1ebf52246e895e946339ffa63ba303259a6",1230,{"crest":null,"landing":null},{"crest":49,"landing":50},null,null,13,10],"450/07/1":["2cb530154ffa9ff28a9858e9bad8bb3c487d41bbc75e075b2008740bc9abf1cb","c8f5a01a4e96eadc13ad9ce89bf43b07c92a91fced139f2a1c30cb946082fde3","0f2dcfcc8497da40f006579cbbf0101038516542eb8be7087261e93ea183330d",1230,{"crest":null,"landing":null},{"crest":null,"landing":null},null,null,6,4]};
const sum=a=>a.reduce((t,v)=>t+v,0), diff=(a,b)=>a.map((v,i)=>v-b[i]);
const hash=x=>createHash("sha256").update(x).digest("hex");
const WATER=3,SOIL=22,STONE=13,H=640;
function upperLip(n,clean,g) {
  const {up,direction:d}=g, lip=d===1?up.hi:up.lo;
  const count=Math.min(Math.ceil((up.hi-up.lo+1)*.25),Math.ceil(n*.07));
  const board=clean.slice(), cols=[], edits=new Set();
  for(let k=0;k<count;k++){
    const x=lip-k*d;
    assert.ok(x>=up.lo&&x<=up.hi,"modification escaped original source");
    const at=y=>4*(x*n+y);
    let y=up.line;
    while(y<n-1&&clean[at(y)]===WATER)y++;
    const top=y;
    assert.ok(top>up.line&&clean[at(top)]===SOIL,"source surface isn't soil");
    assert.equal(clean[at(top)+2],5,"unexpected source moisture");
    while(y<n-1&&clean[at(y)]===SOIL)y++;
    assert.ok(y>top&&y<n-1);assert.equal(clean[at(y)],STONE);
    const a=at(top),b=at(y);
    // Preserve water/mineral stock and every species count within this column.
    // Make the existing surface impermeable without changing its height.
    board.set(clean.subarray(b,b+4),a);board.set(clean.subarray(a,a+4),b);
    edits.add(a);edits.add(b);
    cols.push({x,top,buriedAt:y});
  }
  for(let i=0;i<clean.length;i+=4)if(!edits.has(i))
    for(let k=0;k<4;k++)assert.equal(board[i+k],clean[i+k]);
  assert.deepEqual(inspectTerraces(n,board),g);
  return {board,cols};
}

const options=process.argv.slice(4);
const declared=[2,3,4,5,6,8,9,10,11,12,13,14,15,16];
const pilot=options.length===0 || options[0]==="pilot";
const sizes=pilot?[300,450]:[Number(options[0])];
const ids=pilot?[1,7]:options[1].split(",").map(Number);
assert.ok(pilot||(sizes.every(n=>[300,450].includes(n))&&ids.length===7&&new Set(ids).size===ids.length&&
  [declared.slice(0,7),declared.slice(7)].some(shard=>shard.every((v,i)=>ids[i]===v))),"unregistered cohort");
const pairs=[], rejected=[];
for(const n of sizes)for(const id of ids){
  const sid=String(id).padStart(2,"0"), seed="rw2-baseline-"+sid, evo=0x4d415000+id;
  let base,budget,reference;
  function reject(mirrored,stage,error){
    if(pilot)throw error;
    if(!(error instanceof assert.AssertionError)&&error.message!=="overlapping terrain knots")throw error;
    const row={n,sid,mirrored,stage,reason:error.message};
    rejected.push(row);
    console.log("MAP02_TOPOLOGY_REJECT "+JSON.stringify(row));
  }
  try{
    ({cells:base,budget}=compactSaddle(n,terracedFixture(n,seed),"thin-bedrock-thread"));
  }catch(e){for(const mirrored of [false,true])reject(mirrored,"static-reference",e);continue;}
  try{
    reference=upperLip(n,base,inspectTerraces(n,base));
  }catch(e){for(const mirrored of [false,true])reject(mirrored,"cap-reference",e);continue;}
  for(const mirrored of [false,true]){
    let raw,g,variation,layout,z,bc;
    try {
      raw=mirrored?mirror(n,base):base;g=inspectTerraces(n,raw);
      variation=upperLip(n,raw,g);
      assert.deepEqual(variation.board,mirrored?mirror(n,reference.board):reference.board);
      layout=receiver(n,raw,g);z=regions(n,g,layout);bc=bands(n,g,raw);
    }catch(e){reject(mirrored,"cap-mirror",e);continue;}
    const pin=pins[[n,sid,+mirrored].join("/")],dose=(g.up.hi-g.up.lo+1)*(g.freeboard+2);
    if(pin)assert.equal(dose,pin[3]);
    const arms=[];
    for(const [index,board] of [raw,variation.board].entries()){
      const mode=index?"upperLip":"original";
      const {out,before,lower}=retainedBalance(n,board,g,mirrored,true);
      const {at,counts}=pulseBalance(g,mirrored,true), start=hash(out);
      const times=new Set([0,1,2,4,8,16,32,48,64,96,128,192,256,384,416,512,H]);
      const c=collect(n,g,layout,z,times),p=collect(n,g,layout,z,times);
      const ctrl=assay(n,out,g,evo,false,{bands:bc,observe:c.observe});
      const pulse=assay(n,out,g,evo,true,{bands:bc,observe:p.observe,pulseParityAt:at});
      assert.equal(hash(out),start);assert.equal(ctrl.added,0);assert.equal(pulse.added,dose);
      assert.equal(sum(counts),dose);
      assert.deepEqual(ctrl.initial,pulse.initial);
      assert.equal(ctrl.startTotal,budget.liquid+budget.soilWater);
      for(const a of [ctrl,pulse])for(const rec of a.checkpoints)assert.equal(rec.unaccounted,0);
      assert.equal(c.rows.size,times.size);assert.equal(p.rows.size,times.size);
      const trace=[];
      for(const [tick,a] of c.rows){
        const b=p.rows.get(tick);
        assert.equal(sum(a.ledger),ctrl.startTotal);assert.equal(sum(b.ledger),ctrl.startTotal+dose);
        const entry={tick,ledger:diff(b.ledger,a.ledger),stores:b.stores.map((r,k)=>diff(r,a.stores[k])),
          standing:b.standing-a.standing,standingMouth:b.standingMouth-a.standingMouth};
        assert.equal(sum(entry.ledger),dose);assert.equal(sum(entry.stores.map(sum)),dose);
        if(tick===0) {
          assert.deepEqual(entry.ledger,[dose,0,0,0,0,0,0,0]);
          assert.equal(entry.stores[1][0],dose);
        }
        trace.push(entry);
      }
      assert.equal(c.late.length,H-512+1); assert.equal(p.late.length,H-512+1);
      const terminal=trace.at(-1).standing, lateMin=Math.min(...diff(p.late,c.late));
      const {crest,landing}=pulse.crossingBand;
      const clean=ctrl.first.sideEdge===null&&pulse.first.sideEdge===null;
      const crossing=crest!==null&&landing!==null&&crest<=landing+1&&ctrl.crossingBand.crest===null&&ctrl.crossingBand.landing===null&&clean;
      if(!index&&pin)assert.deepEqual([start,ctrl.digestAtHorizon,pulse.digestAtHorizon,pulse.added,ctrl.crossingBand,pulse.crossingBand,ctrl.first.sideEdge,pulse.first.sideEdge,terminal,lateMin],pin);
      const info={mode,start,initial:ctrl.initial,before,lower,counts,dose,clean,crossing,
        ctrlBand:ctrl.crossingBand,pulseBand:pulse.crossingBand,side:[ctrl.first.sideEdge,pulse.first.sideEdge],
        trace,lateMin,terminal,strictTerminal:crossing&&terminal>0,strictLate:crossing&&lateMin>0};
      arms.push(info);
    }
    const [a,b]=arms;
    for(const k of ["initial","before","lower","counts","dose"])assert.deepEqual(a[k],b[k]);
    const score=b.terminal-a.terminal;
    const report={n,sid,mirrored,direction:g.direction,topology:{spillY:g.spillY,head:g.head,sourceVolume:g.up.volume,lowerVolume:g.down.volume},count:variation.cols.length,dose,
      arms:arms.map(a=>({mode:a.mode,clean:a.clean,crossing:a.crossing,ctrlBand:a.ctrlBand,pulseBand:a.pulseBand,side:a.side,lateMin:a.lateMin,terminal:a.terminal,
        key:[64,128,256,H].map(t=>({tick:t,...keyCounts(a.trace.find(r=>r.tick===t))}))})),score};
    console.log("MAP02_UPPER_LIP "+JSON.stringify(report));
    pairs.push({...report,full:arms,editedColumns:variation.cols});
  }
}
function group(mode,index) {
  const arms=pairs.map(r=>r.full[index]);
  const sumKeys=k=>sum(arms.map(a=>keyCounts(a.trace.at(-1))[k]));
  return [mode,{pairs:arms.length,registered:2*sizes.length*ids.length,dose:sum(arms.map(a=>a.dose)),clean:arms.filter(a=>a.clean).length,crossing:arms.filter(a=>a.crossing).length,
    terminal:arms.filter(a=>a.strictTerminal).length,sustained:arms.filter(a=>a.strictLate).length,
    standing:sumKeys("standing"),upperLiquid:sumKeys("upperLiquid"),upperApproachSoil:sumKeys("upperApproachSoil"),
    lowerLiquid:sumKeys("lowerLiquid"),lowerSoil:sumKeys("mouthSoil")+sumKeys("remainderSoil")}];
}
const summary=Object.fromEntries([group("original",0),group("upperLip",1)]);
const gain=d=>pairs.filter(r=>r.direction===d&&r.full[1].strictLate&&r.score>0).length;
assert.equal(pairs.length+rejected.length,2*sizes.length*ids.length);
const meetsDevelopmentScreen=rejected.length===0&&summary.upperLip.clean===pairs.length&&summary.upperLip.sustained>=summary.original.sustained+2&&gain(-1)>0&&gain(1)>0;
console.log("MAP02_UPPER_LIP_SUMMARY "+JSON.stringify({summary,gainLeft:gain(-1),gainRight:gain(1),meetsDevelopmentScreen,deltaOfDeltas:pairs.map(r=>r.score),rejected}));
writeFileSync(process.argv[3],JSON.stringify({pairs,summary,meetsDevelopmentScreen,rejected})+"\n");
