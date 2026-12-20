import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";
import {formatBackup,parseBackup} from "../../js/world-backup.mjs";

const S=Object.freeze({Empty:0,Wall:1,Water:3,Stone:13,Seed:19,Soil:22});
const variant="finite-fertile-starter-meadow-evidence-v1";
const hash=bytes=>createHash("sha256").update(bytes).digest("hex");
const originalIDs=Object.values(S);
function count(cells){
  const totals={liquid:0,soilWater:0,minerals:0,seeds:0,structureMinerals:0};
  for(let i=0;i<cells.length;i+=4) {
    const id=cells[i];
    assert.ok(originalIDs.includes(id));
    if(id===S.Water) totals.liquid++;
    if(id===S.Soil){
      assert.ok(cells[i+1]<=15&&cells[i+2]<=6);
      totals.minerals+=cells[i+1];totals.soilWater+=cells[i+2];
    }
    if(id===S.Seed) {
      assert.equal(cells[i+2],0,"v1 stock carries no enriched seed reserves");
      totals.seeds++;totals.structureMinerals++;
    }
  }
  return totals;
}
function capillaryShelves(v,n){
  const first=v.waterMask.indexOf(1),last=v.waterMask.lastIndexOf(1),width=Math.ceil(n*.06);
  const dry=x=>x>=0&&x<n&&!v.waterMask[x];
  const raw=v.cells;
  const baseAt=x=>x*n+v.height[x];
  const candidates=x=>{
    if(!dry(x))return null;
    const i=baseAt(x),y=v.height[x];
    if(y<1||y+6>=n||v.heat[i-1]<3||v.heat[i-1]>42||
      ![S.Empty,S.Seed].includes(raw[(i-1)*4]))return null;
    if(![0,1,2,3,4,5,6].every(k=>raw[4*(i+k)]===S.Soil&&v.heat[i+k]>0))return null;
    // Keep surface water unchanged. Establish the existing below->above
    // +2 capillary gradient without saturating, and leave row +2 damp
    // enough that row +1 will not gravity-drain in its first pass.
    const a=raw[4*i+2],one=a+2,two=one-1;
    if(a===0 || one>=6 || raw[4*(i+1)+2]>=one || raw[4*(i+2)+2]>two ||
      raw[4*i+1]>=15) return null;
    const needWater=[one-raw[4*(i+1)+2],two-raw[4*(i+2)+2]];
    const deep=i+5;
    // Debit two stock cells rather than emptying one dry v1 soil cell.
    if(raw[4*deep+2]<=needWater[0] || raw[4*(deep+1)+2]<=needWater[1] || raw[4*deep+1]<=1)return null;
    return {x,i,deep,needWater,seeded:raw[4*(i-1)]===S.Seed};
  };
  const cols=Array.from({length:n},(_,x)=>candidates(x));
  function choose(lo,hi,side) {
    const windows=[];
    for(let start=lo;start+width-1<=hi;start++) {
      const group=cols.slice(start,start+width);
      if(group.some(c=>!c))continue;
      if(group.some((c,k)=>k>0&&Math.abs(v.height[c.x]-v.height[group[k-1].x])>2))continue;
      const seeds=group.reduce((a,c)=>a+Number(c.seeded),0);
      if(!seeds)continue;
      const shoreGap=side==="left"?first-start-width:start-last-1;
      windows.push({start,end:start+width-1,seeds,shoreGap,group});
    }
    windows.sort((a,b)=>b.seeds-a.seeds||a.shoreGap-b.shoreGap||a.start-b.start);
    return windows[0]??null;
  }
  const rawCopy=raw.slice();
  if(first<=0||last>=n-1)return {cells:rawCopy,shelves:[],transfer:[],status:"no_v1_bounded_bank"};
  const left=choose(0,first-1,"left"),right=choose(last+1,n-1,"right");
  if(!left||!right || right.start-left.end<width) return {cells:rawCopy,shelves:[],transfer:[],status:"no_two_separated_seeded_shelves"};
  const shelves=[left,right].map(({start,end,seeds,shoreGap,group})=>({start,end,seeds,shoreGap,
    columns:group.map(c=>({x:c.x,surface:c.i,sources:[c.deep,c.deep+1]}))}));
  const transfer=[];
  for(const shell of [left,right])for(const c of shell.group) {
    const {i,deep,needWater}=c;
    const wa=needWater[0],wb=needWater[1];
    rawCopy[4*(i+1)+2]+=wa;
    rawCopy[4*(i+2)+2]+=wb;
    rawCopy[4*deep+2]-=wa;
    rawCopy[4*(deep+1)+2]-=wb;
    rawCopy[4*i+1]+=1;
    rawCopy[4*deep+1]-=1;
    transfer.push({x:c.x,layer:i,donor:deep,bufferDonor:deep+1,reserveWater:wa,bufferWater:wb,surfaceMineral:1});
  }
  return {cells:rawCopy,shelves,transfer,status:"two_shelves"};
}
function inspect(u,n,result){
  const original=u.cells,experiment=result.cells;
  assert.equal(original.length,experiment.length);
  assert.deepEqual(count(original),count(experiment));
  const expected=new Map();
  function credit(i,byte,amount){
    assert.ok(i>=0&&i<n*n&&original[4*i]===S.Soil);
    const address=4*i+byte;
    expected.set(address,(expected.get(address)??0)+amount);
  }
  for(const t of result.transfer){
    assert.equal(Math.floor(t.layer/n),t.x);
    assert.equal(t.donor,t.layer+5);
    credit(t.layer+1,2,t.reserveWater);credit(t.layer+2,2,t.bufferWater);
    assert.equal(t.bufferDonor,t.donor+1);
    credit(t.donor,2,-t.reserveWater);credit(t.bufferDonor,2,-t.bufferWater);
    credit(t.layer,1,t.surfaceMineral);credit(t.donor,1,-t.surfaceMineral);
    assert.equal(experiment[4*t.layer+2],original[4*t.layer+2]);
    assert.equal(experiment[4*(t.layer+1)+2]-experiment[4*t.layer+2],2);
    assert.ok(experiment[4*(t.layer+1)+2]<6 &&
      experiment[4*(t.layer+1)+2]-experiment[4*(t.layer+2)+2]===1);
  }
  for(let i=0;i<original.length;i++)assert.equal(experiment[i]-original[i],expected.get(i)??0,`unexplained initial byte ${i}`);
  if(result.shelves.length) {
    assert.equal(result.shelves.length,2);
    assert.ok(result.shelves[0].end<result.shelves[1].start);
    for(const s of result.shelves){ assert.ok(s.seeds>0);assert.equal(s.columns.length,Math.ceil(n*.06)); }
  } else assert.deepEqual(experiment,original);
}
function encodeHeat(heat) {
  const out=Buffer.alloc(heat.length*2);
  for(let i=0;i<heat.length;i++)out.writeInt16LE(heat[i],i*2);
  return out;
}
const [nText,seed,root]=process.argv.slice(2);
const n=Number(nText);
assert.ok([300,450].includes(n)&&/^(world02-closed-shelves-holdout|world02-fertile-fresh)-0[1-4]$/.test(seed)&&root);
assert.equal(VERSION,1);
const terrain=generateWorld(n,seed,"grassland",S);
const repeat=generateWorld(n,seed,"grassland",S);
assert.deepEqual(terrain,repeat);
const previousRedistribution=capillaryShelves(terrain,n);
const previousRepeat=capillaryShelves(repeat,n);
assert.deepEqual(previousRedistribution,previousRepeat);
inspect(terrain,n,previousRedistribution);
function finiteCredits(original,selected){
  // Same actual selected natural locations as the old redistribution,
  // but never start from its adjusted bytes and never debit a lower source.
  const cells=original.slice();
  const credits=[];
  const recorded=new Set();
  for(const shelf of selected.shelves) for(const {x,surface} of shelf.columns) {
    assert.ok(surface%n>0&&surface%n+2<n);
    for(let k=x*n;k<surface-1;k++)assert.equal(original[4*k],S.Empty,"genuinely exposed initial column");
    for(let depth=0;depth<3;depth++){
      const i=surface+depth,k=4*i;
      assert.equal(Math.floor(i/n),x);
      assert.equal(original[k],S.Soil);
      assert.equal(original[k+1],5);
      assert.equal(original[k+2],3);
      assert.ok(!recorded.has(i));recorded.add(i);
      cells[k+1]+=1;cells[k+2]+=2;
      assert.equal(cells[k+1],6);assert.equal(cells[k+2],5);
      credits.push({x,surface,depth,i,water:2,mineral:1});
    }
  }
  // Independent flat scan: only the two resource bytes at each listed cell.
  for(let i=0;i<original.length;i++){
    const delta=recorded.has(Math.floor(i/4))?[0,1,2,0][i%4]:0;
    assert.equal(cells[i]-original[i],delta);
  }
  return {cells,credits};
}
const result=finiteCredits(terrain.cells,previousRedistribution);
assert.deepEqual(result,finiteCredits(repeat.cells,previousRepeat));
const heat=encodeHeat(terrain.heat);
const levels=encodeHeat(terrain.height);
const totals=count(terrain.cells);
assert.equal(totals.liquid,terrain.ledger.liquid);
assert.equal(totals.soilWater,terrain.ledger.soilWater);
assert.equal(totals.minerals,terrain.ledger.minerals);
assert.equal(totals.seeds,terrain.ledger.seeds);
const paid=previousRedistribution.shelves.length>0;
const creditWater=result.credits.length*2,creditMineral=result.credits.length;
assert.equal(result.credits.length,paid ? 6*Math.ceil(n*.06):0);
assert.deepEqual(count(result.cells),{...totals,soilWater:totals.soilWater+creditWater,minerals:totals.minerals+creditMineral});
const common={size:n,seed,simulationSeed:terrain.terrain.simulationSeed,startTick:0,variant,
  geometry:hash(levels),heat:hash(heat),waterMask:hash(terrain.waterMask),
  pairBase:hash(terrain.cells),pairAdjusted:hash(result.cells),redistributedBytes:hash(previousRedistribution.cells),
  totals,status:previousRedistribution.status,shelves:previousRedistribution.shelves,
  credits:result.credits,creditWater,creditMineral};
// Envelope compatibility only: no change to actual current backup parser or game UI.
const payload={format:5,fixtureCells:Buffer.from(result.cells).toString("base64"),fixtureHeat:heat.toString("base64")};
const withOld=JSON.parse(formatBackup("Finite meadow compatibility envelope",payload,terrain.terrain));
const decodedOld=parseBackup(JSON.stringify(withOld));
assert.deepEqual(decodedOld.snapshot,payload);assert.deepEqual(decodedOld.terrain,terrain.terrain);
withOld.terrain={...terrain.terrain,version:2,variant};
const unknown=parseBackup(JSON.stringify(withOld));
assert.equal(unknown.terrain,null);assert.deepEqual(unknown.snapshot,payload);
mkdirSync(root,{recursive:true});
for(const [arm,cells] of Object.entries({v1:terrain.cells,fertile:result.cells})){
  const folder=join(root,arm);mkdirSync(folder,{recursive:true});
  writeFileSync(join(folder,"cells.bin"),cells);writeFileSync(join(folder,"heat.bin"),heat);
  writeFileSync(join(folder,"meta.json"),JSON.stringify({...common,arm,cells:hash(cells)}));
}
const compressed={...common,backupEnvelope:"legacy orientation; unknown recipe drops metadata only; no current UI integration"};
delete compressed.credits;
console.log("WORLD02_LAYOUT",JSON.stringify(compressed));
