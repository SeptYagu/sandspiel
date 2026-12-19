// Read-only origin classification. A certificate is local, conservative
// ancestry evidence: it never changes the original side-edge check.
import assert from "node:assert/strict";
const WATER=3,CLOUD=21,SOIL=22,ORGANIC=23,ICE=9,STEAM=20;
const width=9, inner=7;
const nearGround=(p,idx)=>p[idx]===SOIL||p[idx]===ORGANIC||p[idx]===ICE;
export function edgeOriginAudit(n,pristine,g,{forensic=false}={}){
  const region=[[0,width],[n-width,n]];
  const outerSize=width*n*4;
  let previous=region.map(()=>new Uint8Array(outerSize));
  let current=region.map(()=>new Uint8Array(outerSize));
  let tags=region.map(()=>new Map());
  const bank=x=>{
    for(let y=0;y<n;y++)if([1,SOIL,13].includes(pristine[4*(x*n+y)]))return y;
    throw Error("missing outer ground");
  };
  const banks=[bank(0),bank(n-1)];
  const records=[];
  const ns=n*n;
  const seen=new Uint32Array(ns),queue=new Int32Array(ns), parent=new Int32Array(ns);
  let stamp=0;
  function liquidPath(b,start){
    let head=0,tail=1;
    seen[start]=++stamp;queue[0]=start;parent[start]=-1;
    function push(i,from){
      if(seen[i]!==stamp&&b[i*4]===WATER){seen[i]=stamp;parent[i]=from;queue[tail++]=i;}
    }
    while(head<tail){
      const i=queue[head++],x=Math.floor(i/n),y=i%n;
      if(pristine[i*4]===WATER){
        const route=[];
        for(let j=i;j!==-1;j=parent[j])route.push([Math.floor(j/n),j%n]);
        return {x,y,route:route.reverse()};
      }
      if(x>0)push(i-n,i);
      if(x+1<n)push(i+n,i);
      if(y>0)push(i-1,i);
      if(y+1<n)push(i+1,i);
    }
    return null;
  }
  function observe(tick,b){
    const contacts=[];
    for(const [side,[lo,hi]] of region.entries()){
      const p=previous[side],out=current[side];
      out.set(b.subarray(lo*n*4,hi*n*4));
      const active=new Map();
      const first=side===0?0:width-inner,last=side===0?inner:width;
      const edge=side===0?0:width-1;
      for(let x=first;x<last;x++)for(let y=0;y<n;y++){
        const i=x*n+y;
        if(out[i*4]!==WATER)continue;
        const nearbyLiquid=[],phaseCompetitors=[];
        let soilCouldRelease=false;
        for(let dx=-2;dx<=2;dx++)for(let dy=-2;dy<=2;dy++){
          const xx=x+dx,yy=y+dy;
          if(xx<0||xx>=width||yy<0||yy>=n)continue;
          // Include more neighbors than the frozen engine can move in one tick,
          // so this rule prefers an unresolved result over forced identity.
          const j=xx*n+yy,k=p[j*4];
          if(k===WATER)nearbyLiquid.push(j);
          if((k===CLOUD||k===STEAM||k===ICE)&&j!==i)phaseCompetitors.push(j);
          if(nearGround(p,j*4))soilCouldRelease=true;
        }
        let proof=null;
        if(tick>0&&!soilCouldRelease&&phaseCompetitors.length===0){
          if(p[i*4]===CLOUD&&nearbyLiquid.length===0&&
             p[i*4+1]===out[i*4+1]&&p[i*4+3]===out[i*4+3]&&out[i*4+2]===0) {
            proof={tick,x:lo+x,y,from:[...p.slice(i*4,i*4+4)],to:[...out.slice(i*4,i*4+4)],steps:0};
          } else if(p[i*4]!==CLOUD&&p[i*4]!==STEAM&&p[i*4]!==ICE&&nearbyLiquid.length===1){
            const inherited=tags[side].get(nearbyLiquid[0]);
            if(inherited)proof={...inherited,steps:inherited.steps+1,fromPosition:[lo+Math.floor(nearbyLiquid[0]/n),nearbyLiquid[0]%n]};
          }
        }
        if(proof)active.set(i,proof);
        if(x!==edge)continue;
        const pos=(lo+x)*n+y,connected=liquidPath(b,pos);
        const contact={side:side===0?"left":"right",x:lo+x,y,bankY:banks[side],spillY:g.spillY,
          kind:connected?"pond-connected":proof?"atmospheric":"unresolved",proof,connected,
          previousHere:[...p.slice(i*4,i*4+4)],now:[...out.slice(i*4,i*4+4)],
          candidates:{liquid:nearbyLiquid.length,otherPhase:phaseCompetitors.length,mayRelease:soilCouldRelease}};
        if(forensic&&contact.kind==="unresolved"){
          // Evidence only. Do not feed a diagnostic inference back to tags,
          // original unresolved labels, edge eligibility, or the simulation.
          const rows=[];
          for(let xx=Math.max(0,x-3);xx<=Math.min(width-1,x+3);xx++)for(let yy=Math.max(0,y-3);yy<=Math.min(n-1,y+3);yy++){
            const q=(xx*n+yy)*4;
            rows.push({x:lo+xx,y:yy,before:[...p.slice(q,q+4)],after:[...out.slice(q,q+4)]});
          }
          const immediate=rows.find(z=>z.x===lo+x&&z.y===y-1), fromAbove=immediate?.before[0]===WATER;
          const switchedVacancy=fromAbove&&immediate.after[0]===0;
          const soilOrClimate=tick%8===0,thermal=tick%2===0;
          const switchablePhases=rows.filter(z=>thermal&&(z.before[0]===9 || z.before[0]===20&&z.before[2]!==128)||
            soilOrClimate&&(z.before[0]===21 || z.before[0]===20&&z.before[2]===128));
          const soilCandidates=rows.filter(z=>soilOrClimate&&[22,23].includes(z.before[0])&&
            ((z.y===y&&Math.abs(z.x-(lo+x))<=1)||(z.x===lo+x&&z.y===y-1)));
          const matchingCandidate=fromAbove&&nearbyLiquid.length===1&&switchedVacancy;
          contact.forensic={rows,soilOrClimate,thermal,
            sourceAbove:fromAbove?immediate:null,switchablePhases,soilCandidates,
            directFallSupported:matchingCandidate&&switchablePhases.length===0&&soilCandidates.length===0};
        }
        contacts.push(contact);
      }
      tags[side]=active;
    }
    if(contacts.length) records.push({tick,contacts});
    [previous,current]=[current,previous];
  }
  function result(expected){
    assert.equal(records[0]?.tick??null,expected,"edge audit missed a raw wet tick");
    const labels=["atmospheric","pond-connected","unresolved"];
    const counts=Object.fromEntries(labels.map(k=>[k,records.reduce((v,r)=>v+r.contacts.filter(c=>c.kind===k).length,0)]));
    const initialExamples=Object.fromEntries(labels.map(k=>[k,records.flatMap(r=>r.contacts.filter(c=>c.kind===k).map(c=>({tick:r.tick,...c}))).at(0)??null]));
    return {banks,counts,first:records[0]?.tick??null,last:records.at(-1)?.tick??null,wetTicks:records.length,initialExamples,records};
  }
  return {observe,result};
}
