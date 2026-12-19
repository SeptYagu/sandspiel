// Independent controls and finite-mass measurements. No production import or config.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { caseBoards,identity } from "./subsurface-fixture.mjs";
import { receiver,regions,collect } from "./receiver-budget.mjs";
import { retainedBalance,pulseBalance } from "./parity-split.mjs";
import { bands } from "./mirror-crossover.mjs";
import { assay } from "./water-pulse.mjs";
const pins={"300/1/0":[651,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],"300/1/1":[651,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}],"300/7/0":[648,true,true,12,10,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],"300/7/1":[648,true,true,26,25,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],"450/1/0":[1278,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":23,"landing":24}],"450/1/1":[1278,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}],"450/7/0":[1230,true,true,23,23,[null,null],{"crest":null,"landing":null},{"crest":31,"landing":32}],"450/7/1":[1230,true,true,18,16,[null,null],{"crest":null,"landing":null},{"crest":37,"landing":38}],"450/2/0":[1143,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}],"450/2/1":[1143,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":29,"landing":30}],"450/3/0":[1180,true,true,1,-4,[null,null],{"crest":null,"landing":null},{"crest":33,"landing":34}],"450/3/1":[1180,true,true,11,10,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}],"450/4/0":[1120,true,true,33,33,[null,null],{"crest":null,"landing":null},{"crest":16,"landing":17}],"450/4/1":[1120,true,true,2,-2,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],"450/5/0":[1161,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}],"450/5/1":[1161,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":29,"landing":30}],"450/6/0":[1804,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":45,"landing":46}],"450/6/1":[1804,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":43,"landing":44}],"450/8/0":[1690,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":35,"landing":36}],"450/8/1":[1690,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":31,"landing":32}],"450/9/0":[1260,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}],"450/9/1":[1260,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}],"300/2/0":[588,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}],"300/2/1":[588,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}],"300/3/0":[624,true,true,18,18,[null,null],{"crest":null,"landing":null},{"crest":22,"landing":23}],"300/3/1":[624,true,true,23,23,[null,null],{"crest":null,"landing":null},{"crest":20,"landing":21}],"300/4/0":[558,true,true,25,24,[null,null],{"crest":null,"landing":null},{"crest":10,"landing":11}],"300/4/1":[558,true,true,30,29,[null,null],{"crest":null,"landing":null},{"crest":8,"landing":9}],"300/5/0":[602,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],"300/5/1":[602,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}],"300/6/0":[872,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":18,"landing":19}],"300/6/1":[872,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":21,"landing":22}],"300/8/0":[904,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],"300/8/1":[904,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":21,"landing":22}],"300/9/0":[651,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}],"300/9/1":[651,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":7,"landing":8}],"450/10/0":[1242,false,false,2,2,[480,null],{"crest":null,"landing":null},{"crest":25,"landing":26}],"450/10/1":[1242,true,true,26,26,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}],"450/11/0":[1530,true,true,7,6,[null,null],{"crest":null,"landing":null},{"crest":33,"landing":34}],"450/11/1":[1530,true,true,4,3,[null,null],{"crest":null,"landing":null},{"crest":34,"landing":35}],"450/12/0":[1026,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}],"450/12/1":[1026,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}],"450/13/0":[1793,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":42,"landing":43}],"450/13/1":[1793,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":40,"landing":41}],"450/14/0":[1620,true,true,9,7,[null,null],{"crest":null,"landing":null},{"crest":50,"landing":51}],"450/14/1":[1620,true,true,22,21,[null,null],{"crest":null,"landing":null},{"crest":50,"landing":51}],"450/15/0":[1540,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":41,"landing":42}],"450/15/1":[1540,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":41,"landing":42}],"450/16/0":[1602,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}],"450/16/1":[1602,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":23,"landing":24}],"300/10/0":[644,true,true,10,10,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],"300/10/1":[644,true,true,12,11,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],"300/11/0":[808,true,true,22,18,[null,null],{"crest":null,"landing":null},{"crest":23,"landing":24}],"300/11/1":[808,true,true,15,15,[null,null],{"crest":null,"landing":null},{"crest":17,"landing":18}],"300/12/0":[532,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":15,"landing":16}],"300/12/1":[532,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}],"300/13/0":[972,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":27,"landing":28}],"300/13/1":[972,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":26,"landing":27}],"300/14/0":[810,true,true,5,3,[null,null],{"crest":null,"landing":null},{"crest":25,"landing":26}],"300/14/1":[810,true,true,20,16,[null,null],{"crest":null,"landing":null},{"crest":28,"landing":29}],"300/15/0":[744,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":18,"landing":19}],"300/15/1":[744,true,true,0,0,[null,null],{"crest":null,"landing":null},{"crest":18,"landing":19}],"300/16/0":[833,true,true,15,15,[null,null],{"crest":null,"landing":null},{"crest":13,"landing":14}],"300/16/1":[833,true,true,1,1,[null,null],{"crest":null,"landing":null},{"crest":14,"landing":15}]};
const hash=b=>createHash("sha256").update(b).digest("hex");
const out=process.argv[3],manifest=JSON.parse(readFileSync(process.argv[4],"utf8"));
const n=Number(process.argv[5]),batch=Number(process.argv[6]), ids=Array.from({length:4},(_,i)=>batch+i);
assert.ok([300,450].includes(n)&&[1,5,9,13].includes(batch));
assert.equal(manifest.length,64);
const times=new Set([0,16,32,64,128,256,384,512,640]);
const sum=a=>a.reduce((s,v)=>s+v,0), sub=(a,b)=>a.map((v,i)=>v-b[i]);
const f=b=>b.reduce((v,x)=>v+x,0);
const rows=[],rejected=[];
function measure(n,g,b,layout,centers,band,evo,mirrored,pulse){
  const a=collect(n,g,layout,regions(n,g,layout),times), fixed=new Map();
  function observe(tick,board,...extra){
    a.observe(tick,board,...extra);
    if(!times.has(tick))return;
    let depth=0,center=0;
    // Same pre-swap coordinates in every arm. A mineral break cannot
    // relabel deep water into a shallower bin in this second measurement.
    for(const {x,top} of layout.columns){
      let moisture=0;
      for(let y=top+4;y<n-1;y++){
        const p=(x*n+y)*4;
        if(board[p]===22)moisture+=board[p+2];
      }
      depth+=moisture;if(centers.has(x))center+=moisture;
    }
    fixed.set(tick,[depth,center]);
  }
  const {out,before,lower}=retainedBalance(n,b,g,mirrored,true), parity=pulseBalance(g,mirrored,true);
  const input=hash(out);
  const z=assay(n,out,g,evo,pulse,{bands:band,observe,pulseParityAt:parity.at});
  assert.equal(hash(out),input);assert.equal(z.added,pulse?sum(parity.counts):0);
  assert.equal(a.rows.size,times.size);assert.equal(a.late.length,129);
  const snapshots=[...a.rows].map(([tick,q])=>{
    assert.equal(sum(q.ledger),z.startTotal+z.added);
    return {tick,board:q.ledger,lowerEngine:[q.stores[6][4]+q.stores[7][4],q.stores[6][5]+q.stores[7][5]],
      fixedDepth:fixed.get(tick),standing:q.standing,standingMouth:q.standingMouth};
  });
  return {input,before,lower,parity:parity.counts,initial:z.initial,first:z.first,band:z.crossingBand,
    digest:z.digestAtHorizon,added:z.added,startTotal:z.startTotal,snapshots,late:a.late};
}
function pair(ctrl,p){
  const {crest,landing}=p.band;
  const witness=crest!==null&&landing!==null&&crest<=landing+1&&ctrl.band.crest===null&&ctrl.band.landing===null;
  const sides=[ctrl.first.sideEdge,p.first.sideEdge],clean=sides.every(x=>x===null);
  const difference=ctrl.snapshots.map((c,i)=>{
    const a=p.snapshots[i], d=sub(a.board,c.board);assert.equal(sum(d),p.added);
    return {tick:c.tick,board:d,pairedFixedDeep:sub(a.fixedDepth,c.fixedDepth),
      pairedLowerEngine:sub(a.lowerEngine,c.lowerEngine),absoluteStanding:[c.standing,a.standing],
      pairedStanding:a.standing-c.standing,absoluteFixedDeep:[c.fixedDepth,a.fixedDepth]};
  });
  assert.equal(ctrl.startTotal,p.startTotal);assert.deepEqual(ctrl.initial,p.initial);
  const l=sub(p.late,ctrl.late),min=Math.min(...l), terminal=l.at(-1);
  const peak=Math.max(...l), lateMean=f(l)/l.length;
  return {crossing:witness&&clean,witness,clean,sides,min,terminal,peak,lateMean,
    sustained:witness&&clean&&min>0,difference};
}
for(const id of ids)for(const mirrored of [false,true]){
  const plan=manifest.find(m=>m.n===n&&m.id===id&&m.mirrored===mirrored);assert.ok(plan);
  if(plan.status!=="eligible"){
    rejected.push(plan);console.log("MAP02_SUBSOIL_FROZEN_EXCLUSION "+JSON.stringify(plan));continue;
  }
  const x=caseBoards(n,id,mirrored), {g,source,lower,budget}=x;
  assert.deepEqual(identity(x),plan);
  const survey=receiver(n,source,g),sites=new Set(lower.edits.map(e=>e.x)), sensors=bands(n,g,source);
  const evo=0x4d415000+id,arms=[];
  for(const [name,board] of [["capOnly",source],["capPlus",lower.candidate],["swapBack",lower.restore]]){
    const ctrl=measure(n,g,board,survey,sites,sensors,evo,mirrored,false),p=measure(n,g,board,survey,sites,sensors,evo,mirrored,true);
    assert.equal(ctrl.startTotal,budget.liquid+budget.soilWater);
    arms.push({name,ctrl,p,metrics:pair(ctrl,p)});
  }
  const [a,b,r]=arms;
  assert.deepEqual([r.ctrl,r.p,r.metrics],[a.ctrl,a.p,a.metrics],"reverse swap did not recover input and outcome");
  assert.deepEqual(b.ctrl.snapshots[0].fixedDepth,a.ctrl.snapshots[0].fixedDepth,"moved starting water across fixed depth");
  assert.deepEqual(b.ctrl.snapshots[0].standing,a.ctrl.snapshots[0].standing);
  for(const k of ["before","lower","parity","added","startTotal"])assert.deepEqual(b.p[k],a.p[k],k);
  const m=a.metrics;
  const pin=pins[[n,id,+mirrored].join("/")];
  assert.deepEqual([a.p.added,m.clean,m.crossing,m.terminal,m.min,m.sides,a.ctrl.band,a.p.band],pin);
  const brief=arms.map(x=>({name:x.name,input:x.ctrl.input,terminalHashes:[x.ctrl.digest,x.p.digest],
    engineSplit0:x.ctrl.snapshots[0].lowerEngine,firstEdge:x.metrics.sides,
    witness:x.metrics.witness,crossing:x.metrics.crossing,min:x.metrics.min,terminal:x.metrics.terminal,lateMean:x.metrics.lateMean,
    sustained:x.metrics.sustained,paired:x.metrics.difference.filter(y=>[0,128,256,512,640].includes(y.tick))}));
  const report={n,id,mirrored,direction:g.direction,columns:lower.edits.length,dose:a.p.added,brief,
    hadRegression:a.metrics.sustained&&!b.metrics.sustained,
    newSide:a.metrics.sides.map((t,j)=>t===null&&b.metrics.sides[j]!==null)};
  rows.push({...report,arms});
  console.log("MAP02_SUBSOIL_PAIR "+JSON.stringify(report));
}
assert.equal(rows.length+rejected.length,8);
writeFileSync(out,JSON.stringify({n,batch,rows,rejected})+"\n");
