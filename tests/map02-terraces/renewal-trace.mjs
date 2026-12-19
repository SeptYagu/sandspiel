// Conservative observational lineage in frozen WASM; never writes cells or age stamps.
const WATER=3,SOIL=22,ORGANIC=23,PLANT=11,SEED=19,EMPTY=0;
const PHASE=1200, MAT=4800, DEADLINE=19200, FOLLOW=9600;
const warm=kind=>kind===SOIL||kind===ORGANIC;
export function traceGrass(n,site,redirectEnabled=false) {
  const pos=(x,y)=>x*n+y, xy=i=>[Math.floor(i/n),i%n];
  const x0=Math.max(0,site.x-48),x1=Math.min(n-1,site.x+48),
    y0=Math.max(0,site.bed-72),y1=Math.min(n-1,site.bed+20),sw=y1-y0+1;
  const inside=(x,y)=>x>=x0&&x<=x1&&y>=y0&&y<=y1;
  const at=(x,y)=>(x-x0)*sw+(y-y0);
  const qk=new Uint8Array((x1-x0+1)*sw),qr=new Uint8Array(qk.length),qb=new Uint16Array(qk.length);
  const seenPositions=new Map();
  const traces=[],other={freshSightings:0,escapedOrUnknown:0},active=[];
  function local(x,y,r){
    const acc=[];
    for(let xx=Math.max(0,x-r);xx<=Math.min(n-1,x+r);xx++)
      for(let yy=Math.max(0,y-r);yy<=Math.min(n-1,y+r);yy++)acc.push(pos(xx,yy));
    return acc;
  }
  let founderAlive=false,phaseCount=0;
  function observe(tick,b,birth,parent){
    if(tick>=MAT-1&&tick%8===7){
      for(let x=x0;x<=x1;x++)for(let y=y0;y<=y1;y++){
        const p=pos(x,y),i=at(x,y);qk[i]=b[4*p];qr[i]=b[4*p+1];qb[i]=birth[p];
      }
    }
    for(const t of traces) {
      if(t.germ===null||t.rootLoss!==null)continue;
      const p=t.germ.p;
      if(b[4*p]!==PLANT||birth[p]!==t.germ.stamp)t.rootLoss=tick;
      else if(t.germ.tick<=DEADLINE&&tick-t.germ.tick===FOLLOW)t.established=tick;
    }
    if(active.length){
      const claims=new Map(),steps=[];
      for(const state of active) {
        const [x,y]=xy(state.p);
        const around=local(x,y,2), same=around.filter(p=>b[4*p]===SEED&&birth[p]===state.t.birthStamp);
        for(const p of same)claims.set(p,(claims.get(p)??0)+1);
        steps.push({state,around,same});
      }
      active.length=0;
      for(const {state,around,same} of steps){
        const p=state.p,t=state.t;
        if(same.length===1&&claims.get(same[0])===1){
          const j=same[0],[x,y]=xy(j);
          if(!inside(x,y)){t.ended={tick,why:"left observation aperture"};other.escapedOrUnknown++;continue;}
          const below=y<n-1?b[4*(j+1)]:0,moist=below===SOIL?b[4*(j+1)+2]>0:below===ORGANIC?(b[4*(j+1)+1]&15)>0:false;
          if(j===p&&warm(below)&&moist&&t.landed===null)t.landed={tick,p:j,substrate:below,displaced:j!==t.born.p};
          seenPositions.set(t,{tick,p:j});
          active.push({p:j,t,otherSeedsAround:local(x,y,2).filter(k=>k!==j&&b[4*k]===SEED).length});continue;
        }
        const y=p%n,below=y<n-1?b[4*(p+1)]:0;
        if(same.length===0&&state.otherSeedsAround===0&&t.landed&&b[4*p]===PLANT&&warm(below)&&p!==pos(site.x,site.rootY)&&
          birth[p]===Math.floor(tick/PHASE)+1&&tick%8===0){
          t.germ={tick,p,stamp:birth[p],displaced:p!==t.born.p};continue;
        }
        t.ended={tick,why:same.length?"nonunique physical successor":"disappearance/possible parking or unresolved transition"};
        other.escapedOrUnknown++;
      }
    }
    if(tick<MAT||tick%8!==0||!parent||parent.stamp!==1||tick<parent.tick)return;
    const stamp=Math.floor(tick/PHASE)+1;
    const f0=(x,y)=>inside(x,y)&&qk[at(x,y)]===PLANT&&qb[at(x,y)]===1;
    const existing=new Set(active.map(a=>a.p));
    for(let x=x0;x<=x1;x++)for(let y=y0;y<=y1;y++){
      const p=pos(x,y),i=at(x,y);if(b[4*p]!==SEED||birth[p]!==stamp||existing.has(p)||qk[i]===SEED)continue;
      // Adjacent newborn ra=30 is the frozen botany route (autonomous
      // colonization uses ra=25). A founder Plant's same-cell change selects
      // the mature head route, not a new position with an unknown prior.
      const possiblePriorSeed=local(x,y,2).some(j=>{const [xx,yy]=xy(j);return inside(xx,yy)&&qk[at(xx,yy)]===SEED;});
      const head=f0(x,y)&&f0(x,y+1);
      const branch=qk[i]===EMPTY&&b[4*p+1]===30&&(f0(x-1,y)||f0(x+1,y)||f0(x,y+1));
      const headSources=redirectEnabled&&qk[i]===EMPTY&&b[4*p+1]<=30?[x-1,x+1].filter(xx=>
        f0(xx,y)&&f0(xx,y+1)&&b[4*pos(xx,y)]===EMPTY):[];
      const moved=headSources.length===1;
      if(possiblePriorSeed||headSources.length>1||(!head&&!branch&&!moved)){other.freshSightings++;continue;}
      const t={born:{tick,p,x,y,route:head?"founder seed head":moved?"redirected founder head":"founder-adjacent new seed",
        ...(moved?{headSource:{x:headSources[0],y}}:{})},
        birthStamp:stamp,landed:null,germ:null,established:null,rootLoss:null,ended:null};
      traces.push(t);seenPositions.set(t,{tick,p});active.push({p,t,otherSeedsAround:local(x,y,2).filter(k=>k!==p&&b[4*k]===SEED).length});
    }
    phaseCount++;
  }
  function result(now){
    return {bounds:[x0,x1,y0,y1],phaseCount,other,records:traces,
      observationalPositions:traces.map(t=>({born:t.born,last:seenPositions.get(t),active:active.some(v=>v.t===t)})),
      counts:{born:traces.length,landed:traces.filter(x=>x.landed).length,
        displacedLanded:traces.filter(x=>x.landed?.displaced).length,
        germinated:traces.filter(x=>x.germ).length,
        displacedGerminated:traces.filter(x=>x.germ?.displaced).length,
        lateGerminated:traces.filter(x=>x.germ&&x.germ.tick>DEADLINE).length,
        established:traces.filter(x=>x.established!==null).length,
        establishedAliveAtEnd:traces.filter(x=>x.established!==null&&x.rootLoss===null).length}};
  }
  return {observe,result};
}
