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
import { edgeBowlTrace,summarizeTrace } from "./edge-bowl-trace.mjs";
import { edgeOriginAudit } from "./edge-origin-audit.mjs";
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
const audit=process.env.MAP02_EDGE_AUDIT==="1";
const forensicPins={"10/0":[["original",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}],["upperLip",{"control":[480,519,40,{"atmospheric":38,"pond-connected":0,"unresolved":2}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}]],"10/1":[["original",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}],["upperLip",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}]],"11/0":[["original",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}],["upperLip",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}]],"11/1":[["original",{"control":[480,519,40,{"atmospheric":39,"pond-connected":0,"unresolved":1}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}],["upperLip",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}]],"08/0":[["original",{"control":[352,393,42,{"atmospheric":26,"pond-connected":0,"unresolved":16}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}],["upperLip",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}]],"08/1":[["original",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}],["upperLip",{"control":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}],"pulse":[null,null,0,{"atmospheric":0,"pond-connected":0,"unresolved":0}]}]]};
const fullDevelopmentPins={"450/02/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":32,"landing":33}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}]],"450/02/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":45,"landing":46}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":29,"landing":30}]],"450/03/0":[[true,true,2,0,[null,null],{"crest":null,"landing":null},{"crest":41,"landing":42}],[true,true,1,-4,[null,null],{"crest":null,"landing":null},{"crest":33,"landing":34}]],"450/03/1":[[false,true,-8,-12,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,11,10,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}]],"450/04/0":[[true,true,-5,-6,[null,null],{"crest":null,"landing":null},{"crest":16,"landing":17}],[true,true,33,33,[null,null],{"crest":null,"landing":null},{"crest":16,"landing":17}]],"450/04/1":[[true,true,7,7,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],[true,true,2,-2,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}]],"450/05/0":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}]],"450/05/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":29,"landing":30}]],"450/06/0":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":45,"landing":46}]],"450/06/1":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":43,"landing":44}]],"450/08/0":[[false,false,0,0,[352,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":35,"landing":36}]],"450/08/1":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":31,"landing":32}]],"450/09/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":34,"landing":35}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}]],"450/09/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":35,"landing":36}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}]],"300/02/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":16,"landing":17}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}]],"300/02/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}]],"300/03/0":[[true,true,3,-1,[null,null],{"crest":null,"landing":null},{"crest":23,"landing":24}],[true,true,18,18,[null,null],{"crest":null,"landing":null},{"crest":22,"landing":23}]],"300/03/1":[[true,true,-4,-5,[null,null],{"crest":null,"landing":null},{"crest":21,"landing":22}],[true,true,23,23,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}]],"300/04/0":[[true,true,10,10,[null,null],{"crest":null,"landing":null},{"crest":10,"landing":11}],[true,true,25,24,[null,null],{"crest":null,"landing":null},{"crest":10,"landing":11}]],"300/04/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":8,"landing":9}],[true,true,30,29,[null,null],{"crest":null,"landing":null},{"crest":8,"landing":9}]],"300/05/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":24,"landing":25}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}]],"300/05/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}]],"300/06/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":18,"landing":19}]],"300/06/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":21,"landing":22}]],"300/08/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":24,"landing":25}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}]],"300/08/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":22,"landing":23}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":21,"landing":22}]],"300/09/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}]],"300/09/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":7,"landing":8}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":7,"landing":8}]],"450/10/0":[[true,true,1,1,[null,null],{"crest":null,"landing":null},{"crest":30,"landing":31}],[false,false,2,2,[480,null],{"crest":null,"landing":null},{"crest":25,"landing":26}]],"450/10/1":[[false,true,-5,-7,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,26,26,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}]],"450/11/0":[[false,true,0,-1,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,7,6,[null,null],{"crest":null,"landing":null},{"crest":33,"landing":34}]],"450/11/1":[[false,false,3,2,[480,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,4,3,[null,null],{"crest":null,"landing":null},{"crest":34,"landing":35}]],"450/12/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":32,"landing":33}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}]],"450/12/1":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}]],"450/13/0":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":42,"landing":43}]],"450/13/1":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":40,"landing":41}]],"450/14/0":[[false,true,10,8,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,9,7,[null,null],{"crest":null,"landing":null},{"crest":50,"landing":51}]],"450/14/1":[[false,true,3,1,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,22,21,[null,null],{"crest":null,"landing":null},{"crest":50,"landing":51}]],"450/15/0":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":41,"landing":42}]],"450/15/1":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":41,"landing":42}]],"450/16/0":[[false,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}]],"450/16/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":23,"landing":24}]],"300/10/0":[[true,true,11,11,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],[true,true,10,10,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}]],"300/10/1":[[true,true,8,8,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],[true,true,12,11,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}]],"300/11/0":[[true,true,9,8,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],[true,true,22,18,[null,null],{"crest":null,"landing":null},{"crest":23,"landing":24}]],"300/11/1":[[true,true,-3,-4,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],[true,true,15,15,[null,null],{"crest":null,"landing":null},{"crest":17,"landing":18}]],"300/12/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}]],"300/12/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}]],"300/13/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":33,"landing":34}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}]],"300/13/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":29,"landing":30}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}]],"300/14/0":[[true,true,7,6,[null,null],{"crest":null,"landing":null},{"crest":30,"landing":31}],[true,true,5,3,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}]],"300/14/1":[[false,true,10,9,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null}],[true,true,20,16,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}]],"300/15/0":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":18,"landing":19}]],"300/15/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":21,"landing":22}],[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":18,"landing":19}]],"300/16/0":[[true,true,1,1,[null,null],{"crest":null,"landing":null},{"crest":17,"landing":18}],[true,true,15,15,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}]],"300/16/1":[[true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],[true,true,1,1,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}]]};
const declared=[2,3,4,5,6,8,9,10,11,12,13,14,15,16];
const pilot=options.length===0 || options[0]==="pilot";
const diagnose=options[0]==="diagnose";
const forensic=options[0]==="forensic";
if(forensic)assert.ok(audit);
const incidentPins={"04/0":[[true,true,-5,-6,[null,null],{"crest":null,"landing":null},{"crest":16,"landing":17},[[64,-25,1,1020,67,1,-1,0],[128,2,7,936,100,77,0,0],[256,-8,-1,816,74,226,5,0],[640,-5,-5,766,108,247,1,3]]],[true,true,33,33,[null,null],{"crest":null,"landing":null},{"crest":16,"landing":17},[[64,-8,0,982,74,0,1,0],[128,15,18,897,87,79,3,0],[256,27,30,825,51,210,4,0],[640,33,33,793,55,235,3,1]]]],"04/1":[[true,true,7,7,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21},[[64,4,3,1023,65,0,1,0],[128,7,9,930,100,75,5,0],[256,8,12,819,72,206,11,0],[640,7,7,771,104,234,-2,6]]],[true,true,2,-2,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21},[[64,-35,-1,996,63,0,1,0],[128,11,12,916,85,77,3,0],[256,15,9,844,59,209,-1,0],[640,2,2,815,72,243,-12,-1]]]],"10/0":[[true,true,1,1,[null,null],{"crest":null,"landing":null},{"crest":30,"landing":31},[[64,4,-1,1131,71,5,2,0],[128,2,5,1061,96,73,-1,0],[256,18,14,957,89,182,0,0],[640,1,1,915,127,202,0,-3]]],[false,false,2,2,[480,null],{"crest":null,"landing":null},{"crest":25,"landing":26},[[64,5,-3,1104,77,3,-3,0],[128,7,6,1011,103,79,-6,0],[256,25,17,957,71,206,-10,0],[640,2,2,921,91,236,-6,-2]]]],"10/1":[[false,true,-5,-7,[null,null],{"crest":null,"landing":null},{"crest":null,"landing":null},[[64,-14,-5,1154,66,0,2,0],[128,-26,-10,1074,104,66,3,0],[256,-20,-10,936,87,224,5,0],[640,-5,-5,896,99,255,-2,-1]]],[true,true,26,26,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26},[[64,11,2,1112,64,-1,-2,0],[128,5,16,1050,92,53,5,0],[256,27,26,965,65,178,8,0],[640,26,26,924,78,206,3,4]]]]};
const sizes=pilot?[300,450]:(diagnose||forensic)?[450]:[Number(options[0])];
const ids=pilot?[1,7]:diagnose?[4,10]:forensic?[8,10,11]:options[1].split(",").map(Number);
assert.ok(pilot||diagnose||forensic||(sizes.every(n=>[300,450].includes(n))&&ids.length===7&&new Set(ids).size===ids.length&&
  [declared.slice(0,7),declared.slice(7)].some(shard=>shard.every((v,i)=>ids[i]===v))),"unregistered cohort");
const pairs=[], rejected=[];
for(const n of sizes)for(const id of ids){
  const sid=String(id).padStart(2,"0"), seed="rw2-baseline-"+sid, evo=0x4d415000+id;
  let base,budget,reference;
  function reject(mirrored,stage,error){
    if(pilot||diagnose||forensic)throw error;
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
      const edgeC=diagnose?edgeBowlTrace(n,out,g,layout):null,edgeP=diagnose?edgeBowlTrace(n,out,g,layout):null;
      const auditC=audit?edgeOriginAudit(n,out,g,{forensic}):null,auditP=audit?edgeOriginAudit(n,out,g,{forensic}):null;
      const observe=(meter,local,origin)=>(...args)=>{meter.observe(...args);local?.observe(...args);origin?.observe(...args);};
      const ctrl=assay(n,out,g,evo,false,{bands:bc,observe:observe(c,edgeC,auditC)});
      const pulse=assay(n,out,g,evo,true,{bands:bc,observe:observe(p,edgeP,auditP),pulseParityAt:at});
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
      if(diagnose){
        const c=edgeC.result(ctrl.first.sideEdge),p=edgeP.result(pulse.first.sideEdge);
        info.diagnostic={control:c,pulse:p,lower:summarizeTrace(c,p)};
        assert.equal(info.diagnostic.lower.firstMin.delta,lateMin);
        assert.equal(info.diagnostic.lower.checkpoints.at(-1).delta,terminal);
      }
      if(audit)info.edgeAudit={control:auditC.result(ctrl.first.sideEdge),pulse:auditP.result(pulse.first.sideEdge)};
      arms.push(info);
    }
    const [a,b]=arms;
    for(const k of ["initial","before","lower","counts","dose"])assert.deepEqual(a[k],b[k]);
    const score=b.terminal-a.terminal;
    const report={n,sid,mirrored,direction:g.direction,topology:{spillY:g.spillY,head:g.head,sourceVolume:g.up.volume,lowerVolume:g.down.volume},count:variation.cols.length,dose,
      arms:arms.map(a=>({mode:a.mode,clean:a.clean,crossing:a.crossing,ctrlBand:a.ctrlBand,pulseBand:a.pulseBand,side:a.side,lateMin:a.lateMin,terminal:a.terminal,
        key:[64,128,256,H].map(t=>({tick:t,...keyCounts(a.trace.find(r=>r.tick===t))}))})),score};
    if(diagnose){
      const pin=report.arms.map(t=>[t.crossing,t.clean,t.terminal,t.lateMin,t.side,t.ctrlBand,t.pulseBand,t.key.map(k=>[k.tick,k.standing,k.lowerLiquid,k.upperLiquid,k.shallow,k.deep,k.steam,k.cloud])]);
      assert.deepEqual(pin,incidentPins[[sid,+mirrored].join("/")],"incident no longer reproduces predecessor");
      const brief=arms.map(a=>{
        const d=a.diagnostic;
        const survey=(z)=>Object.fromEntries(Object.entries(z.boundary).map(([edge,obs])=>[edge,obs?{...obs,prior:obs.prior.map(r=>{
          const y=obs.target[0][1];return {...r,cells:r.cells.filter(cell=>Math.abs(cell[1]-y)<=12)};
        })}:null]));
        const geo=d.control.geometry;
        return {mode:a.mode,geometry:{leftBank:geo.leftBank,rightBank:geo.rightBank,spillY:geo.spillY,source:geo.upper,basin:geo.lower},
          control:survey(d.control),pulse:survey(d.pulse),lower:d.lower};
      });
      console.log("MAP02_INCIDENT "+JSON.stringify({n,sid,mirrored,direction:g.direction,brief}));
    }
    if(audit){
      if(!pilot&&!diagnose)assert.deepEqual(report.arms.map(a=>[a.crossing,a.clean,a.terminal,a.lateMin,a.side,a.ctrlBand,a.pulseBand]),
        fullDevelopmentPins[[n,sid,+mirrored].join("/")],"raw full-dev outcome changed under observer");
      const areas=arms.map(a=>[a.mode,Object.fromEntries(Object.entries(a.edgeAudit).map(([name,{records,...brief}])=>[name,brief]))]);
      console.log("MAP02_EDGE_AUDIT "+JSON.stringify({n,sid,mirrored,direction:g.direction,areas}));
    }
    if(forensic){
      const compact=a=>[a.first,a.last,a.wetTicks,a.counts];
      const observed=arms.map(a=>[a.mode,Object.fromEntries(Object.entries(a.edgeAudit).map(([k,v])=>[k,compact(v)]))]);
      assert.deepEqual(observed,forensicPins[[sid,+mirrored].join("/")],"origin audit evidence or original labels changed");
      for(const a of arms)for(const [arm,e] of Object.entries(a.edgeAudit)){
        const unresolved=e.records.flatMap(t=>t.contacts.filter(c=>c.kind==="unresolved").map(c=>{
          const q=c.forensic;return {tick:t.tick,x:c.x,y:c.y,bankY:c.bankY,now:c.now,
            prevBelow:q.rows.find(k=>k.x===c.x&&k.y===c.y+1)?.before,
            sourceAbove:q.sourceAbove,ordinaryPredecessors:c.candidates,
            switchablePhases:q.switchablePhases,soilCandidates:q.soilCandidates,
            competitors:q.rows.filter(x=>[3,9,20,21].includes(x.before[0])),
            thermal:q.thermal,soilOrClimate:q.soilOrClimate,directFallSupported:q.directFallSupported};
        }));
        if(unresolved.length)console.log("MAP02_FORENSIC "+JSON.stringify({n,sid,mirrored,direction:g.direction,mode:a.mode,arm,unresolved}));
      }
    }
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
