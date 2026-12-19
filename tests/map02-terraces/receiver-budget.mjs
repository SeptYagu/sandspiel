import { writeFileSync } from "node:fs";
// MAP-02 static, paired Eulerian (stock, not lineage) accounting only.
// No changes to water, terrain, simulation seeds, model, fixture or acceptance.
import { pathToFileURL } from "node:url";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { terracedFixture } from "./terraced-fixture.mjs";
import { compactSaddle } from "./compact-saddle.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
import { mirror,bands } from "./mirror-crossover.mjs";
import { retainedBalance,pulseBalance } from "./parity-split.mjs";
import { assay } from "./water-pulse.mjs";
const pins={"300/01/0":[["84c7120713879d57cfc9dfe8aff9b947d229339b63121a5b34f29fadaeca27f1","70ada570e474f26128898540a114aa8a294e10741c4b39b08d89268fb2e8fb86","e30acac06b37ae4f222bf6231f2496ddbfa6693bb86710cf57e26f478eba47a0",651,{"crest":null,"landing":null},{"crest":16,"landing":17},null,null,0,0],["3ca1299b5e8e036b1b40846aaa688d29933abc0317b619a3b407ac288f53af78","0726040b793a1737173714d37765b9eceaff4db2f77fe2ee039d0455b35d4b94","60ae1a65327b65ae8f8fc9b79c1dafc2a5972e7e06b0b18f27bdb09f6f9917f4",651,{"crest":null,"landing":null},{"crest":18,"landing":19},null,null,0,0]],"300/01/1":[["2516719c994e93fc3f36b9571e71f14c09b660ffb98ccd8b29efaed867461866","a1d03abfb33cffd27941288bf5cd83d72d9e775a8bb5f9cd4f2c5b9476599f72","690e0a0de65fef697352ff5385d9276123476efd484ecc155e4215cfe3e6bac3",651,{"crest":null,"landing":null},{"crest":9,"landing":10},null,null,0,0],["f1e1ffd9ea0ef31d6ba97abddf97ad31818dec85dbbe6f04e70ed9a426327e4a","f5b4e4a6ee2401e8a243e72df30e8c9ecce8e0d774dd952d538b240552bd7a1b","3dfad9c15eacdd1e3d8a244c9672c604bbe55d68a8856096bdf021bbff5c4fd2",651,{"crest":null,"landing":null},{"crest":15,"landing":16},null,null,0,0]],"300/07/0":[["59658c0d3dd263d069695ee799925d04cf6dd3f1aca06c232e562c42bc373b7d","08eb1a56ee421b3d6e0a2e2930c45b0355d7f6d3686be8189439d1d58db56f82","bda767010daa4caa33ccb9ec1cd4d801e7e06749c9399b53ca3d184827d88e9a",648,{"crest":null,"landing":null},{"crest":15,"landing":16},null,null,0,0],["40bdf4f9e84f932513cf586f6365fbec0c433b053e9c3792df8124074e03bfb3","c14422bb290c0d40bbfe9b4a600dac9dd8f6821663cff76bceb8b4c376357d6b","ff09c6e39c5e87a036462cafa2172ad354c13ca5d0fcf407f74bb109832837bf",648,{"crest":null,"landing":null},{"crest":18,"landing":19},null,null,6,4]],"300/07/1":[["6af61abd4463cdb9dbbac2f6445fcdc6b94f2ecba80c769a52554d2ed05b591a","17dd9aa72305c7258c8e71fc792caed9f92b84e5305fbc62fda1fe8e115de147","16680d3877f1afbbbb160e8ed2b55d9af47ba5b2f1a463b701d8375e9b239614",648,{"crest":null,"landing":null},{"crest":16,"landing":17},null,null,-3,-6],["572473241873db33f6d54c2582fe86465d99d16cf55f91bc784f83974393bf08","c79af6fb9ffdf4a7fced669e314fe42e026f2f26b98a2ba360ec86dfe16201d9","dfa46ffa18e7738294111af1a20c9eacce3e107f89f1fc41dac2ea40e1df095c",648,{"crest":null,"landing":null},{"crest":51,"landing":52},null,null,-9,-9]],"450/01/0":[["d204b6f870a387fa89728487fe0db51256fa7c74d1e135e2448edf7fbf69eb64","4a9992c67c113c89681ed36c99e3d1f0312ab4f35dcaee79f81a1eac17ad2fbf","4b2a4a25fca72b1592bb6964540962877376d16374ac06df2bf4f0353d8340af",1278,{"crest":null,"landing":null},{"crest":35,"landing":36},null,null,0,0],["ba7d6fac5eda2eda3c45b80d356177fb618ad6b24aee6707e03052e232a5f640","91ff7d6de9dbd8080436ed0493dbf7707e9b50bb20b22f6f2fe303daf435ea34","0b3f218b8a7ab40c31c959e5d27f263e7a0004a6e773ceb9b2b4f430877c8e50",1278,{"crest":null,"landing":null},{"crest":null,"landing":null},null,null,0,0]],"450/01/1":[["df3b50182080ea7ad034e57698421ad410a75286f94ae9dd3870b326cfb789de","1d6042d2f41aeafe3539dd4e0b2a4d2b5c60b96cc956fb4e99d58290ff853b64","42580cd03d4eeb93314b2db1a39fcb828d8c071a276bfeff5e6a1754ce4c296c",1278,{"crest":null,"landing":null},{"crest":31,"landing":32},null,null,0,0],["f57350b486f85b2bc9e5d4cb42f50abab9d6b2651f33cda759c1466335875d10","f5b2765eb4802643886f8624963721ae695646b93acbee6e705b933fa2e8f7ce","b0d7b142070bdb21f7353bc41a7ec966b18bf661f826f3412dedcaf2f8f8c4a2",1278,{"crest":null,"landing":null},{"crest":29,"landing":30},null,null,0,0]],"450/07/0":[["dc4995304a252cdc34840f474a78a65fa54755c98594c106d7d1b96a86a0b479","851e90ab3ed8aa0ccc98f7520ca8f50e04b1ccc3ea2dbf2c40b860085a2c0e35","e304aa5eac597c04fc05c3a94816f1ebf52246e895e946339ffa63ba303259a6",1230,{"crest":null,"landing":null},{"crest":49,"landing":50},null,null,13,10],["ad9ec5f7befcf32fad3e7fbdc8d4fbc80ca2bf77557a8dd6eded2cb906f17d3a","371e121fa2d83e52faf85563e1cf8ff1302567bca5db12a449af3290db059f06","a6852f9acbc83469cae93a507abd9ea7a360de20aebd5924643295e36ed67089",1230,{"crest":null,"landing":null},{"crest":34,"landing":35},null,null,-1,-1]],"450/07/1":[["2cb530154ffa9ff28a9858e9bad8bb3c487d41bbc75e075b2008740bc9abf1cb","c8f5a01a4e96eadc13ad9ce89bf43b07c92a91fced139f2a1c30cb946082fde3","0f2dcfcc8497da40f006579cbbf0101038516542eb8be7087261e93ea183330d",1230,{"crest":null,"landing":null},{"crest":null,"landing":null},null,null,6,4],["42e82a819af5df623370c1d63c20ae7d418c8c86231fa13b5beeea8c9ba935be","e7ea5a9c3aa043443bc3adbd5afc0a5d734eeb84c5ed4b190dac3a36203e7000","d891be087f7461eed6b5c242af5cf3e92c36fe41e7e2bd5fe6d86cf21e9ec6b8",1230,{"crest":null,"landing":null},{"crest":null,"landing":null},416,null,16,16]]};
const SOIL=22,STONE=13,WATER=3,WALL=1,H=640;
const names=["exterior","upper","approach","crest","landing","descent","lowerMouth","lowerRest"];
const labels=["liquid","ice","steam","cloud","shallowSoil","deepSoil","biota","organic"];
const assigned=Object.fromEntries([[3,0],[9,1],[20,2],[21,3],[23,7],...[11,15,18,19,24,25,26,27,28].map(id=>[id,6])]);
const sum=a=>a.reduce((t,v)=>t+v,0);
const cols=(rows,k)=>sum(rows.map(r=>r[k]));
const sub=(b,a)=>b.map((v,i)=>v-a[i]);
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

function regions(n,g,lower){
  const single=new Int32Array(n);
  const lowerByX=new Map(lower.columns.map(v=>[v.x,v.near?6:7]));
  const [left,right]=[Math.min(g.up.lo,g.down.lo),Math.max(g.up.hi,g.down.hi)];
  for(let x=0;x<n;x++){
    const q=g.direction*(x-g.crestX);
    single[x]=lowerByX.get(x)??(x>=g.up.lo&&x<=g.up.hi?1:
      x<left||x>right?0:q < -1?2:q<=0?3:q<=2?4:5);
  }
  assert.ok(names.every((_,i)=>single.includes(i)));
  return single;
}
function census(n,board,zone,layout,g){
  const stores=names.map(()=>labels.map(()=>0));
  for(let x=0;x<n;x++){
    const row=stores[zone[x]];
    let sd=0;
    for(let i=x*n*4;i<(x+1)*n*4;i+=4){
      const kind=board[i];
      if(kind===SOIL){row[++sd<=4?4:5]+=board[i+2];continue;}
      sd=0;
      const target=assigned[kind];
      if(target===undefined)continue;
      row[target]+=target===6?board[i+2]&15:target===7?board[i+1]&15:1;
    }
  }
  let standing=0,standingMouth=0;
  for(const {x,top,p,near} of layout.columns){
    if(![SOIL,STONE,WALL].includes(board[p]))continue;
    for(let y=top-1;y>=g.down.line&&board[(x*n+y)*4]===WATER;y--){
      standing++;if(near)standingMouth++;
    }
  }
  return {stores,standing,standingMouth};
}
function collect(n,g,layout,areas,times){
  const rows=new Map(),late=[];
  function observe(tick,b,engineLedger) {
    if(tick>=512) {
      let v=0;
      for(const {x,top,p} of layout.columns)if([SOIL,STONE,WALL].includes(b[p]))
        for(let y=top-1;y>=g.down.line&&b[(x*n+y)*4]===WATER;y--)v++;
      late.push(v);
    }
    if(!times.has(tick))return;
    const row=census(n,b,areas,layout,g), l=engineLedger();
    assert.deepEqual(labels.map((_,k)=>cols(row.stores,k)),l,"independent regional census != engine compartments");
    assert.equal(l[6]+l[7],0,"unexpected biomass/reserves or hidden shared bed in physical experiment");
    row.ledger=l;rows.set(tick,row);
  }
  return {observe,rows,late};
}
function matches(arm, cv,dose,control,pulse,d,lateMin) {
  const {crest,landing}=pulse.crossingBand;
  const crossing=crest!==null&&landing!==null&&crest<=landing+1&&control.crossingBand.crest===null&&control.crossingBand.landing===null&&pulse.first.sideEdge===null;
  assert.deepEqual([arm,control.digestAtHorizon,pulse.digestAtHorizon,dose,control.crossingBand,pulse.crossingBand,control.first.sideEdge,pulse.first.sideEdge,d,lateMin],cv);
  const clean=control.first.sideEdge===null&&pulse.first.sideEdge===null;
  for(const a of [control,pulse])for(const v of a.checkpoints)assert.equal(v.unaccounted,0);
  return {crossing,clean};
}
function keyCounts(row){
  const {stores:d,ledger:l,standing,standingMouth}=row, soil=(...zs)=>sum(zs.map(z=>d[z][4]+d[z][5]));
  return {liquid:l[0],ice:l[1],steam:l[2],cloud:l[3],shallow:l[4],deep:l[5],biota:l[6],organic:l[7],
    exteriorSoil:soil(0),upperApproachSoil:soil(1,2),crestSoil:soil(3),landingDescentSoil:soil(4,5),
    mouthSoil:soil(6),remainderSoil:soil(7),sideLiquid:d[0][0],upperLiquid:d[1][0],throatLiquid:d[2][0]+d[3][0],
    landingLiquid:d[4][0],descentLiquid:d[5][0],lowerLiquid:d[6][0]+d[7][0],standing,standingMouth};
}
export {receiver,regions,collect,keyCounts};
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
const pairs=[];
for(const n of [300,450])for(const id of [1,7]){
  const sid=String(id).padStart(2,"0"),sim=0x4d415000+id;
  const {cells:frozen,budget}=compactSaddle(n,terracedFixture(n,"rw2-baseline-"+sid),"thin-bedrock-thread");
  const samplesBySide=[];
  for(const mirrored of [false,true]) {
    const raw=mirrored?mirror(n,frozen):frozen,g=inspectTerraces(n,raw);
    const layout=receiver(n,raw,g), capped=cap(raw,layout.bed), z=regions(n,g,layout),bc=bands(n,g,raw);
    if(mirrored)assert.deepEqual(Array.from(z),samplesBySide[0].reverse());
    else samplesBySide.push(Array.from(z));
    assert.deepEqual(inspectTerraces(n,capped),g);
    const baseline=pins[[n,sid,+mirrored].join("/")];
    for(const [i,board] of [raw,capped].entries()){
      const pin=baseline[i], dose=pin[3], type=i?"capped":"original";
      const {out}=retainedBalance(n,board,g,mirrored,true);
      const {at}=pulseBalance(g,mirrored,true);
      const plan=new Set([0,1,2,4,8,16,32,48,64,96,128,192,256,384,416,512,640,
        ...[...Object.values(pin[4]),...Object.values(pin[5]),pin[6],pin[7]].filter(v=>v!==null)]);
      const c=collect(n,g,layout,z,plan),p=collect(n,g,layout,z,plan);
      const cArm=assay(n,out,g,sim,false,{bands:bc,observe:c.observe});
      const pArm=assay(n,out,g,sim,true,{bands:bc,observe:p.observe,pulseParityAt:at});
      assert.equal(cArm.startTotal,budget.liquid+budget.soilWater);assert.equal(cArm.added,0);assert.equal(pArm.added,dose);
      const trace=[];
      for(const [tick,cp] of c.rows){
        const pp=p.rows.get(tick);
        assert.equal(sum(cp.ledger),cArm.startTotal);
        assert.equal(sum(pp.ledger),pArm.startTotal+dose);
        const stores=pp.stores.map((r,k)=>sub(r,cp.stores[k])), ledger=sub(pp.ledger,cp.ledger);
        assert.equal(sum(ledger),dose);assert.equal(sum(stores.map(sum)),dose);
        const row={tick,stores,ledger,standing:pp.standing-cp.standing,standingMouth:pp.standingMouth-cp.standingMouth};
        if(tick===0)assert.deepEqual(stores,names.map((_,z)=>labels.map((_,k)=>z===1&&k===0?dose:0)));
        trace.push(row);
      }
      assert.equal(c.rows.size,plan.size);assert.equal(p.rows.size,plan.size);
      assert.equal(c.late.length,H-512+1);assert.equal(p.late.length,H-512+1);
      const lateMin=Math.min(...sub(p.late,c.late)), atH=trace.at(-1).standing;
      const {clean,crossing}=matches(hash(out),pin,dose,cArm,pArm,atH,lateMin);
      const record={n,sid,mirrored,direction:g.direction,type,dose,crossing,clean,
        control:{hash:cArm.digestAtHorizon,spill:cArm.crossingBand,side:cArm.first.sideEdge},
        pulse:{hash:pArm.digestAtHorizon,spill:pArm.crossingBand,side:pArm.first.sideEdge},
        lateMin,run:trace};
      pairs.push(record);
      const checkpoints=[64,128,256,512,640].map(t=>{
        const x=trace.find(row=>row.tick===t);return {tick:t,...keyCounts(x)};
      });
      console.log("MAP02_BUDGET_ROW "+JSON.stringify({n,sid,direction:g.direction,type,dose,crossing,clean,lateMin,checkpoints}));
    }
  }
}
const summarize=rows=>{
  const newest=rows.map(x=>keyCounts(x.run.at(-1))), total=(k)=>sum(newest.map(x=>x[k]));
  const counts=Object.fromEntries(Object.keys(newest[0]).map(k=>[k,total(k)]));
  return {pairs:rows.length,dose:sum(rows.map(r=>r.dose)),totals:counts};
};
console.log("MAP02_BUDGET_SUMMARY "+JSON.stringify({names,labels,samples:pairs.reduce((a,x)=>a+x.run.length,0),
  original:summarize(pairs.filter(x=>x.type==="original")),
  capped:summarize(pairs.filter(x=>x.type==="capped")),
  witnessedOriginal:summarize(pairs.filter(x=>x.type==="original"&&x.clean&&x.crossing)),
  witnessedCapped:summarize(pairs.filter(x=>x.type==="capped"&&x.clean&&x.crossing))}));
writeFileSync(process.argv[3],JSON.stringify({names,labels,pairs})+"\n");

}
