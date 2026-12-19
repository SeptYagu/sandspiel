// Factorial reversal of terrain orientation and the initial lateral intent bit.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { pathToFileURL } from "node:url";
import { terracedFixture } from "./terraced-fixture.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
import { compactSaddle } from "./compact-saddle.mjs";
import { assay } from "./water-pulse.mjs";

const hash=a=>createHash("sha256").update(a).digest("hex");
export function mirror(n,bytes) {
  const out=new Uint8Array(bytes.length), stride=n*4;
  for(let x=0;x<n;x++)out.set(bytes.subarray(x*stride,(x+1)*stride),(n-x-1)*stride);
  return out;
}
function reverseIntent(bytes) {
  const ans=bytes.slice();
  for(let i=0;i<ans.length;i+=4)if(ans[i]===3) {
    assert.equal(ans[i+1],0,"unexpected non-default initial water intent");
    ans[i+1]^=1; // only initial ra parity; total water/material/temperature unchanged
  }
  return ans;
}
export function orientationProjection(n,g) {
  const pool=p=>({...p,lo:n-1-p.hi,hi:n-1-p.lo});
  return {...g,up:pool(g.up),down:pool(g.down),crestX:n-1-g.crestX,direction:-g.direction};
}
export function bands(n,g,board) {
  const make=(columns,yLow,yHigh)=>columns.flatMap(
    x=>Array.from({length:yHigh-yLow+1},(_,i)=>4*(x*n+yLow+i)).filter(i=>board[i]===0));
  const {crestX:c,direction:d,spillY:s}=g;
  // Exact two-column crest and two-column landing geometry. Width covers
  // one-cell diagonal and two-cell horizontal scoots without assuming
  // a water cell is ever recorded on the exact bottom row of the throat.
  const result={
    crest:make([c-d,c],s-3,s),
    landing:make([c+d,c+2*d],s-3,s+2)
  };
  assert.equal(result.crest.length,8);
  assert.ok(result.landing.length>=8);
  return result;
}
export const mirrorOffsets=(n,a)=>a.map(i=>4*n*(n-1-Math.floor(i/(4*n)))+i%(4*n));
export const trim=({history,bowlHistory,...a})=>a;
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
const rows=[];
for(const n of [300,450])for(const id of [1,7]) {
  const seed="rw2-baseline-"+String(id).padStart(2,"0"), evolutionSeed=0x4d415000+id;
  const {cells:frozen,budget,projection}=compactSaddle(n,terracedFixture(n,seed),"thin-bedrock-thread");
  const reference=inspectTerraces(n,frozen), refBands=bands(n,reference,frozen);
  for(const mirrored of [false,true]) {
    const exact=mirrored?mirror(n,frozen):frozen;
    const g=inspectTerraces(n,exact);
    const sensors=bands(n,g,exact);
    if(mirrored) {
      assert.deepEqual(mirror(n,exact),frozen);
      assert.deepEqual(g,orientationProjection(n,reference));
      for(const name of ["crest","landing"])assert.deepEqual(sensors[name],mirrorOffsets(n,refBands[name]));
    }
    for(const parity of [0,1]) {
      const board=parity?reverseIntent(exact):exact;
      assert.deepEqual(inspectTerraces(n,board),g);
      const initialDigest=hash(board);
      const opt={bands:sensors,pulseParity:parity};
      const control=assay(n,board,g,evolutionSeed,false,opt);
      const pulse=assay(n,board,g,evolutionSeed,true,opt);
      assert.equal(hash(board),initialDigest);
      assert.deepEqual(control.initial,pulse.initial);
      assert.equal(control.startTotal,budget.liquid+budget.soilWater);
      assert.equal(control.added,0);
      assert.equal(pulse.added,(g.up.hi-g.up.lo+1)*(g.freeboard+2));
      for(const a of [control,pulse])assert.ok(Object.values(a.crossingBand).every(t=>t!==0));
      const budgetOk=[...control.checkpoints,...pulse.checkpoints].every(x=>x.unaccounted===0);
      const {crest,landing}=pulse.crossingBand;
      // A one-tick aperture is allowed for traversal order. An earlier,
      // isolated pulse in the landing band is not credited as a crossing.
      const bandCross=budgetOk&&crest!==null&&landing!==null&&crest<=landing+1&&
        control.crossingBand.crest===null&&control.crossingBand.landing===null&&pulse.first.sideEdge===null;
      const delta=pulse.bowlHistory.map((p,i)=>p-control.bowlHistory[i]);
      const after=bandCross?Math.max(crest,landing):null;
      const afterCross=after===null?null:Math.max(...delta.slice(after));
      const atHorizon=delta.at(-1), finalPulse=atHorizon>0&&bandCross;
      const row={n,seed,evolutionSeed,mirrored,direction:g.direction,parity,aligned:g.direction===(parity===0?1:-1),
        dose:pulse.added,budget,projection,boardHash:initialDigest,
        sensors:{crest:sensors.crest.length,landing:sensors.landing.length},
        bandCross,budgetOk,lowerBasin:{afterCrossMax:afterCross,atHorizon,terminalPositive:finalPulse},
        control:trim(control),pulse:trim(pulse)};
      rows.push(row);
      console.log("MAP02_MIRROR "+JSON.stringify(row));
    }
  }
}
const count=(as)=>({pairs:as.length,cross:as.filter(x=>x.bandCross).length,
  terminal:as.filter(x=>x.lowerBasin.terminalPositive).length,
  horizonDelta:as.reduce((a,x)=>a+x.lowerBasin.atHorizon,0)});
const groups=Object.fromEntries([0,1].flatMap(parity=>[-1,1].map(direction=>
  [parity+"/"+direction,count(rows.filter(x=>x.parity===parity&&x.direction===direction))])));
console.log("MAP02_MIRROR_SUMMARY "+JSON.stringify({all:count(rows),budgetClean:rows.filter(x=>x.budgetOk).length,
  aligned:count(rows.filter(x=>x.aligned)), opposed:count(rows.filter(x=>!x.aligned)), byParityDirection:groups}));

}
