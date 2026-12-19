import {stock,zones,S} from './generate.mjs';
import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import fs from 'node:fs';
const digest=w=>{const h=createHash('sha256');for(const v of [w.cells,w.heat,w.height])h.update(new Uint8Array(v.buffer,v.byteOffset,v.byteLength));return h.digest('hex')};
const keys=['liquid','soilCells','soilWater','minerals','seeds'];
function scan(w,N){
 const {cells:c,heat}=w, per=[], counts={liquid:0,soilCells:0,soilWater:0,minerals:0,seeds:0};
 const idx=(x,y)=>(x*N+y)*4;
 for(let x=0;x<N;x++){
   let sy=-1,wl=-1,liq=0,seedCount=0;
   for(let y=0;y<N;y++){
     const i=idx(x,y),id=c[i];
     if(id===S.Wall){assert.equal(y,N-1);continue}if(y===N-1)assert.fail('bottom wall missing');
     if(!id){assert.equal(sy,-1);continue}
     if(id===S.Soil){if(sy<0)sy=y;counts.soilCells++;counts.minerals+=c[i+1];counts.soilWater+=c[i+2];assert(c[i+1]<=7&&c[i+2]<=6)}
     else if(id===S.Seed){assert.equal(sy,-1);assert.equal(c[i+4],S.Soil);assert.deepEqual(Array.from(c.subarray(i+1,i+4)),[30,0,0]);counts.seeds++;seedCount++}
     else if(id===S.Water){assert.equal(sy,-1);if(wl<0)wl=y;assert.equal(y,wl+liq);liq++;counts.liquid++}
     else assert.equal(id,S.Stone);
   }
   assert(sy>0);if(liq)assert.equal(wl+liq,sy);
   const i=idx(x,sy),air=c[i-4]===0||c[i-4]===S.Seed;
   const candidate=air&&c[i+1]>0&&c[i+2]>0&&heat[i/4]>0&&heat[i/4-1]>=3&&heat[i/4-1]<=42;
   per.push({sy,wl,liq,candidate,rich:candidate&&c[i+1]>=6&&c[i+2]>=5,dry:air&&c[i+2]<=1,seed:seedCount>0,waterContact:false});
 }
 // Independent 4-connected water inspection: each column has exactly one interval tested above.
 const basins=[];
 for(let x=0;x<N;x++)if(per[x].liq){
   const a=x,level=per[x].wl;while(x+1<N&&per[x+1].liq&&Math.max(per[x].wl,per[x+1].wl)<Math.min(per[x].sy,per[x+1].sy)){x++;assert.equal(per[x].wl,level,'one connected surface must be horizontal')}
   assert(a>0&&x<N-1);assert(per[a-1].sy<=level&&per[x+1].sy<=level,'uncontained waterline');
   basins.push({left:a,right:x,level});
 }
 for(let x=0;x<N;x++)if(per[x].candidate)for(const k of [x-1,x+1])if(k>=0&&k<N&&c[idx(k,per[x].sy)]===S.Water)per[x].waterContact=true;
 const gather=prop=>{
   const spans=[];for(let x=0;x<N;x++)if(per[x][prop]){
     const start=x;while(x+1<N&&per[x+1][prop]&&Math.abs(per[x+1].sy-per[x].sy)<=1)x++;
     const row=per.slice(start,x+1);spans.push({a:start,b:x,w:x-start+1,seeded:row.some(p=>p.seed),touch:row.some(p=>p.waterContact)});
   }return spans;
 };
 const all=gather('candidate'),rich=gather('rich');
 const qualified=all.filter(p=>p.w>=Math.ceil(N*.02)&&p.seeded);
 const separated=qualified.some((a,i)=>qualified.slice(i+1).some(b=>b.a-a.b-1>=Math.ceil(N*.025)));
 const compact=z=>z.map(p=>[p.a,p.b,Number(p.seeded),Number(p.touch)]);
 const suitableFounders=per.filter(p=>p.seed&&p.candidate).length;
 return {counts,basins,qual:compact(qualified),rich:compact(rich),separated,
 richSeededTouch:rich.filter(p=>p.w>=Math.ceil(.02*N)&&p.seeded&&p.touch).length,
 longest:Math.max(0,...rich.map(p=>p.w)),dry:per.filter(p=>p.dry).length,suitableFounders,
 wetExtent:per.filter(p=>p.liq).length,actualRich:per.filter(p=>p.rich).length,shoreContact:per.filter(p=>p.waterContact).length,
 supportedEligible:per.filter(p=>p.candidate).length};
}
const rows=[];
for(const N of [300,450])for(let seq=1;seq<=16;seq++){
 const seed='rw2-baseline-'+String(seq).padStart(2,'0');
 const old=stock(N,seed),baseline=scan(old,N);
 for(const [k,v] of Object.entries(old.ledger))assert.equal(baseline.counts[k],v);
 for(const arm of ['A','B','C']){
   const w=arm==='A'?old:zones(N,seed,arm,baseline.counts),m=arm==='A'?baseline:scan(w,N);
   const budgetMatch=keys.every(k=>m.counts[k]===baseline.counts[k]);
   const conservation=budgetMatch&&m.separated&&m.richSeededTouch>=2&&m.dry>=.10*N;
   const c=m.basins.length, distinct=new Set(m.basins.map(b=>b.level)).size;
   const Bsig=c===1&&m.longest>=.085*N&&m.longest<=.165*N;
   const Csig=c===2&&distinct===2&&m.longest>=.025*N&&m.longest<=.075*N;
   rows.push({N,seed,arm,hash:digest(w),...m,budgetMatch,conservation,Bsig,Csig});
 }
}
const summaries=[],range=a=>[Math.min(...a),Math.max(...a)];let passed=true;
for(const N of [300,450])for(const arm of ['A','B','C']){
 const r=rows.filter(v=>v.N===N&&v.arm===arm);
 const variations=new Set(r.map(v=>v.wetExtent+','+v.actualRich)).size;
 const b=r.filter(v=>v.Bsig).length,c=r.filter(v=>v.Csig).length,ok=r.filter(v=>v.conservation).length;
 const a={N,arm,n:r.length,exactBudget:r.filter(v=>v.budgetMatch).length,allStatic:ok,Bsig:b,Csig:c,extentPairs:variations,
 basins:range(r.map(v=>v.basins.length)),longest:range(r.map(v=>v.longest)),seededTouch:range(r.map(v=>v.richSeededTouch)),
 dry:range(r.map(v=>v.dry)),eligible:range(r.map(v=>v.supportedEligible)),eligibleFounders:r.reduce((s,v)=>s+v.suitableFounders,0),founders:r.reduce((s,v)=>s+v.counts.seeds,0)};
 if(arm!=='A'&&(ok!==16||variations<3||(arm==='B'?b:c)<14))passed=false;
 summaries.push(a);console.log('Z1SUMMARY '+JSON.stringify(a));
}
console.log('Z1GATE '+(passed?'PASS':'FAIL'));
fs.writeFileSync(process.argv[2],JSON.stringify({passed,summaries,rows},null,2)+'\n');
