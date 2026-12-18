import assert from "node:assert/strict";
import { inspectTerraces } from "./inspect-terraces.mjs";

const EMPTY=0, WALL=1, WATER=3, STONE=13, SOIL=22;
export const variants = ["crest-cap", "thin-bedrock-thread"];
function stock(cells) {
  let liquid=0, soilWater=0, minerals=0, soil=0;
  for(let i=0;i<cells.length;i+=4) {
    if(cells[i]===WATER)liquid++;
    if(cells[i]===SOIL){soil++;soilWater+=cells[i+2];minerals+=cells[i+1];}
  }
  return {liquid,soilWater,minerals,soil};
}

// Same two pools and same spill elevation; only the dry internal divide
// changes. Soil itself and its conserved water/minerals are kept in their
// original columns below the local one-cell exposed stone surface.
export function compactSaddle(n,base,kind) {
  assert.ok(variants.includes(kind));
  const original=inspectTerraces(n,base), {up,down,direction,spillY}=original;
  const start=direction===1?up.hi+1:up.lo-1, end=direction===1?down.lo-1:down.hi+1;
  const span=Math.abs(end-start), at=(x,y)=>4*(x*n+y), cells=base.slice();
  const ascent=original.freeboard+1;
  const crestWidth=Math.max(2,Math.round(n*.005));
  const crestGround=spillY+1, last=ascent+crestWidth-1;
  assert.ok(last<span);
  const lerp=(a,b,p)=>Math.round(a+(b-a)*p);
  let stoneCells=0;
  for(let d=0;d<=span;d++) {
    const x=start+d*direction, originalSoil=[];
    const level=d<ascent?lerp(up.line,crestGround,d/ascent):
      d<=last?crestGround:lerp(crestGround,down.line,(d-last)/(span-last));
    const stoneTop=kind==="thin-bedrock-thread" || (d>=ascent-2&&d<=last+3);
    for(let y=0;y<n;y++) {
      const i=at(x,y), type=base[i];
      assert.ok(type!==WATER,"modified a wet basin column");
      if(type===SOIL)originalSoil.push(base.slice(i,i+4));
    }
    assert.ok(level>0&&level+Number(stoneTop)+originalSoil.length<n-1);
    cells.fill(0,at(x,0),at(x,n-1));
    const roof=level+Number(stoneTop);
    if(stoneTop){cells[at(x,level)]=STONE;stoneCells++;}
    for(let y=roof;y<n-1;y++) {
      const previous=originalSoil[y-roof];
      if(previous)cells.set(previous,at(x,y)); else cells[at(x,y)]=STONE;
    }
    assert.equal(cells[at(x,n-1)],WALL);
  }
  const g=inspectTerraces(n,cells);
  assert.equal(g.spillY,spillY);
  assert.equal(g.direction,direction);
  assert.deepEqual(g.up,up);
  assert.deepEqual(g.down,down);
  const budget=stock(cells);
  assert.deepEqual(budget,stock(base));
  assert.equal(g.crestX,start+last*direction);
  assert.ok(Math.abs(g.crestX-start)<Math.abs(original.crestX-start),"did not shorten the approach");
  assert.ok(stoneCells<=Math.ceil(.21*n),"excessive exposed liner");
  assert.equal(cells[at(g.crestX,spillY)],EMPTY);
  // Confirm the exact same pulse and receiving footprint are possible, and
  // no initial board change outside the dry corridor.
  for(let x=0;x<n;x++)if(x<Math.min(start,end)||x>Math.max(start,end)) {
    assert.deepEqual(cells.subarray(at(x,0),at(x+1,0)),base.subarray(at(x,0),at(x+1,0)));
  }
  return {cells,budget,projection:{span:span+1,stoneCells,crestWidth,originalApproach:Math.abs(original.crestX-start),
    compactApproach:Math.abs(g.crestX-start),sourceSideX:start}};
}
