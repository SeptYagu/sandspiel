// Observation only: report reconstructed phase neighborhoods, not particle IDs.
import assert from "node:assert/strict";
const AIR=0,WALL=1,WATER=3,ICE=9,STONE=13,STEAM=20,CLOUD=21,SOIL=22;
const phases=new Set([WATER,ICE,STEAM,CLOUD]);
const ground=t=>[WALL,STONE,SOIL].includes(t);
const sum=a=>a.reduce((t,v)=>t+v,0);
export function edgeBowlTrace(n,pristine,g,layout) {
  const offsets=(x,y)=>4*(x*n+y), surface=Array.from({length:n},(_,x)=>{
    let y=0;while(y<n&&!ground(pristine[offsets(x,y)]))y++;
    assert.ok(y<n);return y;
  });
  const phaseEvents=[], recent=[], perTick=[], first={left:null,right:null};
  const supportedColumns=layout.columns;
  const width=8;
  const edgeFor=(x)=>x<width?"left":"right";
  const atEdge=x=>x===0||x===n-1;
  const xEdge=[...Array.from({length:width},(_,i)=>i),...Array.from({length:width},(_,i)=>n-width+i)];
  function observe(tick,board){
    const shell={tick,left:[],right:[]};
    for(const x of xEdge)for(let y=0;y<n;y++){
      const i=offsets(x,y),k=board[i];
      if(phases.has(k))shell[edgeFor(x)].push([x,y,k,board[i+1],board[i+2],board[i+3]]);
    }
    for(const name of ["left","right"]){
      if(first[name]!==null)continue;
      const x0=name==="left"?0:n-1;
      const target=shell[name].filter(([x,,k])=>x===x0&&k===WATER);
      if(target.length){
        first[name]={tick,target,prior:[...recent.map(s=>({tick:s.tick,cells:s[name]})),{tick,cells:shell[name]}]};
      }
    }
    for(const name of ["left","right"]){
      if(first[name]!==null&&tick>first[name].tick&&tick<=first[name].tick+6)
        phaseEvents.push({side:name,tick,cells:shell[name]});
    }
    recent.push(shell);if(recent.length>8)recent.shift();
    let bowl=0,mouth=0,belowLine=0,aboveLine=0;
    const strip=[],lowerSoil=[0,0];
    for(const {x,top,p,near} of supportedColumns) {
      let q=0, count=0,depth=0;
      if(ground(board[p]))for(let y=top-1;y>=g.down.line&&board[offsets(x,y)]===WATER;y--)q++;
      bowl+=q;if(near)mouth+=q;
      for(let y=g.down.line;y<top;y++)count+=Number(board[offsets(x,y)]===WATER);
      belowLine+=count;
      // In this terrain, everything above the initial waterline in the
      // lower pool's columns is distinct from bed-supported standing.
      for(let y=0;y<g.down.line;y++)aboveLine+=Number(board[offsets(x,y)]===WATER);
      let countS=0,countD=0;
      for(let y=top;y<n-1;y++){
        const i=offsets(x,y);
        if(board[i]!==SOIL){depth=0;continue;}
        if(++depth<=4)countS+=board[i+2];else countD+=board[i+2];
      }
      lowerSoil[0]+=countS;lowerSoil[1]+=countD;
      strip.push([x,q,count,countS,countD]);
    }
    const initialSample=[0,64,128,256,384,416,479,480,481,496,512,528,544,560,576,592,608,624,640].includes(tick);
    perTick.push({tick,bowl,mouth,belowLine,aboveLine,lowerSoil,...(initialSample?{strip}:{})});
  }
  function result(reported) {
    const times=Object.values(first).filter(x=>x!==null).map(x=>x.tick);
    assert.equal(times.length?Math.min(...times):null,reported);
    return {boundary:first,phaseEvents,perTick,geometry:{spillY:g.spillY,crestX:g.crestX,direction:g.direction,
      leftBank:surface[0],rightBank:surface[n-1],upper:g.up,lower:g.down,
      surface}};
  }
  return {observe,result};
}
export function summarizeTrace(control,pulse){
  const table=control.perTick.map((a,i)=>{
    const b=pulse.perTick[i];
    return {tick:a.tick,c:a.bowl,p:b.bowl,delta:b.bowl-a.bowl,soil:a.lowerSoil.map((v,k)=>b.lowerSoil[k]-v),
      below:b.belowLine-a.belowLine,above:b.aboveLine-a.aboveLine,mouth:b.mouth-a.mouth};
  });
  const late=table.filter(({tick})=>tick>=512),m=Math.min(...late.map(v=>v.delta));
  const firstMin=late.find(x=>x.delta===m);
  const checkpoints=[64,128,256,384,416,479,480,481,496,512,544,576,608,640];
  return {firstMin,checkpoints:table.filter(x=>checkpoints.includes(x.tick))};
}
