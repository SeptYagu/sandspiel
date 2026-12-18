import assert from "node:assert/strict";

// Independent of the generator and its terrain knots, size assumptions except
// byte layout, RNG, water labels and basin locations. Inspect final cells only.
const AIR=0,WALL=1,WATER=3,STONE=13,SOIL=22;
const substrate = m => m===SOIL || m===STONE || m===WALL;

export function inspectTerraces(n, cells) {
  assert.equal(cells.length,4*n*n);
  const m=q=>cells[4*q], cell=(x,y)=>m(x*n+y), visited=new Uint8Array(n*n), ponds=[];
  const q=new Int32Array(n*n);
  function neighbors(p, add) {
    const x=Math.floor(p/n), y=p%n;
    if(x>0)add(p-n); if(x+1<n)add(p+n);
    if(y>0)add(p-1); if(y+1<n)add(p+1);
  }
  for(let x=0;x<n;x++){
    let ground=false;
    for(let y=0;y<n;y++){
      const v=cell(x,y);
      assert.ok(v===AIR||v===WATER||substrate(v),"unrecognized or nonfinite source");
      if(ground)assert.ok(substrate(v),"void underneath substrate");
      ground ||= substrate(v);
    }
    assert.equal(cell(x,n-1),WALL,"missing basal boundary");
  }
  for(let p=0;p<n*n;p++){
    if(m(p)!==WATER||visited[p])continue;
    let head=0,end=1; q[0]=p; visited[p]=1;
    const tops=new Map(),bottoms=new Map();
    while(head<end){
      const t=q[head++],x=Math.floor(t/n),y=t%n;
      tops.set(x,Math.min(tops.get(x)??n,y)); bottoms.set(x,Math.max(bottoms.get(x)??-1,y));
      neighbors(t,next=>{if(!visited[next]&&m(next)===WATER){visited[next]=1;q[end++]=next;}});
    }
    const xs=[...tops.keys()].sort((a,b)=>a-b);
    const lo=xs[0],hi=xs.at(-1),line=tops.get(lo);
    let maxDepth=0,shallowLeft=0,shallowRight=0,count=0;
    assert.ok(lo>0&&hi<n-1&&line>0,"open pool perimeter");
    for(const x of xs){
      assert.equal(tops.get(x),line,"nonlevel surface");
      assert.equal(cell(x,line-1),AIR,"covered waterline");
      const bottom=bottoms.get(x);
      for(let y=line;y<=bottom;y++)assert.equal(cell(x,y),WATER,"unsupported/discontinuous water column");
      assert.ok(substrate(cell(x,bottom+1)),"water lacks finite support");
      const depth=bottom-line+1; count+=depth; maxDepth=Math.max(maxDepth,depth);
    }
    assert.equal(count,end); assert.equal(xs.length,hi-lo+1);
    assert.ok(substrate(cell(lo-1,line))&&substrate(cell(hi+1,line)),"pool not banked at rest");
    for(let x=lo;x<=hi&&bottoms.get(x)-line+1<=3;x++)shallowLeft++;
    for(let x=hi;x>=lo&&bottoms.get(x)-line+1<=3;x--)shallowRight++;
    const shelf=Math.max(shallowLeft,shallowRight);
    assert.ok(shelf>=Math.ceil(.02*n),"no continuous shallow shore");
    assert.ok(maxDepth>=4,"only a puddle");
    ponds.push({lo,hi,line,volume:end,shelf,maxDepth});
  }
  assert.equal(ponds.length,2,"expected exactly two components including tiny puddles");
  const [up,down]=ponds.sort((a,b)=>a.line-b.line);
  assert.ok(down.line-up.line>=Math.ceil(n*.02),"insufficient initial head");
  const sign=up.hi<down.lo?1:-1;
  assert.ok(sign===1||down.hi<up.lo,"overlapping spans");
  // Flood the walkable void >= cutoff (positive y is down). We never paint
  // water for a test. The last cutoff with a route is the actual spill height.
  function reachable(cutoff) {
    visited.fill(0);
    let head=0,end=1; const start=up.lo*n+up.line;
    q[0]=start; visited[start]=1;
    let lower=false, edge=false;
    while(head<end){
      const p=q[head++],x=Math.floor(p/n),y=p%n;
      if(x===0||x===n-1)edge=true;
      if(x>=down.lo&&x<=down.hi&&y>=down.line&&m(p)===WATER)lower=true;
      neighbors(p,next=>{if(!visited[next]&&next%n>=cutoff&&!substrate(m(next))){
        visited[next]=1;q[end++]=next;
      }});
    }
    return {lower,edge};
  }
  assert.deepEqual(reachable(up.line),{lower:false,edge:false},"upper pool already drains");
  assert.ok(reachable(0).lower,"lower pool inaccessible");
  let lo=0,hi=up.line;
  while(hi-lo>1){const mid=(lo+hi)>>1;if(reachable(mid).lower)lo=mid;else hi=mid;}
  const spillY=lo;
  assert.deepEqual(reachable(spillY+1),{lower:false,edge:false},"leaks before saddle");
  assert.deepEqual(reachable(spillY),{lower:true,edge:false},"edge opens before receiving basin");
  // Recover contact with an actual solid crest strictly within the dry divide.
  // Follow the deepest passable point in each successive column after crest,
  // never moving uphill, until the lower pond. A disconnected/ascending exit
  // cannot masquerade as a downstream route. No claim of dynamic liquid flow.
  const lip=sign===1?up.hi:up.lo, mouth=sign===1?down.lo:down.hi;
  const firstGround=x=>{let y=0;while(y<n&&!substrate(cell(x,y)))y++;return y;};
  let crestX=null;
  for(let x=lip+sign;x!==mouth;x+=sign){
    assert.ok(!substrate(cell(x,spillY)),"spill line obstructed");
    if(substrate(cell(x,spillY+1)))crestX=x;
  }
  assert.notEqual(crestX,null,"no physical spill saddle");
  let y=spillY;
  for(let x=crestX+sign;;x+=sign){
    assert.ok(!substrate(cell(x,y)),"downstream route would climb");
    y=Math.min(down.line,firstGround(x)-1);
    if(x===mouth){assert.equal(y,down.line);assert.equal(cell(x,y),WATER);break;}
  }
  return {up,down,spillY,crestX,head:down.line-up.line,
    freeboard:up.line-spillY,downstreamRun:Math.abs(mouth-crestX),direction:sign};
}
