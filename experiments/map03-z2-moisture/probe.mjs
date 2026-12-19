// Isolated tick-zero counterfactual, not imported by any live recipe.
import {stock,zones,S} from '../map03-zones-z1/generate.mjs';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
import assert from 'node:assert/strict';
const prior=JSON.parse(fs.readFileSync(process.argv[2]));
const hash=w=>{let h=createHash('sha256');for(const a of [w.cells,w.heat,w.height])h.update(new Uint8Array(a.buffer,a.byteOffset,a.byteLength));return h.digest('hex')};
const sum=a=>a.reduce((p,q)=>p+q,0);
const dec=(a,N)=>new Set(a.map(v=>Math.floor(10*v.x/N))).size;
const same=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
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
function scan(w,N) {
 const c=w.cells,t=w.heat,p=[],budget={liquid:0,soilCells:0,soilWater:0,minerals:0,seeds:0},columnWater=[];
 for(let x=0;x<N;x++){
  let top=-1,liquid=0,soilWater=0;for(let y=0;y<N;y++){const i=4*(x*N+y),s=c[i];if(s===S.Soil){if(top<0)top=y;budget.soilCells++;soilWater+=c[i+2];budget.minerals+=c[i+1];assert(c[i+1]<=7&&c[i+2]<=6)}if(s===S.Water){budget.liquid++;liquid++}if(s===S.Seed)budget.seeds++}
  assert.equal(top,w.height[x]);columnWater.push(soilWater);budget.soilWater+=soilWater;const i=4*(x*N+top),sid=c[i-4],empty=sid===0,seed=sid===S.Seed,exposed=empty||seed,wm=c[i+2],m=c[i+1];
  const ok=exposed&&wm>0&&m>0&&t[i/4]>0&&t[i/4-1]>=3&&t[i/4-1]<=42,rich=ok&&wm>=5&&m>=6,shore=ok&&[x-1,x+1].some(k=>k>=0&&k<N&&c[4*(k*N+top)]===S.Water);
  p.push({x,top,liquid,seed,empty,exposed,ok,rich,mesic:ok&&!rich,shore,dry:exposed&&wm===0});
 }
 const spans=pred=>{let out=[];for(let k=0;k<N;k++)if(pred(p[k])){let a=k;while(k+1<N&&pred(p[k+1])&&Math.abs(p[k+1].top-p[k].top)<=1)k++;let ps=p.slice(a,k+1);out.push([a,k,Number(ps.some(v=>v.seed)),Number(ps.some(v=>v.shore))])}return out};
 const habitat=spans(v=>v.ok),qual=habitat.filter(([a,b,s])=>s&&b-a+1>=Math.ceil(N*.02)),sep=qual.some(([a,b],j)=>qual.slice(j+1).some(([d])=>d-b-1>=Math.ceil(N*.025)));
 const distance=[]; // Along exposed surface with absolute adjacent height difference <=1, never across submerged stretches or cliffs.
 for(const [a,b] of spans(v=>v.exposed)){let block=p.slice(a,b+1),free=block.filter(v=>v.ok&&v.empty);for(const v of block.filter(v=>v.seed))distance.push([v.x,free.length?Math.min(...free.map(k=>Math.abs(v.x-k.x))):null])}
 assert.equal(distance.length,budget.seeds);
 const niche={};for(const key of ['ok','mesic','rich','shore','dry']){const q=p.filter(v=>v[key]);niche[key]={total:q.length,seed:q.filter(v=>v.seed).length,free:q.filter(v=>v.empty).length,freeDeciles:dec(q.filter(v=>v.empty),N)}}
 return {budget,columnWater,habitat,rich:spans(v=>v.rich),qual,sep,niche,distance,freeSpans:spans(v=>v.empty&&v.ok).map(([a,b])=>[a,b]),founderDeciles:dec(p.filter(v=>v.seed),N),viableFounderDeciles:dec(p.filter(v=>v.seed&&v.ok),N),waterExtent:p.filter(v=>v.liquid).length};
}
const rows=[];
for(const N of [300,450])for(let j=1;j<=16;j++){
 const seed='rw2-baseline-'+String(j).padStart(2,'0'),A=prior.rows.find(r=>r.arm==='A'&&r.N===N&&r.seed===seed);assert.equal(hash(stock(N,seed)),A.hash);
 for(const arm of ['B','C']){
 const raw=prior.rows.find(r=>r.arm===arm&&r.N===N&&r.seed===seed),orig=zones(N,seed,arm,A.counts),a=scan(orig,N);assert.equal(hash(orig),raw.hash);
 const {w,funding,reserved}=moisture(orig,N),b=scan(w,N),fmap=new Map(funding.map(v=>[v.x,v])),res=new Set(reserved);let nonMoisture=true,banksUnchanged=true,reserveIntact=true,donorInvariant=true;
 for(let x=0;x<N;x++)for(let y=0;y<N;y++){const i=4*(x*N+y),depth=y-w.height[x];if(depth===0&&res.has(x)&&w.cells[i+2]!==0)reserveIntact=false;
  for(let k=0;k<4;k++)if(orig.cells[i+k]!==w.cells[i+k]){
   if(k!==2||orig.cells[i]!==S.Soil||w.cells[i]!==S.Soil||!fmap.has(x)||(depth!==0&&depth<3))nonMoisture=false;
   if(!fmap.has(x))banksUnchanged=false;if(res.has(x))reserveIntact=false;if(depth>=3&&w.cells[i+2]<1)donorInvariant=false;
  }}
 const richSeededTouch=b.rich.filter(([p,q,s,h])=>s&&h&&q-p+1>=Math.ceil(.02*N)).length,richMax=Math.max(0,...b.rich.map(([p,q])=>q-p+1));
 const levels=new Set(raw.basins.map(v=>v.level)).size,Bsig=raw.basins.length===1&&richMax>=.085*N&&richMax<=.165*N,Csig=raw.basins.length===2&&levels===2&&richMax>=.025*N&&richMax<=.075*N;
 const checks={budget:same(a.budget,b.budget)&&Object.keys(b.budget).every(k=>b.budget[k]===A.counts[k]&&b.budget[k]===raw.counts[k])&&same(a.columnWater,b.columnWater),bytes:nonMoisture&&same([...orig.height],[...w.height])&&Buffer.from(orig.heat.buffer).equals(Buffer.from(w.heat.buffer)),donors:donorInvariant&&funding.every(v=>v.received===v.request),refuge:reserveIntact&&reserved.length>=Math.ceil(.1*N)&&b.niche.dry.total>=Math.ceil(.1*N),banks:raw.conservation&&banksUnchanged&&same(b.rich,raw.rich)&&richSeededTouch===raw.richSeededTouch&&a.niche.shore.free===b.niche.shore.free&&b.waterExtent===raw.wetExtent&&(arm==='B'?Bsig&&!Csig:Csig&&!Bsig),founderAccess:b.niche.ok.seed===b.budget.seeds&&b.niche.ok.seed===A.suitableFounders,freeRoom:2*b.niche.ok.free>=b.niche.ok.total,connected:b.sep,freshOpenMesic:b.niche.mesic.free>a.niche.mesic.free,founderFootprint:b.founderDeciles===a.founderDeciles};
 const detail=v=>({niche:v.niche,qual:v.qual,habitat:v.habitat,freeSpans:v.freeSpans,founderDeciles:v.founderDeciles,viableFounderDeciles:v.viableFounderDeciles,distance:v.distance});
 rows.push({N,seed,arm,checks,ok:Object.values(checks).every(Boolean),source:raw.hash,after:hash(w),budgets:b.budget,original:detail(a),candidate:detail(b),donors:funding,reserved,variation:[b.waterExtent,b.niche.rich.total]});
 }}
const summaries=[];
for(const N of [300,450])for(const arm of ['B','C']){
 const q=rows.filter(v=>v.N===N&&v.arm===arm),values=f=>q.map(f),total=f=>sum(values(f)),range=f=>[Math.min(...values(f)),Math.max(...values(f))];
 const s={N,arm,n:q.length,pass:q.filter(v=>v.ok).length,fails:Object.fromEntries(Object.keys(q[0].checks).map(k=>[k,q.filter(v=>!v.checks[k]).length])),variation:new Set(q.map(v=>v.variation.join(','))).size,founders:total(v=>v.budgets.seeds),waterMoved:total(v=>sum(v.donors.map(d=>d.received)))};
 for(const side of ['original','candidate'])s[side]={suitableFounders:total(v=>v[side].niche.ok.seed),free:total(v=>v[side].niche.ok.free),directShoreFree:total(v=>v[side].niche.shore.free),mesicFree:total(v=>v[side].niche.mesic.free),dry:range(v=>v[side].niche.dry.total),founderDeciles:range(v=>v[side].founderDeciles),supportedFounderDeciles:range(v=>v[side].viableFounderDeciles),freeDeciles:range(v=>v[side].niche.ok.freeDeciles),freeMesicDeciles:range(v=>v[side].niche.mesic.freeDeciles),reachable:total(v=>v[side].distance.filter(([,d])=>d!==null).length),nearestMedian:(()=>{const a=q.flatMap(v=>v[side].distance.map(([,d])=>d).filter(d=>d!==null)).sort((a,b)=>a-b);return a.length?a[Math.floor((a.length-1)/2)]:null})(),minFreeFraction:Math.min(...values(v=>v[side].niche.ok.free/v[side].niche.ok.total))};
 summaries.push(s);console.log('Z2MSUMMARY '+JSON.stringify(s))}
const passed=prior.passed&&rows.every(v=>v.ok)&&summaries.every(v=>v.variation>=3);
console.log('Z2MGATE '+(passed?'PASS':'FAIL'));fs.writeFileSync(process.argv[3],JSON.stringify({passed,summaries,rows},null,2)+'\n');
