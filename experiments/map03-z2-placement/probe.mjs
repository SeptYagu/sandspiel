// Isolated placement-only counterfactual; not imported by the game.
import {S, stock, zones} from '../map03-zones-z1/generate.mjs';
import fs from 'node:fs';
import {createHash} from 'node:crypto';
import assert from 'node:assert/strict';
const z1=JSON.parse(fs.readFileSync(process.argv[2]));
const H=w=>{const h=createHash('sha256');for(const a of [w.cells,w.heat,w.height])h.update(new Uint8Array(a.buffer,a.byteOffset,a.byteLength));return h.digest('hex')};
const sum=(a)=>a.reduce((n,v)=>n+v,0);
const eq=(a,b)=>JSON.stringify(a)===JSON.stringify(b);
const keys=['liquid','soilCells','soilWater','minerals','seeds'];
const byRow=(N,seed,arm)=>z1.rows.find(v=>v.N===N&&v.seed===seed&&v.arm===arm);
function scan(w,N) {
 const p=[],c=w.cells,t=w.heat,budget={liquid:0,soilCells:0,soilWater:0,minerals:0,seeds:0};
 for(let i=0;i<c.length;i+=4){if(c[i]===S.Soil){budget.soilCells++;budget.soilWater+=c[i+2];budget.minerals+=c[i+1]}else if(c[i]===S.Water)budget.liquid++;else if(c[i]===S.Seed)budget.seeds++}
 for(let x=0;x<N;x++){
   let y=0;while(y<N&&c[(x*N+y)*4]!==S.Soil)y++;
   assert(y>0&&y<N);assert.equal(y,w.height[x]);
   const i=(x*N+y)*4,s=i-4,seed=c[s]===S.Seed,exposed=c[s]===0||seed,moist=c[i+2],fert=c[i+1];
   const ok=exposed&&moist>0&&fert>0&&t[i/4]>0&&t[s/4]>=3&&t[s/4]<=42;
   const rich=ok&&fert>=6&&moist>=5;
   const shore=ok&&[x-1,x+1].some(k=>k>=0&&k<N&&c[(k*N+y)*4]===S.Water);
   p.push({x,s,y,seed,ok,rich,shore,mesic:ok&&!rich,dry:exposed&&moist<=1,submerged:c[s]===S.Water});
 }
 const hist=(k,how)=>p.filter(v=>v[k]&&(how==='all'||(how==='seed'?v.seed:!v.seed))).length;
 const niches={};for(const k of ['ok','rich','mesic','shore','dry','submerged'])niches[k]={total:hist(k,'all'),seed:hist(k,'seed'),free:hist(k,'free')};
 // Free denotes vacant seed locations only for exposed categories; submerged counts are descriptive, not usable slots.
 let streak=0,maxAdjacent=0;for(const v of p){streak=v.seed?streak+1:0;maxAdjacent=Math.max(streak,maxAdjacent)}
 return {p,budget,niches,occupiedDeciles:new Set(p.filter(v=>v.seed).map(v=>Math.floor(v.x*10/N))).size,maxAdjacent};
}
function place(w,N,a){
 const z={cells:w.cells.slice(),heat:w.heat.slice(),height:w.height.slice()},moves=[];
 const occupied=new Set(a.p.filter(v=>v.seed&&v.ok).map(v=>v.x));
 const vacancies=a.p.filter(v=>!v.seed&&v.ok);
 for(const v of a.p.filter(v=>v.seed&&!v.ok)){
   if(!vacancies.length)break;
   const closest=u=>occupied.size?Math.min(...Array.from(occupied,k=>Math.abs(k-u.x))):N;
   vacancies.sort((u,k)=>closest(k)-closest(u)||Math.abs(u.x-v.x)-Math.abs(k.x-v.x)||u.x-k.x);
   const u=vacancies.shift();assert.deepEqual([...z.cells.slice(u.s,u.s+4)],[0,0,0,0]);
   z.cells.copyWithin(u.s,v.s,v.s+4);z.cells.fill(0,v.s,v.s+4);
   occupied.add(u.x);moves.push([v.x,u.x]);
 }
 return {z,moves};
}
const rows=[],brief=r=>({budget:r.budget,niches:r.niches,occupiedDeciles:r.occupiedDeciles,maxAdjacent:r.maxAdjacent});
for(const N of [300,450])for(let j=1;j<=16;j++){
 const seed='rw2-baseline-'+String(j).padStart(2,'0'),old=stock(N,seed),A=byRow(N,seed,'A');assert.equal(H(old),A.hash);
 for(const arm of ['B','C']){
   const archived=byRow(N,seed,arm),w=zones(N,seed,arm,A.counts),a=scan(w,N);
   assert.equal(H(w),archived.hash);assert.equal(a.niches.ok.seed,archived.suitableFounders);
   const {z,moves}=place(w,N,a),b=scan(z,N);
   const before=new Set(moves.map(x=>x[0])),after=new Set(moves.map(x=>x[1]));
   assert.equal(moves.length,before.size);assert.equal(moves.length,after.size);
   const cells=z.cells.slice();
   for(const [from,to] of moves){const u=a.p[from],v=a.p[to];assert(u.seed&&!u.ok&&b.p[to].seed&&v.ok&&!v.seed);assert.deepEqual([...cells.slice(v.s,v.s+4)],[...w.cells.slice(u.s,u.s+4)]);assert.deepEqual([...cells.slice(u.s,u.s+4)],[0,0,0,0]);cells.copyWithin(u.s,v.s,v.s+4);cells.fill(0,v.s,v.s+4)}
   assert.deepEqual(cells,w.cells);assert.deepEqual(z.heat,w.heat);assert.deepEqual(z.height,w.height);
   const retainedBanks=archived.rich.filter(([x,y,seeded])=>seeded).every(([x,y])=>b.p.slice(x,y+1).some(k=>k.seed));
   const checks={budgets:keys.every(k=>a.budget[k]===b.budget[k]&&b.budget[k]===A.counts[k]&&b.budget[k]===archived.counts[k]),nicheTotal:Object.keys(a.niches).every(k=>a.niches[k].total===b.niches[k].total),topology:archived.conservation&&archived[arm+'sig']&&retainedBanks&&b.niches.dry.total>=.1*N,founderAccess:b.niches.ok.seed===b.budget.seeds&&b.niches.ok.seed===A.suitableFounders,room:2*b.niches.ok.free>=b.niches.ok.total};
   rows.push({N,seed,arm,source:archived.hash,after:H(z),before:brief(a),candidate:brief(b),moves,checks,ok:Object.values(checks).every(Boolean)});
 }
}
const stats=[],range=v=>[Math.min(...v),Math.max(...v)];
for(const N of [300,450])for(const arm of ['B','C']){
 const r=rows.filter(v=>v.N===N&&v.arm===arm), sides={};
 for(const side of ['before','candidate']){
   const n={};for(const k of ['ok','rich','mesic','shore','dry','submerged'])n[k]=Object.fromEntries(['total','free','seed'].map(t=>[t,sum(r.map(v=>v[side].niches[k][t]))]));
   sides[side]={niches:n,occupiedDeciles:range(r.map(v=>v[side].occupiedDeciles)),maxAdjacent:range(r.map(v=>v[side].maxAdjacent))};
 }
 const delta=r.flatMap(v=>v.moves.map(([a,b])=>Math.abs(a-b)));
 const fails=Object.fromEntries(Object.keys(r[0].checks).map(k=>[k,r.filter(v=>!v.checks[k]).length]));
 const openRatio=r.map(v=>v.candidate.niches.ok.free/v.candidate.niches.ok.total);
 const s={N,arm,pass:r.filter(v=>v.ok).length,fails,...sides,moved:delta.length,distanceRange:delta.length?range(delta):[],minOpenRatio:Math.min(...openRatio)};stats.push(s);console.log('Z2SUMMARY '+JSON.stringify(s));
}
const passed=z1.passed&&rows.every(v=>v.ok);
console.log('Z2GATE '+(passed?'PASS':'FAIL'));fs.writeFileSync(process.argv[3],JSON.stringify({z1Passed:z1.passed,passed,stats,rows},null,2)+'\n');
