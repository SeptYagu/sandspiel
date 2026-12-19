// Experimental initial conditions only; no live generator imports this module.
import {stock,zones,S} from '../map03-zones-z1/generate.mjs';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import assert from 'node:assert/strict';
const load=p=>JSON.parse(fs.readFileSync(p));
const [z1,P,M]=process.argv.slice(2,5).map(load);
const digest=w=>{const h=createHash('sha256');for(const a of [w.cells,w.heat,w.height])h.update(new Uint8Array(a.buffer,a.byteOffset,a.byteLength));return h.digest('hex');};
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b),med=a=>a.length?a.slice().sort((u,v)=>u-v)[Math.floor((a.length-1)/2)]:null;
function moisture(w,N){
 const c=w.cells.slice(), wet=[],upland=[],h=w.height,ix=(x,d)=>(x*N+h[x]+d)*4;
 // Only reference terrain heights and soil payloads. Never inspect free/occupied seed cells.
 for(let x=0;x<N;x++){const i=ix(x,0);assert.equal(c[i],S.Soil);if(c[i+1]>=6&&c[i+2]>=6)wet.push(x);if(c[i+2]===0)upland.push(x)}
 assert(wet.length);const ranked=upland.map(x=>({x,d:Math.min(...wet.map(k=>Math.abs(k-x)))})).sort((a,b)=>a.d-b.d||a.x-b.x);
 const n=Math.max(0,ranked.length-Math.ceil(.1*N)),funding=[],reserved=ranked.slice(n).map(v=>v.x);
 for(let j=0;j<n;j++){
  const {x,d}=ranked[j],request=3-Math.floor(3*j/n),donors=[];let need=request;
  for(let k=3;h[x]+k<N&&c[ix(x,k)]===S.Soil;k++)donors.push(ix(x,k)+2);
  donors.reverse();const debits=[];while(need){let moved=0;for(const k of donors){if(c[k]<=1)continue;c[k]--;c[ix(x,0)+2]++;debits.push((k-2)/4-x*N-h[x]);need--;moved++;if(!need)break}if(!moved)break}
  funding.push({x,d,request,received:request-need,fromDepth:debits});
 }
 return {w:{cells:c,heat:w.heat.slice(),height:w.height.slice()},funding,reserved};
}

function surface(w,N) {
 const p=[],c=w.cells,t=w.heat;
 for(let x=0;x<N;x++){
   const y=w.height[x],i=(x*N+y)*4,s=i-4;assert.equal(c[i],S.Soil);
   const empty=c[s]===0,seed=c[s]===S.Seed,exposed=empty||seed;
   const ok=exposed&&c[i+1]>0&&c[i+2]>0&&t[i/4]>0&&t[s/4]>=3&&t[s/4]<=42;
   const rich=ok&&c[i+1]>=6&&c[i+2]>=5;
   const shore=ok&&[x-1,x+1].some(k=>k>=0&&k<N&&c[(k*N+y)*4]===S.Water);
   const prev=p[x-1],comp=!exposed?-1:prev?.exposed&&Math.abs(y-prev.y)<=1?prev.comp:x;
   p.push({x,y,s,empty,seed,exposed,comp,ok,rich,mesic:ok&&!rich,shore,bin:Math.floor(10*x/N)});
 }
 return p;
}
const bins=ps=>[...new Set(ps.map(v=>v.bin))].sort((a,b)=>a-b);
function measures(p,N){
 const seeds=p.filter(v=>v.seed),elig=p.filter(v=>v.ok),free=elig.filter(v=>v.empty);
 const routes=seeds.map(v=>{const ds=free.filter(t=>t.comp===v.comp).map(t=>Math.abs(t.x-v.x)).sort((a,b)=>a-b);return {x:v.x,d:ds[0]??null,within4:ds.filter(n=>n<=4).length};});
 const runs=[];for(let x=0;x<N;x++){if(!p[x].ok)continue;const a=x;while(x+1<N&&p[x+1].ok&&p[x+1].comp===p[a].comp)x++;if(x-a+1>=Math.ceil(.02*N)&&p.slice(a,x+1).some(v=>v.seed))runs.push([a,x]);}
 const near=routes.filter(v=>v.d!==null);
 return {seeds:seeds.length,eligible:seeds.filter(v=>v.ok).length,total:elig.length,free:free.length,mesicFree:free.filter(v=>v.mesic).length,richFree:free.filter(v=>v.rich).length,shoreFree:free.filter(v=>v.shore).map(v=>v.x),bins:bins(seeds),freeBins:bins(free),near:near.length,near2:near.filter(v=>v.d<=2).length,two4:near.filter(v=>v.within4>=2).length,median:med(near.map(v=>v.d)),routes,sep:runs.some(([a,b],i)=>runs.slice(i+1).some(([d])=>d-b-1>=Math.ceil(.025*N)))};
}
function place(w,N,p){
 const sources=p.filter(v=>v.seed&&!v.ok),fixed=p.filter(v=>v.seed&&v.ok),dst=p.filter(v=>v.empty&&v.mesic&&!v.shore);
 const D=dst.length,F=sources.length,s=0,source=i=>1+i,dest=j=>1+F+j,b=1+F+D,term=b+10;
 const graph=Array.from({length:term+1},()=>[]),opts=sources.map(()=>[]);
 function edge(u,v,cap,w){const e={to:v,cap,cost:w,rev:graph[v].length},r={to:u,cap:0,cost:-w,rev:graph[u].length};graph[u].push(e);graph[v].push(r);return e;}
 const displacementBound=F*N+1,footprintWeight=displacementBound*(F+1),stayWeight=footprintWeight*(F+1);
 const vacantOriginalBins=new Set(bins(sources).filter(k=>!fixed.some(v=>v.bin===k)));
 for(let i=0;i<F;i++){
   const f=sources[i];edge(s,source(i),1,0);
   for(let j=0;j<D;j++){const d=dst[j];if(f.comp!==d.comp||Math.abs(f.bin-d.bin)>1)continue;
      const ed=edge(source(i),dest(j),1,(f.bin!==d.bin?displacementBound:0)+Math.abs(f.x-d.x));opts[i].push({x:d.x,ed});}
   opts[i].push({x:f.x,ed:edge(source(i),b+f.bin,1,stayWeight)});
 }
 for(let j=0;j<D;j++)edge(dest(j),b+dst[j].bin,1,0);
 for(let k=0;k<10;k++){if(vacantOriginalBins.has(k))edge(b+k,term,1,0);edge(b+k,term,F,footprintWeight);}
 for(let k=0;k<F;k++){
   const ds=Array(graph.length).fill(Infinity),px=[],pe=[],inq=Array(graph.length).fill(false),q=[s];ds[s]=0;inq[s]=true;
   for(let t=0;t<q.length;t++){const u=q[t];inq[u]=false;for(let j=0;j<graph[u].length;j++){const e=graph[u][j];if(e.cap<=0||ds[u]+e.cost>=ds[e.to])continue;ds[e.to]=ds[u]+e.cost;px[e.to]=u;pe[e.to]=j;if(!inq[e.to]){q.push(e.to);inq[e.to]=true;}}}
   assert(Number.isFinite(ds[term]));for(let v=term;v!==s;v=px[v]){const e=graph[px[v]][pe[v]];e.cap--;graph[v][e.rev].cap++;}
 }
 const z={cells:w.cells.slice(),heat:w.heat.slice(),height:w.height.slice()},moves=[],unmoved=[];
 for(let i=0;i<F;i++){const f=sources[i],sel=opts[i].filter(k=>!k.ed.cap);assert.equal(sel.length,1);const d=p[sel[0].x];
   if(f.x===d.x){unmoved.push({x:f.x,allowedTargets:opts[i].length-1});continue;}
   assert(d.empty&&d.mesic&&!d.shore&&d.comp===f.comp&&Math.abs(d.bin-f.bin)<=1);
   const a=w.cells.slice(f.s,f.s+4),e=w.cells.slice(d.s,d.s+4);assert.equal(a[0],S.Seed);assert.deepEqual([...e],[0,0,0,0]);z.cells.set(a,d.s);z.cells.set(e,f.s);moves.push([f.x,d.x]);
 }
 assert.equal(new Set(moves.map(v=>v[1])).size,moves.length);
 return {z,moves,unmoved};
}
function replayMoves(w,N,moves){
 const p=surface(w,N),z={cells:w.cells.slice(),heat:w.heat.slice(),height:w.height.slice()};for(const [a,b] of moves){const f=p[a],t=p[b];const aa=z.cells.slice(f.s,f.s+4),bb=z.cells.slice(t.s,t.s+4);z.cells.set(aa,t.s);z.cells.set(bb,f.s);}return z;
}
const rows=[];
for(const r of M.rows){
 const {N,seed,arm}=r,match=v=>v.N===N&&v.seed===seed&&v.arm===arm,a=z1.rows.find(v=>v.N===N&&v.seed===seed&&v.arm==='A'),prior=z1.rows.find(match),pr=P.rows.find(match);
 assert.equal(digest(stock(N,seed)),a.hash);const root=zones(N,seed,arm,a.counts);assert.equal(digest(root),prior.hash);
 const placed=replayMoves(root,N,pr.moves);assert.equal(digest(placed),pr.after);
 const m=moisture(root,N).w;assert.equal(digest(m),r.after);const ps=surface(m,N),{z,moves,unmoved}=place(m,N,ps),q=surface(z,N);
 // Independent audit: restore both sides of every swap, verify the entire world image not just total budgets.
 const reverted=replayMoves(z,N,moves.map(([a,b])=>[b,a]));assert.deepEqual(reverted.cells,m.cells);assert.deepEqual(z.heat,m.heat);assert.deepEqual(z.height,m.height);
 const mx=measures(ps,N),cx=measures(q,N),zx=measures(surface(root,N),N),px=measures(surface(placed,N),N);
 assert.equal(mx.eligible,r.candidate.niche.ok.seed);assert.equal(mx.free,r.candidate.niche.ok.free);assert.equal(mx.near,r.candidate.distance.filter(([,d])=>d!==null).length);assert.equal(zx.eligible,prior.suitableFounders);assert.equal(px.eligible,pr.candidate.niches.ok.seed);
 const invariant=ps.every((v,i)=>v.ok===q[i].ok&&v.comp===q[i].comp&&v.rich===q[i].rich&&v.shore===q[i].shore&&(!v.seed||!v.ok||q[i].seed));
 const checks={exactLandscapeAndSeeds:invariant&&cx.seeds===mx.seeds&&cx.seeds===a.counts.seeds&&mx.seeds-mx.eligible===moves.length+unmoved.length,allEligible:cx.seeds===cx.eligible,longitude:mx.bins.every(k=>cx.bins.includes(k)),shore:eq(mx.shoreFree,cx.shoreFree),capacity:cx.free>=.75*cx.total,connected:cx.sep,near2:cx.near2>=mx.near2,median:cx.median!==null&&cx.median<=2};
 const sourceMap={Z1:prior.hash,P:pr.after,M:r.after,C:digest(z)};
 rows.push({N,arm,seed,hashes:sourceMap,moves,unmoved,checks,pass:Object.values(checks).every(Boolean),Z1:zx,P:px,M:mx,C:cx});
}
assert.equal(rows.length,64);assert.equal(rows.reduce((s,r)=>s+r.M.seeds-r.M.eligible,0),219);
const reports=[];
for(const N of [300,450])for(const arm of ['B','C']){
 const group=rows.filter(r=>r.N===N&&r.arm===arm),report={N,arm,pass:group.filter(r=>r.pass).length,miss:Object.fromEntries(Object.keys(group[0].checks).map(k=>[k,group.filter(r=>!r.checks[k]).length])),unmoved:group.reduce((a,r)=>a+r.unmoved.length,0),moves:group.reduce((a,r)=>a+r.moves.length,0)};
 for(const side of ['Z1','P','M','C']){const q=group.map(r=>r[side]),sum=f=>q.reduce((a,v)=>a+f(v),0);report[side]={seeds:sum(v=>v.seeds),eligible:sum(v=>v.eligible),free:sum(v=>v.free),mesicFree:sum(v=>v.mesicFree),richFree:sum(v=>v.richFree),shore:sum(v=>v.shoreFree.length),reach:sum(v=>v.near),near2:sum(v=>v.near2),two4:sum(v=>v.two4),minFrac:Math.min(...q.map(v=>v.free/v.total)),bins:[Math.min(...q.map(v=>v.bins.length)),Math.max(...q.map(v=>v.bins.length))],median:med(q.flatMap(v=>v.routes.map(r=>r.d).filter(d=>d!==null)))};}
 reports.push(report);console.log('Z2CREPORT '+JSON.stringify(report));
}
const passed=rows.every(r=>r.pass);console.log('Z2CGATE '+(passed?'PASS':'REJECT'));fs.writeFileSync(process.argv[5],JSON.stringify({passed,reports,rows},null,2)+'\n');
