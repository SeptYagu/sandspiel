import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { caseBoards,identity } from "./subsurface-fixture.mjs";
const soil=22,water=3;
export const ids=[2,5,8,11,14];
const sha=x=>createHash("sha256").update(x).digest("hex");
export function plan(n,id,mirrored){
  const b=caseBoards(n,id,mirrored),{g,lower,source}=b;
  assert.equal(lower.status,"eligible");
  const at=(x,y)=>(x*n+y)*4, margin=Math.ceil(.04*n);
  const keys=[[g.down.lo,1],[g.down.hi,-1]];
  function route(board,x,y){
    const queue=[[x,y,0]],seen=new Set([x*n+y]);
    for(let i=0;i<queue.length;i++){
      const [cx,cy,d]=queue[i];
      for(const [dx,dy] of [[0,-1],[0,1],[-1,0],[1,0]]){
        const xx=cx+dx,yy=cy+dy;
        if(xx<0||xx>=n||yy<0||yy>=n)continue;
        const k=at(xx,yy),v=board[k];
        if(v===water)return d+1;
        if(d<4&&v===soil&&board[k+2]>0&&!seen.has(xx*n+yy)){
          seen.add(xx*n+yy);queue.push([xx,yy,d+1]);
        }
      }
    }
    return null;
  }
  const sites=keys.map(([edge,inward],i)=>{
    const side=i===0?"left":"right";
    for(let distance=0;distance<=margin;distance++){
      const x=edge-distance*inward;
      if(x<1||x>=n-1)continue;
      const boards=[source,lower.candidate], tops=boards.map(a=>{
        let y=0;while(y<n&&![soil,13,1].includes(a[at(x,y)]))y++;
        return y;
      });
      const y=tops[0];assert.equal(y,tops[1]);
      if(y<2||y+3>=n||boards.some(a=>a[at(x,y-1)]!==0||a[at(x,y-2)]!==0||
        [0,1,2,3].some(k=>a[at(x,y+k)]!==soil)||a[at(x,y)+1]===0||a[at(x,y)+2]===0))continue;
      const paths=boards.map(a=>route(a,x,y));
      if(paths.some(v=>v===null))continue;
      return {side,x,bed:y,rootY:y-1,releaseY:y-2,paths,inward,distance,
        moisture:source[at(x,y)+2],fertility:source[at(x,y)+1]};
    }
    return {side,status:"ineligible-no-shared-warm-moist-soil-path",edge};
  });
  return {b,summary:{n,id,mirrored,geometry:identity(b),sites,cap:sha(source),subsoil:sha(lower.candidate)}};
}
if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
  const all=[];
  for(const n of [300,450])for(const id of ids){
    const a=plan(n,id,false).summary,z=plan(n,id,true).summary;
    for(const i of [0,1]){
      const left=a.sites[i],mirror=z.sites[1-i];
      if(left.x===undefined)assert.equal(mirror.x,undefined);
      else{
        assert.equal(mirror.x,n-1-left.x);assert.equal(mirror.bed,left.bed);
        assert.deepEqual(mirror.paths,left.paths);
      }
    }
    all.push(a,z);
  }
  assert.equal(all.length,20);
  console.log("MAP02_SHORE_PLAN "+JSON.stringify({cases:all.length,
    sites:all.flatMap(x=>x.sites).filter(z=>z.x!==undefined).length,exclusions:all.flatMap(x=>x.sites.filter(z=>z.x===undefined).map(z=>[x.n,x.id,x.mirrored,z]))}));
  writeFileSync(process.argv[2],JSON.stringify(all)+"\n");
}
