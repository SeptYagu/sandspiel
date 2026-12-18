import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { terracedFixture } from "./terraced-fixture.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";

// Registered development seeds only. Holdout stays closed for the next phase.
for(const size of [300,450]){
  const signatures=new Set(),shapes=new Set(),directions=new Set(), rows=[];
  for(let i=1;i<=16;i++){
    const seed="rw2-baseline-"+String(i).padStart(2,"0");
    const cells=terracedFixture(size,seed), scan=inspectTerraces(size,cells);
    assert.deepEqual(cells,terracedFixture(size,seed),"nonreproducible stored state");
    const fingerprint=createHash("sha256").update(cells).digest("hex");
    signatures.add(fingerprint);
    const {up,down,head,freeboard,direction,downstreamRun,crestX}=scan;
    // Quantities insensitive to a pure shift or mirror, not just hashed noise.
    shapes.add([up.hi-up.lo,down.hi-down.lo,up.maxDepth,down.maxDepth,head].join("/"));
    directions.add(direction);
    rows.push({size,seed,upperVolume:up.volume,lowerVolume:down.volume,head,freeboard,
      upperShallow:up.shelf,lowerShallow:down.shelf,downstreamRun,direction,fingerprint});
    if(i===1){
      const cut = cells.slice(), lip=direction===1?up.lo-1:up.hi+1;
      // Open an escape notch toward the exterior; keep the old top waterline
      // and the original wet cells intact. It must fail in the spill search.
      for(let x=lip;x>=0&&x<size;x-=direction)for(let y=0;y<up.line;y++){
        const p=4*(x*size+y);cut.fill(0,p,p+4);
      }
      assert.throws(()=>inspectTerraces(size,cut),/leaks before saddle|edge opens/);
      const unsupported=cells.slice(); const x=(down.lo+down.hi)>>1;
      let y=down.line; while(unsupported[4*(x*size+y)]===3)y++;
      const p=4*(x*size+y); unsupported.fill(0,p,p+4);
      assert.throws(()=>inspectTerraces(size,unsupported),/finite support/);
      const dam=cells.slice(),z=4*(crestX*size+scan.spillY);
      dam[z]=13; // one cell perched on crest moves effective sill one row up
      const raised=inspectTerraces(size,dam);
      assert.equal(raised.spillY,scan.spillY-1,"inspector ignored physical sill");
    }
  }
  assert.equal(signatures.size,16);
  assert.equal(shapes.size,16,"variation consists only of translation/orientation");
  assert.equal(directions.size,2);
  console.log(JSON.stringify({kind:"development-static-only",size,rows}));
}
