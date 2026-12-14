import assert from "node:assert/strict";
import {shapeCells} from "../js/stroke-shape.mjs";

const plan=(kind,a,b,width=450,height=450)=>shapeCells(kind,{x:a[0],y:a[1]},{x:b[0],y:b[1]},width,height);
const identical=(kind,a,b)=>assert.deepEqual(plan(kind,a,b),plan(kind,b,a));
const unique=points=>assert.equal(new Set(points.map(x=>x.join(","))).size,points.length);

for(const from of [[5,12],[6,1],[1,9],[17,12],[10,10]]){
  for(const to of [[5,12],[6,1],[1,9],[17,12],[10,10]]){
    identical("line",from,to);
    const line=plan("line",from,to);
    assert.equal(line.length,1+Math.max(Math.abs(from[0]-to[0]),Math.abs(from[1]-to[1])));
    assert(line.some(([x,y])=>x===from[0] && y===from[1]));
    assert(line.some(([x,y])=>x===to[0] && y===to[1]));
    unique(line);
    for(let i=1;i<line.length;i++)
      assert(Math.max(...line[i].map((v,j)=>Math.abs(v-line[i-1][j])))===1);
  }
}
assert.deepEqual(plan("line",[5.01,12.99],[5.99,12.01]),[[5,12]]);
assert.deepEqual(plan("line",[0,449],[449,0]).at(-1),[449,0]);
assert.equal(plan("rectangle",[2,3],[6,7]).length,16);
assert(!plan("rectangle",[2,3],[6,7]).some(([x,y])=>x>2&&x<6&&y>3&&y<7));
identical("rectangle",[6,3],[2,7]);
for(const end of [[6,8],[2,3],[2,8],[6,3]]){
  const box=plan("rectangle",[2,3],end);
  unique(box);
}
assert.equal(plan("rectangle",[0,0],[449,449]).length,1796);
for(const p of [[-0.1,0],[0,-0.1],[450,0],[0,450],[NaN,10],[Infinity,0]]){
  assert.deepEqual(plan("line",p,[1,1]),[]);
  assert.deepEqual(plan("rectangle",[1,1],p),[]);
}
assert.deepEqual(plan("freehand",[0,0],[200,200]),[]);
console.log("Shape grid plans are bounded, deterministic and duplicate-free");
