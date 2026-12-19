// Experimental initial conditions only; no live generator imports this module.
import {stock,zones,S} from '../map03-zones-z1/generate.mjs';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import assert from 'node:assert/strict';
const load=p=>JSON.parse(fs.readFileSync(p));
const [z1,previous,legacyL]=process.argv.slice(2,5).map(load);
const digest=w=>{const h=createHash('sha256');for(const a of [w.cells,w.heat,w.height])h.update(new Uint8Array(a.buffer,a.byteOffset,a.byteLength));return h.digest('hex');};
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b),med=a=>a.length?a.slice().sort((u,v)=>u-v)[Math.floor((a.length-1)/2)]:null;
function moisture(w,N){
 const c=w.cells.slice(), wet=[],upland=[],h=w.height,ix=(x,d)=>(x*N+h[x]+d)*4;
 // Only reference terrain heights and soil payloads. Never inspect free/occupied seed cells.
 for(let x=0;x<N;x++){const i=ix(x,0);assert.equal(c[i],S.Soil);if(c[i+1]>=6&&c[i+2]>=6)wet.push(x);if(c[i+2]===0)upland.push(x)}
 assert(wet.length);const ranked=upland.map(x=>({x,d:Math.min(...wet.map(k=>Math.abs(k-x)))})).sort((a,b)=>a.d-b.d||a.x-b.x);
 const t=Math.ceil(.1*N),l=Math.floor(t/2),r=t-l;
 const reserved=Array.from({length:l},(_,i)=>i).concat(Array.from({length:r},(_,i)=>N-r+i));
 const omit=new Set(reserved),rest=ranked.filter(v=>!omit.has(v.x));
 const reservedDry=reserved.every(x=>upland.includes(x)),n=rest.length,funding=[];
 for(let j=0;j<n;j++){
  const {x,d}=rest[j],request=3-Math.floor(3*j/n),donors=[];let need=request;
  for(let k=3;h[x]+k<N&&c[ix(x,k)]===S.Soil;k++)donors.push(ix(x,k)+2);
  donors.reverse();const debits=[];while(need){let moved=0;for(const k of donors){if(c[k]<=1)continue;c[k]--;c[ix(x,0)+2]++;debits.push((k-2)/4-x*N-h[x]);need--;moved++;if(!need)break}if(!moved)break}
  funding.push({x,d,request,received:request-need,fromDepth:debits});
 }
 return {w:{cells:c,heat:w.heat.slice(),height:w.height.slice()},funding,reserved,reservedDry};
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
// Nursery is computed once from the initial surface; no placement or audit outcome affects it.
function makeNursery(w,N,p){
 const fixed=p.filter(v=>v.seed&&v.ok), dry=p.filter(v=>w.cells[(v.x*N+v.y)*4+2]===0);
 assert(dry.length);
 const witnesses=[];
 for(const f of fixed){
   const possible=p.slice(Math.max(0,f.x-2),f.x+3).filter(v=>v.empty&&v.ok&&v.comp===f.comp);
   possible.sort((a,b)=>Math.abs(a.x-f.x)-Math.abs(b.x-f.x)||a.x-b.x);
   if(possible.length)witnesses.push([f.x,possible[0].x]);
 }
 const reserved=new Set(witnesses.map(a=>a[1])), pairs=[];
 const plant=v=>v.empty&&v.mesic&&!v.shore&&!reserved.has(v.x);
 const dryDistance=v=>Math.min(...dry.map(u=>Math.abs(v.x-u.x)));
 for(let i=0;i+1<p.length;i++){
   const a=p[i],b=p[i+1];
   if(!(a.ok&&a.empty&&b.ok&&b.empty&&a.comp===b.comp))continue;
   const first=plant(a),second=plant(b);if(!first&&!second)continue;
   if(first&&(!second||dryDistance(a)<=dryDistance(b)))pairs.push([a.x,b.x]);
   else pairs.push([b.x,a.x]);
   i++;
 }
 return {witnesses,pairs};
}
function inspectNursery(p,q,moves,plan){
 const map=new Map(plan.pairs),pairEnds=plan.pairs.flat(),witness=new Set(plan.witnesses.map(v=>v[1]));
 const fixed=p.filter(v=>v.ok&&v.seed);
 const shouldHaveWitness=fixed.filter(f=>p.some(v=>v.ok&&v.empty&&v.comp===f.comp&&Math.abs(v.x-f.x)<=2)).map(f=>f.x);
 const preserved=eq(shouldHaveWitness,plan.witnesses.map(v=>v[0]))&&plan.witnesses.every(([f,t])=>
    p[f].ok&&p[f].seed&&q[f].seed&&p[t].ok&&p[t].empty&&q[t].empty&&q[t].ok&&q[t].comp===q[f].comp&&Math.abs(f-t)<=2);
 const geometry=new Set(pairEnds).size===pairEnds.length&&plan.pairs.every(([d,c])=>
    !witness.has(d)&&p[d].mesic&&!p[d].shore&&p[d].empty&&p[c].ok&&p[c].empty&&q[c].ok&&q[c].empty&&
    Math.abs(c-d)===1&&Math.abs(q[d].y-q[c].y)<=1&&q[d].comp===q[c].comp&&q[c].comp>=0);
 const used=moves.map(([from,d])=>{const c=map.get(d);return {from,plant:[d,q[d].y],companion:c===undefined?null:[c,q[c].y]};});
 const assigned=used.every(v=>v.companion!==null&&q[v.plant[0]].seed&&q[v.companion[0]].empty);
 return {reservedGeometry:geometry,originalWitnesses:preserved,allMovedPaired:assigned,used};
}
function place(w,N,p,plan){
 const sources=p.filter(v=>v.seed&&!v.ok),fixed=p.filter(v=>v.seed&&v.ok),landing=new Set(plan.pairs.map(v=>v[0])),dst=p.filter(v=>landing.has(v.x));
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

function audit(root,w,N,record) {
 const c=root.cells,d=w.cells,h=root.height,by=new Map(record.funding.map(v=>[v.x,v])),reserved=new Set(record.reserved);
 assert.deepEqual(root.heat,w.heat);assert.deepEqual(root.height,w.height);
 let good=true;const dry=[],protectedColumns=[],shortfalls=[];
 for(let x=0;x<N;x++) {
   let before=0,after=0;const p=(x*N+h[x])*4, surface=c[p+2],f=by.get(x);
   if(surface>0) protectedColumns.push(x);
   if(reserved.has(x)){if(surface!==0||d[p+2]!==0||![0,S.Seed].includes(c[p-4]))good=false;}
   if(d[p+2]===0)dry.push(x);
   if(f&&f.request!==f.received)shortfalls.push([x,f.request,f.received]);
   for(let y=0;y<N;y++){
     const i=(x*N+y)*4;assert.equal(c[i],d[i]);assert.equal(c[i+1],d[i+1]);assert.equal(c[i+3],d[i+3]);
     const a=c[i+2],b=d[i+2];if(a===b)continue;
     assert(f&&surface===0&&c[i]===S.Soil&&!reserved.has(x));
     assert(y===h[x]?(b-a===f.received):(y>=h[x]+3&&b>=1&&b<a));
     before+=a;after+=b;
   }
   assert.equal(before,after,'column water balance');
 }
 return {funded:!shortfalls.length,shortfalls,reserve:good&&record.reservedDry&&eq(dry,record.reserved),dry,protectedColumns};
}
const rows=[];
for(const base of previous.rows) {
 const {N,arm,seed}=base,match=v=>v.N===N&&v.seed===seed;
 const a=z1.rows.find(v=>match(v)&&v.arm==='A'),bc=z1.rows.find(v=>match(v)&&v.arm===arm);
 const root=zones(N,seed,arm,a.counts);assert.equal(digest(root),base.hashes.Z1);assert.equal(bc.hash,base.hashes.Z1);
 const res=moisture(root,N), env=res.w,proof=audit(root,env,N,res);
 const p=surface(env,N),before=measures(p,N);assert(eq(before.bins,base.Z1.bins));
 const historic=legacyL.rows.find(r=>r.N===N&&r.arm===arm&&r.seed===seed);assert(historic);
 assert.equal(digest(env),historic.terrainHash);assert.deepEqual(before,historic.L0);
 const plan=makeNursery(env,N,p),{z,moves,unmoved}=place(env,N,p,plan),q=surface(z,N),after=measures(q,N);
 const verified=inspectNursery(p,q,moves,plan);
 const raw=replayMoves(z,N,moves.map(([a,b])=>[b,a]));assert.deepEqual(raw.cells,env.cells);assert.deepEqual(raw.heat,env.heat);assert.deepEqual(raw.height,env.height);
 const invariant=p.every((v,i)=>v.ok===q[i].ok&&v.comp===q[i].comp&&v.rich===q[i].rich&&v.shore===q[i].shore&&(!v.seed||!v.ok||q[i].seed));
 const checks={reservedGeometry:verified.reservedGeometry,originalWitnesses:verified.originalWitnesses,allMovedPaired:verified.allMovedPaired,refuges:proof.reserve,allRequestsFunded:proof.funded,invariant:invariant&&a.counts.seeds===after.seeds&&before.seeds===after.seeds,allEligible:after.seeds===after.eligible,longitude:base.Z1.bins.every(k=>after.bins.includes(k)),originalShore:eq(after.shoreFree,base.C.shoreFree)&&eq(before.shoreFree,after.shoreFree),capacity:after.free>=.75*after.total,connected:after.sep,near2:after.near2>=before.near2,median:after.median!==null&&after.median<=2};
 const missing=base.Z1.bins.filter(k=>!after.bins.includes(k));
 rows.push({N,arm,seed,sourceHashes:base.hashes,terrainHash:digest(env),finalHash:digest(z),oldPassed:historic.pass,checks,pass:Object.values(checks).every(Boolean),funded:res.funding.length,protectedColumns:proof.protectedColumns,dry:proof.dry,shortfalls:proof.shortfalls,missing,moves,unmoved,nursery:{pairs:plan.pairs,witnesses:plan.witnesses,used:verified.used},C:base.C,L0:before,oldL:historic.L,N4:after});
}
assert.equal(rows.length,64);assert.equal(rows.filter(r=>r.oldPassed).length,62);
const agg=(rows,key)=>{let a={};for(const k of ['seeds','eligible','free','mesicFree','richFree','near','near2','two4'])a[k]=rows.reduce((t,r)=>t+r[key][k],0);a.shore=rows.reduce((t,r)=>t+r[key].shoreFree.length,0);a.minFraction=Math.min(...rows.map(r=>r[key].free/r[key].total));return a;};
const summary=rows=>({n:rows.length,passed:rows.filter(r=>r.pass).length,recovered:rows.filter(r=>!r.oldPassed&&r.pass).length,lost:rows.filter(r=>r.oldPassed&&!r.pass).length,failures:Object.fromEntries(Object.keys(rows[0].checks).map(k=>[k,rows.filter(r=>!r.checks[k]).length])),C:agg(rows,'C'),L0:agg(rows,'L0'),oldL:agg(rows,'oldL'),N4:agg(rows,'N4'),pairs:rows.reduce((s,r)=>s+r.nursery.pairs.length,0),usedPairs:rows.reduce((s,r)=>s+r.nursery.used.length,0),protectedFounders:rows.reduce((s,r)=>s+r.nursery.witnesses.length,0)});
const global=summary(rows),groups=Object.fromEntries([300,450].flatMap(N=>['B','C'].map(arm=>[N+arm,summary(rows.filter(r=>r.N===N&&r.arm===arm))])));
assert.equal(global.C.free,14084);assert.equal(global.C.shore,163);assert.equal(global.C.seeds,2086);assert.equal(global.N4.seeds,2086);
const passed=global.passed===64&&global.N4.free>=global.C.free&&global.N4.shore===163;
console.log('Z4N '+JSON.stringify({passed,global,groups}));fs.writeFileSync(process.argv[5],JSON.stringify({passed,global,groups,rows},null,2)+'\n');