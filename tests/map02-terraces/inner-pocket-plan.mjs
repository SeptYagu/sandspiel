import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { caseBoards } from "./subsurface-fixture.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
export const ids=[2,5,8,11,14];
const WATER=3,SOIL=22,STONE=13;
const hash=a=>createHash("sha256").update(a).digest("hex"),solid=s=>[SOIL,STONE,1].includes(s);
function swap(v,a,b){const u=v.slice();u.set(v.subarray(a,a+4),b);u.set(v.subarray(b,b+4),a);return u;}
export function plan(n,id,mirrored){
  const world=caseBoards(n,id,mirrored);
  assert.equal(world.lower.status,"eligible");
  const {g}=world, base=world.lower.candidate, d=g.direction, mouth=d===1?g.down.lo:g.down.hi;
  const at=(x,y)=>(x*n+y)*4;
  const surface=(board,x)=>{let y=0;while(y<n&&!solid(board[at(x,y)]))y++;assert.ok(y<n);return y;};
  function access(board,x,y){
    const queue=[[x,y,0]],seen=new Set([x*n+y]);
    for(let i=0;i<queue.length;i++){
      const [cx,cy,last]=queue[i];
      for(const [dx,dy] of [[-1,0],[1,0],[0,-1],[0,1]]){
        const xx=cx+dx,yy=cy+dy;
        if(xx<0||xx>=n||yy<0||yy>=n)continue;
        const p=at(xx,yy),kind=board[p];
        if(kind===WATER)return last+1;
        if(last<4&&kind===SOIL&&board[p+2]>0&&!seen.has(xx*n+yy)){
          seen.add(xx*n+yy);queue.push([xx,yy,last+1]);
        }
      }
    }
    return null;
  }
  function note(board,x){
    const y=surface(board,x),i=at(x,y),top=board[i],open=y>=2&&board[at(x,y-1)]===0&&board[at(x,y-2)]===0,
      four=y+3<n&&[0,1,2,3].every(k=>board[i+k*4]===SOIL),moist=top===SOIL&&board[i+1]>0&&board[i+2]>0;
    const path=moist?access(board,x,y):null;
    const reasons=[];
    if(top!==SOIL)reasons.push(top===STONE?"exposed-stone":"no-live-soil");
    if(!open)reasons.push("blocked-release-by-water-or-ground");
    if(!four)reasons.push("insufficient-live-profile");
    if(top===SOIL&&!moist)reasons.push("dry-or-unfertile");
    if(moist&&path===null)reasons.push("no-short-connected-moist-soil-path");
    return {x,y,top,open,four,moist,path,usable:open&&four&&moist&&path!==null,reasons,
      minBankToWaterline:y-g.down.line};
  }
  const candidates=[];
  for(let k=0;k<=Math.ceil(.04*n);k++){
    const x=mouth-k*d; // prior inner test, inclusive old basin margin
    if(x>=1&&x<n-1)candidates.push(note(base,x));
  }
  const x=mouth-d,y=surface(base,x),a=at(x,y),b=at(x,y+4),before=note(base,x);
  const reasons=[];
  if(base[a]!==STONE)reasons.push("last dry column not stone");
  if(y+4>=n-1||[1,2,3,4].some(k=>base[a+4*k]!==SOIL))reasons.push("four underlying soil cells absent");
  if(!before.open)reasons.push("release area not open");
  if(y!==g.down.line)reasons.push("no same-level water contact at collar");
  if(reasons.length)return {world,base,summary:{n,id,mirrored,direction:d,mouth,geometry:g,candidates,before,eligible:false,reasons}};
  const pocket=swap(base,a,b),reverse=swap(pocket,a,b);
  assert.deepEqual(reverse,base);
  assert.deepEqual(inspectTerraces(n,pocket),g,"static pool identities/spill geometry moved");
  const after=note(pocket,x);
  if(!after.usable)return {world,base,summary:{n,id,mirrored,direction:d,mouth,geometry:g,candidates,before,after,eligible:false,reasons:after.reasons}};
  // Whole cells, not just species labels. Only two positions may change.
  for(let i=0;i<base.length;i+=4)if(i!==a&&i!==b)
    for(let k=0;k<4;k++)assert.equal(pocket[i+k],base[i+k]);
  const site={side:d===1?"left":"right",x,bed:y,releaseY:y-2,rootY:y-1};
  return {world,base,pocket,reverse,summary:{n,id,mirrored,direction:d,mouth,geometry:g,candidates,before,after,eligible:true,
    site,sourceDigest:hash(base),candidateDigest:hash(pocket),reverseDigest:hash(reverse),
    swap:{a,b,soil:Array.from(base.subarray(b,b+4)),stone:Array.from(base.subarray(a,a+4))}}};
}
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
  const all=[];
  for(const n of [300,450])for(const id of ids){
    const l=plan(n,id,false).summary,r=plan(n,id,true).summary;
    assert.equal(l.eligible,r.eligible);
    if(l.eligible){
      assert.equal(l.site.x+r.site.x,n-1);assert.equal(l.site.bed,r.site.bed);
      assert.deepEqual(l.swap.soil,r.swap.soil);assert.deepEqual(l.swap.stone,r.swap.stone);
    }
    all.push(l,r);
  }
  assert.equal(all.length,20);
  const emit=all.map(x=>({n:x.n,id:x.id,mirrored:x.mirrored,d:x.direction,eligible:x.eligible,
    baselineInnerSites:x.candidates.filter(k=>k.usable).length,
    capStone:x.candidates.filter(z=>z.top===13).length,outOfOpen:x.candidates.filter(z=>!z.open).length,
    before:x.before,after:x.after,site:x.site,excludedReasons:x.reasons}));
  console.log("MAP02_INNER_STATIC "+JSON.stringify({cases:all.length,eligible:all.filter(r=>r.eligible).length,emit}));
  writeFileSync(process.argv[2],JSON.stringify(all)+"\n");
}
