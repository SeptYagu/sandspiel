import assert from "node:assert/strict";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";

export const species={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23};
function stream(s) {
  // An independent deterministic terrain-only stream; the stock game's
  // evolution RNG is returned unaltered. Never used during gameplay.
  let h=2166136261;
  for(const x of new TextEncoder().encode(s+"/finite-runoff-v0"))h=Math.imul(h^x,16777619)>>>0;
  return ()=>{h=(Math.imul(1664525,h)+1013904223)>>>0;return h/4294967296;};
}
function ordered(lo,hi) {
  const center=(lo+hi-1)/2;
  return Array.from({length:hi-lo},(_,i)=>lo+i).sort((a,b)=>Math.abs(a-center)-Math.abs(b-center)||a-b);
}
export function stock(n,seed,season){return generateNewWorld(n,seed,"grassland",species,season);}
export function runoff(n,seed,season) {
  const v=stock(n,seed,season);
  const r=stream(seed),sign=r()<.5?1:-1;
  const map=z=>sign===1?z:n-1-z;
  const head0=Math.round((.177+.039*r())*n);
  const headN=Math.round((.068+.021*r())*n);
  const head1=head0+headN;
  const tail0=Math.round((.682+.036*r())*n);
  const tailN=Math.round((.122+.024*r())*n);
  const tail1=tail0+tailN;
  const hLine=Math.round((.404+.028*r())*n);
  const tLine=hLine+Math.round((.196+.032*r())*n);
  const gates=[head1+Math.round((tail0-head1)*.32),head1+Math.round((tail0-head1)*.68)];
  const water=v.ledger.liquid;
  assert(water>=2*(headN+tailN),"opening water does not fund two real surfaces");
  const headW=Math.max(2*headN,Math.min(water-2*tailN,Math.round((.29+.055*r())*water)));
  const tailW=water-headW;
  const cells=new Uint8Array(v.cells.length), height=new Int16Array(n),wet=new Uint8Array(n);
  const idx=(x,y)=>(x*n+y)*4;
  const lens=new Map();
  for(const [lo,hi,line,V] of [[head0,head1,hLine,headW],[tail0,tail1,tLine,tailW]]) {
     const len=hi-lo, d=Math.floor(V/len),rem=V%len,more=new Set(ordered(lo,hi).slice(0,rem));
     for(let a=lo;a<hi;a++)lens.set(a,{line,top:line+d+Number(more.has(a))});
  }

  const donors=[],receivers=[],originalSeeds=[];
  let oldSoil=0,newSoil=0;
  const shoulder=Math.max(8,Math.round(.033*n));
  for(let a=0;a<n;a++){
    const x=map(a),old=v.height[x],pool=lens.get(a);
    let top;
    if(pool)top=pool.top;
    else if(a<head0)top=hLine-2-Math.round((head0-1-a)/(head0-1)*.045*n)+Math.round(1.5*Math.sin(a*.2));
    else if(a<tail0) top=hLine+1+Math.floor((tLine-hLine-1)*(a-head1)/(tail0-head1-1));
    else top=tLine-2-Math.round((a-tail1)/Math.max(1,n-1-tail1)*.042*n)+Math.round(1.5*Math.sin(a*.16));
    assert(top>=8&&top<n-3);
    height[x]=top;
    const seedAt=idx(x,old-1);
    if(v.cells[seedAt]===species.Seed)originalSeeds.push({a,bytes:v.cells.slice(seedAt,seedAt+4)});
    let y=old,to=top;
    while(y<n-1&&v.cells[idx(x,y)]===species.Soil){
       assert(to<n-1,"translated soil outside terrain");
       const i=idx(x,to),j=idx(x,y);
       cells.set(v.cells.subarray(j,j+4),i);
       const within=a>=head0-shoulder&&a<tail1+shoulder;
       if(within&&to-top<2&&cells[i+2]<6)receivers.push(i);
       if(!within&&to-top>=12&&cells[i+2]>2)donors.push(i);
       y++;to++;oldSoil++;newSoil++;
    }
    assert(to-top>=3);
    for(;to<n-1;to++)cells[idx(x,to)]=species.Stone;
    cells[idx(x,n-1)]=species.Wall;
    if(pool){wet[x]=1;for(let b=pool.line;b<top;b++)cells[idx(x,b)]=species.Water;}
  }
  assert(oldSoil===newSoil&&originalSeeds.length===v.ledger.seeds);
  let paid=0,j=0,donorW=0;
  for(const i of donors)donorW+=cells[i+2]-2;
  const initialNeed=receivers.reduce((sum,i)=>sum+6-cells[i+2],0);
  assert(donorW>=initialNeed,"finite natural deep water insufficient");
  for(const i of receivers){
     while(cells[i+2]<6){
        while(cells[donors[j]+2]===2)j++;
        const k=donors[j];assert(k!==undefined&&cells[k+2]>2);
        cells[k+2]--;cells[i+2]++;paid++;
     }
  }
  assert(paid===initialNeed);
  for(const i of donors)assert(cells[i+2]>=2);

  // Two independently spaced live starting sites, not a population boost.
  // Consume actual stock seed bytes and preserve original count/mineral.
  const seedsUsed=new Set(), spots=new Set();
  function viable(a){if(a<1||a>=n-1||a===head1||lens.has(a)||spots.has(a))return false;
    const x=map(a),i=idx(x,height[x]);return cells[i]===species.Soil&&cells[i+1]>0&&cells[i+2]>=3&&cells[i-4]===species.Empty;}
  function place(o,a){
    assert(viable(a));const x=map(a);cells.set(o.bytes,idx(x,height[x]-1));seedsUsed.add(o.a);spots.add(a);
  }
  const habitats=[[head0-shoulder,head0-1],[tail1,Math.min(n-1,tail1+shoulder)]];
  for(const [lo,hi] of habitats) {
     const width=hi-lo;assert(width>=7);
     for(const a of [lo+1,lo+Math.floor(width/2),hi-2]){
       const o=originalSeeds.filter(x=>!seedsUsed.has(x.a)).sort((p,q)=>Math.abs(a-p.a)-Math.abs(a-q.a)||p.a-q.a)[0];
       assert(o);place(o,a);
     }
  }
  for(const o of originalSeeds){
    if(seedsUsed.has(o.a))continue;
    const pool=Array.from({length:n},(_,a)=>a).filter(viable);
    pool.sort((a,b)=>Math.abs(a-o.a)-Math.abs(b-o.a)||a-b);
    assert(pool.length);place(o,pool[0]);
  }
  const ledger={liquid:0,soilWater:0,minerals:0,seeds:0};
  for(let i=0;i<cells.length;i+=4){
    if(cells[i]===species.Water)ledger.liquid++;
    if(cells[i]===species.Seed)ledger.seeds++;
    if(cells[i]===species.Soil){ledger.minerals+=cells[i+1];ledger.soilWater+=cells[i+2];}
  }
  assert.deepEqual(ledger,v.ledger);
  return {cells,heat:v.heat.slice(),height,waterMask:wet,ledger,openingTicks:v.openingTicks??0,
    terrain:{...v.terrain,independentResearchProfile:"finite-runoff-candidate-v0"},
    audit:{sign,head0,head1,tail0,tail1,hLine,tLine,gates,headW,tailW,water,paid,donorW,habitats,
           historicSoil:v.ledger.soilWater,oldSoil,newSoil}};
}

