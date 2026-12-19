import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { writeFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { plan as pocketPlan,ids } from "./inner-pocket-plan.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
export { ids };
const soil=22,stone=13,water=3;
const hash=a=>createHash("sha256").update(a).digest("hex");
function apply(board,edits){
  const a=board.slice();
  for(const {top,deep} of edits){a.set(board.subarray(deep,deep+4),top);a.set(board.subarray(top,top+4),deep);}
  return a;
}
export function plan(n,id,mirrored){
  const base=pocketPlan(n,id,mirrored), {world}=base;
  if(!base.summary.eligible)return {world,summary:{n,id,mirrored,eligible:false,reason:"prior pocket missing",prior:base.summary}};
  const original=base.pocket,g=world.g,{x:mouth,bed:sourceY}=base.summary.site,d=g.direction;
  const at=(x,y)=>(x*n+y)*4;
  const columns=[{x:mouth,y:sourceY,role:"existing single planted founder"}],edits=[],rejected=[];
  for(let k=1;k<=3;k++) {
    const x=mouth-k*d, role=k%2===1?"unplanted landing gap":"unplanted founder-compatible strip";
    if(x<1||x>=n-1){rejected.push({k,x,reason:"out of board"});continue}
    let y=0;
    while(y<n&&![soil,stone,1].includes(original[at(x,y)]))y++;
    const top=at(x,y),deep=at(x,y+4);
    if(y<2||y+4>=n-1||original[top]!==stone||[1,2,3,4].some(z=>original[top+4*z]!==soil)||
      original[at(x,y-1)]!==0||original[at(x,y-2)]!==0){
      rejected.push({k,x,y,reason:"literal opening or donor profile absent"});continue;
    }
    if(Math.abs(y-(columns.at(-1)?.y??sourceY))>1){
      rejected.push({k,x,y,reason:"adjacent height step is not shallow"});continue;
    }
    columns.push({x,y,role});
    edits.push({x,y,top,deep,soil:[...original.subarray(deep,deep+4)],stone:[...original.subarray(top,top+4)]});
  }
  if(rejected.length||columns.length!==4)return {world,original,summary:{n,id,mirrored,d,eligible:false,columns,rejected}};
  const candidate=apply(original,edits),restore=apply(candidate,edits);
  assert.deepEqual(restore,original,"not an exact reversal");
  assert.deepEqual(inspectTerraces(n,candidate),g,"both pond bodies and spill must remain identical");
  const area=new Set(edits.flatMap(e=>[e.top,e.deep]));
  for(let i=0;i<original.length;i+=4)if(!area.has(i))
    for(let k=0;k<4;k++)assert.equal(candidate[i+k],original[i+k],"unregistered edit");
  for(const [i,c] of columns.entries()){
    const q=at(c.x,c.y);
    assert.deepEqual([0,1,2,3].map(y=>candidate[q+y*4]),[soil,soil,soil,soil]);
    assert.equal(candidate[q-4],0);assert.equal(candidate[q-8],0);
    const route=[[c.x,c.y,0]], visited=new Set([c.x*n+c.y]);let steps=null;
    for(let k=0;k<route.length&&steps===null;k++){
      const [x,y,dist]=route[k];
      for(const [dx,dy] of [[-1,0],[1,0],[0,-1],[0,1]]){
        const xx=x+dx,yy=y+dy,j=at(xx,yy);
        if(xx<0||xx>=n||yy<0||yy>=n)continue;
        if(candidate[j]===water){steps=dist+1;break;}
        if(dist<7&&candidate[j]===soil&&candidate[j+2]>0&&!visited.has(xx*n+yy)){
          visited.add(xx*n+yy);route.push([xx,yy,dist+1]);
        }
      }
    }
    c.path=steps;c.moisture=candidate[q+2];c.fertility=candidate[q+1];
    if(steps===null||c.moisture===0||c.fertility===0||(i<=1&&steps>5))
      rejected.push({x:c.x,y:c.y,k:i,reason:"real established shore water path or reserves missing"});
  }
  if(rejected.length)return {world,original,summary:{n,id,mirrored,d,eligible:false,columns,rejected}};
  return {world,original,candidate,restore,summary:{n,id,mirrored,d,eligible:true,
    site:base.summary.site,columns,edits,original:hash(original),candidate:hash(candidate),restore:hash(restore)}};
}
if(process.argv[1]&&pathToFileURL(process.argv[1]).href===import.meta.url){
  const all=[];
  for(const n of [300,450])for(let id=1;id<=16;id++){
    const a=plan(n,id,false).summary,b=plan(n,id,true).summary;
    assert.equal(a.eligible,b.eligible);
    if(a.eligible){
      assert.deepEqual(a.columns.map(({x,...r})=>({x:n-1-x,...r})),b.columns);
      assert.deepEqual(a.edits.map(e=>[e.soil,e.stone]),b.edits.map(e=>[e.soil,e.stone]));
    }
    all.push(a,b);
  }
  console.log("MAP02_SHELF_STATIC "+JSON.stringify({eligible:all.filter(x=>x.eligible).length,
    total:all.length,selected:all.filter(x=>ids.includes(x.id)&&x.eligible).length,
    blocked:all.filter(x=>!x.eligible).map(r=>[r.n,r.id,r.mirrored,r.rejected??r.reason])}));
  writeFileSync(process.argv[2],JSON.stringify(all)+"\n");
}
