// No ticks, native engine calls, parent replacement, post-birth transfer, holdout or publish.
// Both generator modules imported from a separate checkout of the frozen MAP-01 tree.
import assert from 'node:assert/strict';
import {writeFileSync,mkdirSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {generateWetMeadow} from '../frozen/js/worldgen-wet-meadow.mjs';
import {stockMeadow} from '../frozen/js/worldgen-meadow-resources.mjs';
const S={Wall:1,Sand:2,Water:3,Stone:13,Fungus:18,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const sha=b=>createHash('sha256').update(b).digest('hex');
const hash=s=>{let h=2166136261;for(const b of Buffer.from(s))h=Math.imul(h^b,16777619);return h>>>0};
const idx=(w,x,y)=>4*(x*w.n+y), slot=(w,x)=>idx(w,x,w.height[x]-1);
const rec=(w,i)=>Array.from(w.cells.subarray(i,i+4));
const pos=(w,x)=>[x,w.height[x]-1];
const geoBounds=(w)=>{const band=Math.round(.06*w.n);return [[0,w.waterMask.indexOf(1)-1-band],[w.waterMask.lastIndexOf(1)+1+band,w.n-1]];};
function ground(w,x,dep=0){
 const j=x*w.n+w.height[x]+dep,i=4*j;const [id,a,b,stamp]=rec(w,i);
 return [id,id===S.Organic?a&15:b,id===S.Organic?a>>4:a,w.heat[j],b,stamp];
}
function viable(w,x){const [s,h,n,t]=ground(w,x),temp=w.heat[slot(w,x)/4];
 return !w.waterMask[x]&&(s===S.Soil||s===S.Organic)&&h>0&&n>0&&t>0&&temp>=3&&temp<=42;}
const signature=(w,x)=>JSON.stringify([w.height[x],w.heat[slot(w,x)/4],...[0,1,2].map(d=>ground(w,x,d))]);
function pick(w,bank){
 const [lo,hi]=geoBounds(w)[bank],all=[];
 for(let x=lo;x<=hi;x++){
  if(x<1||x>=w.n-1||w.cells[slot(w,x)]!==S.Seed||!viable(w,x))continue;
  const radii=[];
  for(let d=2;d<=12;d++){
   const l=x-d,r=x+d;if(l<lo||r>hi)continue;
   if(!viable(w,l)||!viable(w,r)||signature(w,l)!==signature(w,r))continue;
   if(w.cells[slot(w,l)-4]!==0||w.cells[slot(w,r)-4]!==0)continue; // an additional adjacent air cell over each target
   let steep=false;for(let k=l+1;k<=r;k++)if(Math.abs(w.height[k]-w.height[k-1])>1)steep=true;
   if(steep)continue;const a=w.cells[slot(w,l)],b=w.cells[slot(w,r)];
   if((a===S.Seed&&b===0)||(b===S.Seed&&a===0))radii.push(d);
  }
  all.push({x,radii});
 }
 all.sort((a,b)=>b.radii.length-a.radii.length||Math.abs(2*a.x-lo-hi)-Math.abs(2*b.x-lo-hi)||(bank?b.x-a.x:a.x-b.x));
 const bit=hash(w.seed+'/N1/side/'+['left','right'][bank])&1;
 return {...(all[0]||{x:null,radii:[]}),bank,lo,hi,bit,gap:bit?1:-1,candidates:all.length};
}
function treatment(A,stands,arm,eligible){
 const w={...A,cells:A.cells.slice()},moves=[],planned=[];
 if(eligible)for(const p of stands)for(const [j,d] of p.radii.entries()){
  const l=p.x-d,r=p.x+d,src=A.cells[slot(A,l)]===S.Seed?l:r,empty=src===l?r:l;
  const target=arm==='A'?src:arm==='C'?p.x-p.gap*d:p.x+(j%2===p.bit?p.gap:-p.gap)*d;
  const s=slot(w,src),e=slot(w,empty);assert.deepEqual(rec(w,s),rec(A,s));assert.deepEqual(rec(w,e),rec(A,e));
  assert.equal(A.cells[s],S.Seed);assert.equal(A.cells[e],0);assert.equal(signature(A,src),signature(A,empty));
  assert.equal(Math.abs(src-p.x),Math.abs(target-p.x));assert.equal(Math.abs(src-p.x),d);
  planned.push({bank:p.bank,d,src,target});
  if(target===src)continue;
  w.cells.set(rec(A,e),s);w.cells.set(rec(A,s),e);
  moves.push({bank:p.bank,d,from:pos(A,src),to:pos(A,target),bytes:rec(A,s),substrate:JSON.parse(signature(A,src))});
 }
 return {w,moves,planned};
}
// Reconstruct final arrays WITHOUT using the generator ledger or the planned swap list.
function census(w){
 const counts=Array(256).fill(0),perDepth={},allF0=[],seedQuality=[];
 const l={liquid:0,soilWater:0,minerals:0,organicCells:0,organicWater:0,organicMinerals:0,biologicalWater:0,biologicalMinerals:0,seeds:0,treeSeeds:0,fungi:0};
 const terrain=w.cells.slice(),surface=[];
 for(let x=0;x<w.n;x++){
  let top=null,wet=false;
  for(let y=0;y<w.n;y++){
   const i=idx(w,x,y),id=w.cells[i],a=w.cells[i+1],b=w.cells[i+2];counts[id]++;
   if(id===S.Water){wet=true;l.liquid++;}
   if([S.Soil,S.Organic,S.Stone,S.Wall,S.Sand].includes(id)&&top===null)top=y;
   if(id===S.Soil||id===S.Organic){
    const d=y-top, row=perDepth[d]??=[0,0,0,0];const water=id===S.Soil?b:a&15,food=id===S.Soil?a:a>>4;
    row[0]++;row[1]+=water;row[2]+=food;row[3]+=Number(id===S.Organic);
    if(id===S.Soil){l.soilWater+=water;l.minerals+=food;}else{l.organicCells++;l.organicWater+=water;l.organicMinerals+=food;}
   }
   if([S.Seed,S.Fungus,S.TreeSeed].includes(id)){
    allF0.push([x,y,id,...rec(w,i).slice(1)]);
    l.biologicalWater+=b&15;l.biologicalMinerals+=1+(b>>4);
    l[id===S.Seed?'seeds':id===S.TreeSeed?'treeSeeds':'fungi']++;
    assert.equal(y,w.height[x]-1);seedQuality.push(JSON.stringify([id,rec(w,i),signature(w,x)]));
    if(id===S.Seed)terrain.fill(0,i,i+4); // every non-grass-seed cell (and all ground) remains geolocated
   }
  }
  assert.equal(w.height[x],top);assert.equal(!!w.waterMask[x],wet);
  surface.push([top,...ground(w,x),viable(w,x)]);
 }
 const regions=[];let run;
 for(let x=0;x<=w.n;x++){
  const fits=x<w.n&&viable(w,x)&&[0,S.Seed].includes(w.cells[slot(w,x)]);
  if(run&&(!fits||Math.abs(w.height[x]-w.height[x-1])>1)){
   if(run.hi-run.lo+1>=Math.ceil(.02*w.n)&&run.seeds>0)regions.push(run);
   run=null;
  }
  if(fits){run??={lo:x,hi:x,seeds:0};run.hi=x;run.seeds+=Number(w.cells[slot(w,x)]===S.Seed);}
 }
 const separated=[];for(const reg of regions)if(!separated.length||reg.lo-separated.at(-1).hi-1>=Math.ceil(.025*w.n))separated.push(reg);
 return {allF0,separated,ledger:l,cert:{counts,ledger:l,perDepth,groundAndFixedOrganisms:sha(terrain),surface:sha(JSON.stringify(surface)),heat:sha(Buffer.from(w.heat.buffer)),height:sha(Buffer.from(w.height.buffer)),waterMask:sha(w.waterMask),seedQuality:sha(JSON.stringify(seedQuality.sort())),simulationSeed:w.terrain.simulationSeed},array:sha(w.cells)};
}
// Measure both connected empty runs directly touching the fixed focal seed; the longer is the
// preregistered primary measure. Also publish the orientation-specific run (not a replacement endpoint).
function corridor(w,p){
 if(p.x===null)return null;
 const lengths=[-1,1].map(sign=>{let len=0,last=p.x;
  for(let x=p.x+sign;x>=0&&x<w.n;x+=sign){if(!viable(w,x)||w.cells[slot(w,x)]!==0||Math.abs(w.height[x]-w.height[last])>1)break;len++;last=x;}
  return len;
 });
 return {left:lengths[0],right:lengths[1],longest:Math.max(...lengths),designated:lengths[p.gap===1?1:0]};
}
function verify(A,probe,cA,cNow,stands){
 const {w,moves,planned}=probe;
 assert.deepEqual(cA.cert,cNow.cert);
 const changed=new Set(moves.flatMap(m=>[slot(w,m.from[0]),slot(w,m.to[0])]));
 assert.equal(changed.size,2*moves.length);
 for(let i=0;i<A.cells.length;i+=4){if(!changed.has(i))for(let j=0;j<4;j++)assert.equal(w.cells[i+j],A.cells[i+j]);}
 for(const m of moves){
  assert.deepEqual(rec(w,slot(w,m.to[0])),m.bytes);assert.deepEqual(rec(w,slot(w,m.from[0])),rec(A,slot(A,m.to[0])));
  assert.equal(signature(A,m.from[0]),signature(w,m.to[0]));
 }
 for(const p of stands)if(p.x!==null){
  const y=A.height[p.x]-1;
  for(let x=p.x-1;x<=p.x+1;x++)for(let yy=y-1;yy<=y+1;yy++)assert.deepEqual(rec(w,idx(w,x,yy)),rec(A,idx(A,x,yy)));
  const pairs=planned.filter(v=>v.bank===p.bank);assert.deepEqual(pairs.map(e=>Math.abs(e.src-p.x)),pairs.map(e=>Math.abs(e.target-p.x)));
 }
}
const rows=[];mkdirSync('evidence',{recursive:true});
for(const n of [300,450])for(let k=1;k<=16;k++){
 const seed='rw2-N1-dev-'+String(k).padStart(2,'0');
 const A={...stockMeadow(generateWetMeadow(n,seed,S),n,S),n,seed};
 const stands=[pick(A,0),pick(A,1)],eligible=stands.every(p=>p.radii.length>=2);
 const cA=census(A);assert.deepEqual(cA.ledger,A.ledger);
 const arms={};for(const a of ['A','B','C']){
  const p=treatment(A,stands,a,eligible),cs=census(p.w);verify(A,p,cA,cs,stands);
  if(!eligible||a==='A')assert.equal(cA.array,cs.array);
  arms[a]={array:cs.array,regions:cs.separated,corridors:stands.map(s=>corridor(p.w,s)),moves:p.moves,planned:p.planned,allF0:cs.allF0};
 }
 const reasons=[];
 for(const [i,p] of stands.entries()){
  if(p.radii.length<2)reasons.push('bank'+i+':fewer-than-two-radii');
  if(p.x!==null)for(const control of ['A','B']){
   const delta=arms.C.corridors[i].longest-arms[control].corridors[i].longest;
   if(delta<=0)reasons.push('bank'+i+':C'+(delta===0?'=':'<')+control);
  }
 }
 if(Object.values(arms).some(r=>r.regions.length<2))reasons.push('lost-habitat-regions');
 const success=eligible&&!reasons.length;
 rows.push({n,seed,stands,eligible,success,reasons,stockCertificate:cA.cert,arms});
 console.log('N1_ROW',JSON.stringify({n,seed,eligible,success,reasons,focal:stands.map(p=>p.x),radii:stands.map(p=>p.radii.length),legs:stands.map((p,i)=>['A','B','C'].map(a=>arms[a].corridors[i]?.longest??null)),regions:Object.values(arms).map(a=>a.regions.length),moves:Object.values(arms).map(a=>a.moves.length)}));
}
const summary=[300,450].map(n=>{const rs=rows.filter(w=>w.n===n);const both=rs.filter(w=>w.success).length;return {n,maps:rs.length,eligible:rs.filter(w=>w.eligible).length,both,required:12,pass:both>=12,reasonCounts:rs.flatMap(r=>r.reasons).reduce((c,v)=>(c[v]=(c[v]||0)+1,c),{})};});
writeFileSync('evidence/maps.json',JSON.stringify(rows));writeFileSync('evidence/summary.json',JSON.stringify(summary,null,2));
console.log('N1_SUMMARY',JSON.stringify(summary));console.log('N1_GATE',summary.every(s=>s.pass)?'PASS':'FAIL_STOP_NO_LONG_RUN');
