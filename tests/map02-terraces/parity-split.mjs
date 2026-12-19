// Independent treatment of the already-retained source water and the pulse.
import { pathToFileURL } from "node:url";
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { terracedFixture } from "./terraced-fixture.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
import { compactSaddle } from "./compact-saddle.mjs";
import { assay } from "./water-pulse.mjs";
import { mirror,orientationProjection,bands,mirrorOffsets,trim } from "./mirror-crossover.mjs";

const hash=a=>createHash("sha256").update(a).digest("hex");
const pins={"300/01/0":["580dd159717119c374f4aa12dccc635ce76327b598efdfbbaf7c81e11f40c3a7","b8b5daefa2ef2bcac7a9dc6650cda85fc92b784e5f3f21d5ce4cc490f922db45",651,null,null,0],"300/01/1":["30f8d012bb2bc7e304391baa0d938feeab5d22b5aac9223a660c704dec991b68","2709e0164e3815d900191b79692139a639c063d557a93f144b2e1b639bd122ba",651,12,13,0],"300/07/0":["6edfb61655a2ee2c0dffb71e8edf2f0c36e5646f516a9c6110816c4afa829995","c0e5a23e3f28ad33aada4d6d3f6b65f59df4a23024f664c01d6ab7d4f3e0591d",648,17,18,13],"300/07/1":["f55c391336900d6e7d15ec81caf681dee372dfc3afe3fb57754f640d91a56fcb","5450339c8f02cb2bb1a81518aa0a8fae4456fa479f0ba6188ead038d0042b969",648,null,null,-4],"450/01/0":["88bd185537634d723c7722d112751aae985c3288118d693e2c57d01dbab1432e","fee3cb573b4e07e72ab092e2816bfeebe23c69412b2c238f707b9352c49c987d",1278,null,null,0],"450/01/1":["a738cbe0e7b86e791eea067f9cec51cb1d3da825aa9df4062a60843388f0bc8f","6ba958d008d2d87c2678e1008c71e1a9a67a086cd01f5f09a05735759cc6d741",1278,24,25,0],"450/07/0":["12cc0397e9b4a22a33e78f884ad47bcf4d49113d8ce01e5c8b4ab41d0fd87c09","5d3c16867b849d4da559dd3e400f46216d10cc2cfb4a238cc492cdaef38b2365",1230,25,26,-1],"450/07/1":["2d45486addc1a017cf5e4860617b7c4f94a9bef89ee48719d287e89762d34f1f","308d72de7c278109036ad599215ad6cd23eec0fdfdc0b5445adff3d89c28face",1230,null,null,-2]};

export function retainedBalance(n,base,g,mirrored,active) {
  const out=base.slice(), before=[0,0], lower=[0,0];
  let i=0;
  for(let k=0;k<=g.up.hi-g.up.lo;k++){
    const x=mirrored?g.up.hi-k:g.up.lo+k, offset=x*n*4, col=[];
    for(let y=g.up.line;y<n;y++)if(base[offset+y*4]===3)col.push(offset+y*4);
    assert.ok(col.length);
    if(k&1)col.reverse(); // serpentine in canonical orientation, not global state
    for(const p of col){
      assert.equal(base[p+1],0);
      const bit=active?((i&1)^Number(mirrored)):0;
      out[p+1]=bit;before[bit]++;i++;
    }
  }
  for(let x=g.down.lo;x<=g.down.hi;x++)for(let y=g.down.line;y<n;y++){
    const p=(x*n+y)*4;
    if(base[p]===3){assert.equal(out[p+1],0);lower[out[p+1]&1]++;}
  }
  assert.equal(i,g.up.volume);assert.deepEqual(lower,[g.down.volume,0]);
  if(active)assert.ok(Math.abs(before[0]-before[1])<=1);
  else assert.deepEqual(out,base);
  return {out,before,lower};
}
export function pulseBalance(g,mirrored,active) {
  const depth=g.freeboard+2, top=g.spillY-2;
  const at=(x,y)=>{
    if(!active)return 0;
    const col=mirrored?g.up.hi-x:x-g.up.lo;
    const y0=y-top;
    assert.ok(col>=0&&col<=g.up.hi-g.up.lo&&y0>=0&&y0<depth);
    const serp=(col&1)?depth-1-y0:y0;
    return ((col*depth+serp)&1)^Number(mirrored);
  };
  const counts=[0,0];
  for(let x=g.up.lo;x<=g.up.hi;x++)for(let y=top;y<g.up.line;y++)counts[at(x,y)]++;
  if(active)assert.ok(Math.abs(counts[0]-counts[1])<=1);
  else assert.equal(counts[1],0);
  return {at,counts};
}
function assertMirrorBalance(n,start,ref,active,right,plan,after){
  if(!active)return;
  // In a physical mirror, direction vectors reverse alongside positions.
  for(let x=ref.up.lo;x<=ref.up.hi;x++)for(let y=ref.up.line;y<n;y++){
    const a=4*(x*n+y),b=4*((n-1-x)*n+y);
    if(start[a]===3)assert.equal(start[a+1]^1,right[b+1]);
  }
  for(let x=ref.up.lo;x<=ref.up.hi;x++)for(let y=ref.spillY-2;y<ref.up.line;y++)
    assert.equal(plan.at(x,y)^1,after.at(n-1-x,y));
}

if(process.argv[1] && import.meta.url===pathToFileURL(process.argv[1]).href){
const rows=[];
for(const n of [300,450])for(const id of [1,7]){
  const seed="rw2-baseline-"+String(id).padStart(2,"0"), evolutionSeed=0x4d415000+id;
  const {cells:frozen,budget,projection}=compactSaddle(n,terracedFixture(n,seed),"thin-bedrock-thread");
  const g0=inspectTerraces(n,frozen), windows=bands(n,g0,frozen);
  for(const mirrored of [false,true]){
    const exact=mirrored?mirror(n,frozen):frozen;
    const g=inspectTerraces(n,exact), bw=bands(n,g,exact);
    if(mirrored){
      assert.deepEqual(mirror(n,exact),frozen);
      assert.deepEqual(g,orientationProjection(n,g0));
      for(const name of ["crest","landing"])assert.deepEqual(bw[name],mirrorOffsets(n,windows[name]));
      assertMirrorBalance(n,retainedBalance(n,frozen,g0,false,true).out,g0,true,
        retainedBalance(n,exact,g,true,true).out,pulseBalance(g0,false,true),pulseBalance(g,true,true));
    }
    for(const retained of [false,true]){
      const {out,before,lower}=retainedBalance(n,exact,g,mirrored,retained);
      assert.deepEqual(inspectTerraces(n,out),g);
      const initialDigest=hash(out);
      const options={bands:bw};
      // Exactly one no-pulse per orientation / retained parity. Both pulse
      // comparisons reference this same zero-dose reading, never another run.
      const control=assay(n,out,g,evolutionSeed,false,options);
      assert.equal(control.startTotal,budget.liquid+budget.soilWater);assert.equal(control.added,0);
      for(const injected of [false,true]){
        const {at,counts}=pulseBalance(g,mirrored,injected);
        const pulse=assay(n,out,g,evolutionSeed,true,{...options,pulseParityAt:at});
        assert.equal(hash(out),initialDigest);
        assert.equal(pulse.added,counts[0]+counts[1]);
        assert.deepEqual(pulse.initial,control.initial);
        for(const a of [control,pulse])assert.ok(Object.values(a.crossingBand).every(t=>t!==0));
        const budgetOk=[...control.checkpoints,...pulse.checkpoints].every(x=>x.unaccounted===0);
        const {crest,landing}=pulse.crossingBand;
        const bandCross=budgetOk&&crest!==null&&landing!==null&&crest<=landing+1&&
          control.crossingBand.crest===null&&control.crossingBand.landing===null&&pulse.first.sideEdge===null;
        const delta=pulse.bowlHistory.map((p,i)=>p-control.bowlHistory[i]);
        const after=bandCross?Math.max(crest,landing):null;
        const maxAll=Math.max(...delta);
        const afterCrossMax=after===null?null:Math.max(...delta.slice(after));
        const atHorizon=delta.at(-1), terminalPositive=atHorizon>0&&bandCross;
        if(!retained&&!injected)assert.deepEqual([control.digestAtHorizon,pulse.digestAtHorizon,pulse.added,crest,landing,atHorizon],
          pins[[n,String(id).padStart(2,"0"),Number(mirrored)].join("/")],"even/even baseline not byte-identical");
        const row={n,seed,evolutionSeed,mirrored,direction:g.direction,
          retained:retained?"balanced":"even",injected:injected?"balanced":"even",
          upperInitialParity:before,lowerInitialParity:lower,addedParity:counts,dose:pulse.added,budget,projection,boardHash:initialDigest,
          budgetOk,bandCross,lowerBasin:{maxAll,afterCrossMax,atHorizon,terminalPositive},
          control:trim(control),pulse:trim(pulse)};
        rows.push(row);
        console.log("MAP02_SPLIT "+JSON.stringify(row));
      }
    }
  }
}
const stat=as=>({pairs:as.length,cross:as.filter(a=>a.bandCross).length,
  terminal:as.filter(a=>a.lowerBasin.terminalPositive).length,horizonDelta:as.reduce((a,x)=>a+x.lowerBasin.atHorizon,0)});
const groups={};
for(const a of ["even","balanced"])for(const b of ["even","balanced"]){
  const rs=rows.filter(x=>x.retained===a&&x.injected===b);
  groups[a+"/"+b]={all:stat(rs),left:stat(rs.filter(x=>x.direction===-1)),right:stat(rs.filter(x=>x.direction===1))};
}
console.log("MAP02_SPLIT_SUMMARY "+JSON.stringify({budgetClean:rows.filter(x=>x.budgetOk).length,groups}));

}
