// Physical basin-pair ranking within the actual old pair's equal-W allowance.
// No new terrain material, no extra W budget or artificial shore wall.
import assert from 'node:assert/strict';
export function balancedPair(v1,n,S,old,remote,heatOffset){
 const {height:h}=v1;
 const dry={...v1,cells:v1.cells.slice(),waterMask:new Uint8Array(n),ledger:{...v1.ledger,liquid:0}};
 let dryW=0;const inc=[0],seedX=[];
 for(let x=0;x<n;x++){
  let add=0;for(let y=0;y<n;y++){
   const k=4*(x*n+y),id=dry.cells[k];
   if(id===S.Water){dry.cells[k]=S.Empty;continue;}
   if(id===S.Seed)seedX.push(x);
   if(id===S.Soil){const v=dry.cells[k+2]-(v1.waterMask[x]?1:0);assert.ok(v>=0&&v<=6);dry.cells[k+2]=v;dryW+=v;add+=6-v;}
  }inc.push(inc.at(-1)+add);
 }
 dry.ledger.soilWater=dryW;
 const common=remote.stock.water;
 if(old.allocation.fallback)return {alias:true,reason:'preserved previous natural fallback',oldRisk:null,newRisk:null};
 assert.equal(old.basins.length,2);assert.ok(common>=old.stock.water);
 const warm=i=>v1.heat[i]+heatOffset>0,soil=i=>i>=0&&i<n*n&&dry.cells[4*i]===S.Soil;
 function rim(a,b,level){
  const first=new Set(),outer=new Set(),side=new Set();
  for(const [x,xx]of [[a,a-1],[b,b+1]])for(let y=level;y<n;y++){
   const i=x*n+y,j=xx*n+y;
   if(y>=h[x]&&!(soil(i)&&warm(i)))continue;
   if(soil(j)&&warm(j)){first.add(j);if(y<h[x])side.add(j);}
  }
  for(const i of first){const x=Math.floor(i/n),y=i%n;for(const [xx,yy]of [[x-1,y],[x+1,y],[x,y-1],[x,y+1]])if(xx>=0&&xx<n&&yy>=0&&yy<n&&(xx<a||xx>b)){
   const j=xx*n+yy;if(soil(j)&&warm(j)&&!first.has(j))outer.add(j);
  }}
  const target=new Set([...first,...outer]);const dose=[...first].reduce((s,i)=>s+Math.max(0,5-dry.cells[4*i+2]),0)+[...outer].reduce((s,i)=>s+Math.max(0,4-dry.cells[4*i+2]),0);
  return {dose,target,first:first.size,outer:outer.size,side:side.size};
 }
 const list=[];
 for(let y=Math.min(...h);y<Math.max(...h);y++){
  let x=0;while(x<n){
   if(h[x]<=y){x++;continue;}const a=x;while(x<n&&h[x]>y)x++;const b=x-1;
   if(a===0||b===n-1||b-a+1<Math.ceil(n*.025))continue;
   const span=h.slice(a,b+1),d=Math.max(...span)-y,vol=span.reduce((s,u)=>s+u-y,0);
   if(d<Math.ceil(n*.008))continue;
   const q=rim(a,b,y);
   list.push({a,b,y,d,vol,wetIncrease:inc[b+1]-inc[a],seedDisplacements:seedX.filter(k=>k>=a&&k<=b).length,...q});
  }
 }
 const space=Math.ceil(n*.06),oldVol=old.stock.liquid;
 const prior=old.basins.map(p=>{const v=list.find(x=>x.a===p.x0&&x.b===p.x1&&x.y===p.level);assert.ok(v&&v.vol===p.area);return v;});
 const ratio=(a,b)=>a.dose*b.vol>=b.dose*a.vol?a:b;
 const ord=(a,b)=>a.dose*b.vol-b.dose*a.vol;
 const risk=p=>{const w=ratio(...p);return {numerator:w.dose,denominator:w.vol,pores:p.map(v=>[v.dose,v.vol,v.first,v.outer,v.side])};};
 const oldRisk=risk(prior);let best=null,eligible=0;
 for(let i=0;i<list.length;i++)for(let j=i+1;j<list.length;j++){
  const a=list[i],b=list[j];if(a.b+space>=b.a&&b.b+space>=a.a)continue;
  const literal=a.vol+b.vol,raw=dryW+literal+a.wetIncrease+b.wetIncrease;
  if(literal<oldVol||raw>common)continue;
  eligible++;const w=ratio(a,b);const combined={dose:a.dose+b.dose,vol:literal};
  const key=[-Math.min(a.vol,b.vol),a.seedDisplacements+b.seedDisplacements,literal-oldVol,common-raw,a.a,b.a,a.y,b.y];
  const lex=(l,r)=>l.some((v,k)=>v<r[k]&&l.slice(0,k).every((x,i)=>x===r[i]));
  if(!best||ord(w,best.w)<0||(ord(w,best.w)===0&&(ord(combined,best.combined)<0||(ord(combined,best.combined)===0&&lex(key,best.key)))))best={pair:[a,b].sort((x,y)=>x.a-y.a),w,combined,key,raw};
 }
 assert.ok(best&&eligible>0,'old prior pair itself must be feasible');
 const {pair,raw}=best,newRisk=risk(pair);
 assert.ok(newRisk.numerator*oldRisk.denominator<=oldRisk.numerator*newRisk.denominator);
 const same=pair.every((p,i)=>p.a===prior[i].a&&p.b===prior[i].b&&p.y===prior[i].y);
 // No geometry gain => exact actual old equal-W remote alias, not an unnecessary new run.
 if(same||newRisk.numerator*oldRisk.denominator===oldRisk.numerator*newRisk.denominator)return {alias:true,reason:'no strict worst physical ratio improvement',oldRisk,newRisk:oldRisk,eligible};
 for(const b of pair)for(let x=b.a;x<=b.b;x++){
  dry.waterMask[x]=1;
  for(let y=b.y;y<h[x];y++){const k=(x*n+y)*4;if(dry.cells[k]===S.Seed){dry.cells[k+1]=dry.cells[k+2]=0;}else assert.equal(dry.cells[k],S.Empty);dry.cells[k]=S.Water;dry.ledger.liquid++;}
  for(let y=h[x];y<n;y++){const k=(x*n+y)*4;if(dry.cells[k]===S.Soil){dry.ledger.soilWater+=6-dry.cells[k+2];dry.cells[k+2]=6;}}
 }
 const displaced=seedX.filter(x=>dry.waterMask[x]);const moves=[];
 for(const from of displaced){
  const available=[...h.keys()].filter(x=>!dry.waterMask[x]&&dry.cells[4*(x*n+h[x]-1)]===S.Empty&&dry.cells[4*(x*n+h[x])]===S.Soil&&dry.cells[4*(x*n+h[x])+1]>0&&dry.cells[4*(x*n+h[x])+2]>0).sort((a,b)=>Math.abs(a-from)-Math.abs(b-from)||a-b);
  assert.ok(available.length);const to=available[0],k=4*(to*n+h[to]-1);dry.cells[k]=S.Seed;dry.cells[k+1]=30;moves.push([from,to]);
 }
 assert.equal(dry.ledger.liquid+dry.ledger.soilWater,raw);
 const wet=[...h.keys()].filter(x=>dry.waterMask[x]),shore=new Set(pair.flatMap(v=>[...v.target]));const dose=common-raw,paid=[];
 const dist=x=>Math.min(...wet.map(y=>Math.abs(x-y)));
 const order=[...h.keys()].filter(x=>!dry.waterMask[x]).sort((a,b)=>dist(b)-dist(a)||a-b);
 let remaining=dose;for(const x of order){if(!remaining)break;for(let y=n-2;y>=h[x]+4;y--){const i=x*n+y,k=4*i;if(!soil(i)||!warm(i)||shore.has(i))continue;const old=dry.cells[k+2],add=Math.min(remaining,6-old);if(add){dry.cells[k+2]+=add;dry.ledger.soilWater+=add;remaining-=add;paid.push([i,old,old+add]);}if(!remaining)break;}}
 assert.equal(remaining,0);assert.equal(dry.ledger.liquid+dry.ledger.soilWater,common);
 return {alias:false,world:dry,pair:pair.map(({a,b,y,d,vol})=>({a,b,y,d,vol})),oldRisk,newRisk,eligible,raw,dose,paid,moves};
}
