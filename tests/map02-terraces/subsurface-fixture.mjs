// Static branch-only preregistration geometry, no simulation or ambient clock.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { terracedFixture } from "./terraced-fixture.mjs";
import { compactSaddle } from "./compact-saddle.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
const WATER=3,SOIL=22,STONE=13;
const hash=a=>createHash("sha256").update(a).digest("hex");
const mirror=(n,b)=>{
  const a=new Uint8Array(b.length);
  for(let x=0;x<n;x++)a.set(b.subarray(x*n*4,(x+1)*n*4),(n-1-x)*n*4);
  return a;
};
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
const sameColumn=(n,a,b)=>Math.floor(a/(n*4))===Math.floor(b/(n*4));
function swap(board,edits){
  const copy=board.slice();
  for(const {a,b} of edits){
    copy.set(board.subarray(a,a+4),b);
    copy.set(board.subarray(b,b+4),a);
  }
  return copy;
}
function reprofile(n,board,g){
  const edits=[],invalid=[];
  const {lo,hi,line}=g.down;
  for(let x=lo;x<=hi;x++){
    if(4*Math.abs(2*x-lo-hi)>hi-lo)continue; // center quarter; exactly reflection symmetric
    const idx=y=>(x*n+y)*4;
    let top=line;
    while(top<n-1&&board[idx(top)]===WATER)top++;
    const a=idx(top+4);
    if(top===line||top+4>=n-1||[0,1,2,3,4].some(k=>board[idx(top+k)]!==SOIL)){
      invalid.push({x,reason:"five consecutive initial soil cells unavailable"});continue;
    }
    let y=top+5;
    while(y<n-1&&board[idx(y)]===SOIL)y++;
    const b=idx(y);
    if(y>=n-1||board[b]!==STONE){invalid.push({x,reason:"no underlying stone in this column"});continue;}
    assert.ok(sameColumn(n,a,b));
    edits.push({x,top,a,b,atY:top+4,donorY:y});
  }
  if(invalid.length||edits.length===0)return {status:"ineligible",invalid,edits};
  const candidate=swap(board,edits),restore=swap(candidate,edits);
  assert.deepEqual(restore,board,"not an exact involution");
  assert.deepEqual(inspectTerraces(n,candidate),g,"MAP02 topography changed");
  const expected=new Set(edits.flatMap(e=>[e.a,e.b]));
  for(let i=0;i<board.length;i+=4)if(!expected.has(i))
    for(let k=0;k<4;k++)assert.equal(candidate[i+k],board[i+k],"unregistered cell edit");
  // Whole-cell permutations preserve minerals and water even when the
  // engine's consecutive-layer labels change underneath the interface.
  return {status:"eligible",edits,invalid,candidate,restore};
}
export function caseBoards(n,id,mirrored){
  const seed="rw2-baseline-"+String(id).padStart(2,"0");
  const {cells:frozen,budget}=compactSaddle(n,terracedFixture(n,seed),"thin-bedrock-thread");
  const initial=mirrored?mirror(n,frozen):frozen,g=inspectTerraces(n,initial);
  const {board:source}=upperLip(n,initial,g);
  const lower=reprofile(n,source,g);
  if(mirrored){
    const ref=caseBoards(n,id,false);
    assert.deepEqual(mirror(n,ref.source),source);
    assert.equal(ref.lower.status,lower.status);
    if(lower.status==="eligible")assert.deepEqual(mirror(n,ref.lower.candidate),lower.candidate);
  }
  return {n,id,mirrored,seed,budget,source,g,lower};
}
export function identity({n,id,mirrored,seed,budget,source,g,lower}){
  return {n,id,mirrored,seed,direction:g.direction,status:lower.status,source:hash(source),
    capPlus:lower.status==="eligible"?hash(lower.candidate):null,restore:lower.status==="eligible"?hash(lower.restore):null,
    geometry:g,budget,edits:lower.edits,invalid:lower.invalid};
}
if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
  const all=[];
  for(const n of [300,450])for(let id=1;id<=16;id++)for(const mirrored of [false,true]){
    // If an existing source fixture itself fails, retain it before outcomes.
    let b;
    try{b=caseBoards(n,id,mirrored);}catch(e){
      if(!(e instanceof assert.AssertionError)&&e.message!=="overlapping terrain knots")throw e;
      all.push({n,id,mirrored,status:"geometry-invalid",reason:e.message});continue;
    }
    all.push(identity(b));
  }
  assert.equal(all.length,64);
  console.log("MAP02_SUBSOIL_PLAN "+JSON.stringify({registered:all.length,
    eligible:all.filter(x=>x.status==="eligible").length,ineligible:all.filter(x=>x.status!=="eligible")}));
  writeFileSync(process.argv[2],JSON.stringify(all)+"\n");
}
