// In-silico only. One actually emitted grass seed, no extra seed, no edited substrate.
import assert from 'node:assert/strict';
import {readFileSync,writeFileSync} from 'node:fs';
import {createHash} from 'node:crypto';
import {plan} from './inner-pocket-plan.mjs';
import {retainedBalance} from './parity-split.mjs';
import {traceGrass} from './renewal-trace.mjs';
const [wasm,out,NS,ID,mode]=process.argv.slice(2),n=+NS,id=+ID,CUTOFF=28800,H=48000,DAY=9600;
const archivedText=readFileSync(new URL('./live-shelf-screen.mjs',import.meta.url),'utf8');
const archive=JSON.parse(archivedText.match(/^const finalPins=(\{[^\n]+\});$/m)[1]);
const module=new WebAssembly.Module(readFileSync(wasm)),imports={};
for(const e of WebAssembly.Module.imports(module))(imports[e.module]??={})[e.name]=()=>{throw Error(e.name);};
const w=new WebAssembly.Instance(module,imports).exports;
const hash=b=>createHash('sha256').update(b).digest('hex'),xy=p=>[Math.floor(p/n),p%n];
const range=(p,r)=>{const [x,y]=xy(p),a=[];for(let X=Math.max(0,x-r);X<=Math.min(n-1,x+r);X++)for(let Y=Math.max(0,y-r);Y<=Math.min(n-1,y+r);Y++)a.push(X*n+Y);return a;};
const bed=(b,p)=>{const v=b[p*4],a=b[p*4+1],r=b[p*4+2];return (v===22&&a>0&&r>0)||(v===23&&(a>>4)>0&&(a&15)>0);};
function candidates(b,heat,stamp,start,mirror){
 const [sx]=xy(start),good=[],inert=[];
 for(let x=3;x<n-3;x++){if(Math.abs(x-sx)<4)continue;
   let y=2;while(y<n-2&&![1,13,22,23].includes(b[4*(x*n+y)]))y++;
   const soil=x*n+y,drop=soil-2, air=soil-1;
   if(y>=n-2||[drop,air].some(p=>b[4*p]!==0||stamp[p]!==0)||heat[soil]<=0||heat[air]<3||heat[air]>42)continue;
   if(range(drop,2).some(p=>[11,19].includes(b[p*4])))continue;
   const e={x,y,drop,distance:Math.abs(x-sx),tie:mirror?-x:x,soil:b[soil*4],nutrient:b[soil*4+1],wet:b[soil*4+2],t:heat[air]};
   if(bed(b,soil))good.push(e);else if(b[soil*4]===13)inert.push(e);
 }
 good.sort((a,b)=>a.distance-b.distance||a.tie-b.tie);
 const g=good[0]??null;if(g)inert.sort((a,b)=>Math.abs(g.distance-a.distance)-Math.abs(g.distance-b.distance)||a.tie-b.tie);
 return {good:g,inert:inert[0]??null};
}
function run(mirror,arm){
 const {world,pocket,summary}=plan(n,id,mirror);assert.ok(summary.eligible);
 const {site}=summary,{out:cells}=retainedBalance(n,pocket,world.g,mirror,true),root=site.x*n+site.rootY;
 const u=w.universe_new(n,n);
 const vec=k=>{const [p,l]=w['universe_'+k](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,l))}finally{w.__wbindgen_free(p,l*4,4)}};
 const cs=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
 const bs=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
 const ts=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
 let founder=null,f0loss=null,first=null,choices=null,receipt=null,tr=null,priorSeed=false,pre=null,check={};
 let bedAtLast=false; const negative={},source=traceGrass(n,site);
 try{
  w.universe_reset(u);w.universe_seed_initial_simulation(u,0x4d415000+id);cs().set(cells);ts().fill(19);
  w.universe_paint(u,site.x,site.releaseY,1,19);
  for(let t=0;t<=H;t++){
   const b=cs(),birth=bs();
   if(!founder&&priorSeed&&b[4*root]===11&&b[4*(root+1)]===22&&birth[root]===Math.floor(t/1200)+1){
     let matches=0;for(let j=0;j<birth.length;j++)if(b[4*j]===11&&birth[j]===birth[root])matches++;
     assert.equal(matches,1,'ambiguous F0');founder={x:site.x,y:site.rootY,tick:t,stamp:birth[root]};
   }
   if(founder&&f0loss===null&&(b[4*root]!==11||birth[root]!==founder.stamp))f0loss=t;
   priorSeed=b[4*root]===19&&birth[root]===1;
   if(!first&&t<=CUTOFF){
    source.observe(t,b,birth,founder);
    if(t>=4800&&t%8===0){
     const traces=source.result(t).records;
     if(traces.length){
      const z=traces[0];first={...z.born,stamp:z.birthStamp};const p=first.p;assert.equal(t,first.tick);assert.equal(b[4*p],19);assert.equal(birth[p],first.stamp);
      choices=candidates(b,ts(),birth,p,mirror);
      pre={cells:hash(b),stamps:hash(new Uint8Array(birth.buffer,birth.byteOffset,birth.byteLength)),rng:vec('simulation_random_state')};
      const target=arm==='native'?null:choices[arm];
      if(arm==='native'||(choices.good&&choices.inert)){
       const to=target?.drop??p,old=Array.from(cs().slice(4*p,4*p+4)),fromStamp=bs()[p];
       if(to!==p){
        const left=cs().slice(4*to,4*to+4);assert.equal(left[0],0);assert.equal(bs()[to],0);
        const ledger0=vec('ecology_water_ledger'),stats0=vec('ecology_stats');
        const current=cs(),st=bs();current.set(old,4*to);current.set(left,4*p);st[to]=fromStamp;st[p]=0;
        assert.deepEqual(vec('ecology_water_ledger'),ledger0);assert.deepEqual(vec('ecology_stats'),stats0);
        assert.deepEqual(vec('simulation_random_state'),pre.rng);
       }
       receipt={assisted:to!==p,from:p,to,stamp:fromStamp,cell:old};
       tr={p:to,stamp:fromStamp,priorOthers:range(to,2).some(k=>k!==to&&cs()[4*k]===19),near:null,land:null,germ:null,loss:null,ambiguity:null,established:null};
      }else negative.unpairedReceiver=true;
     }
    }
   }else if(tr&&t>first.tick){
    if(tr.germ!==null){
     const g=tr.germ;if(tr.loss===null){if(b[4*g.p]!==11||birth[g.p]!==g.stamp)tr.loss=t;else if(t-g.tick===DAY)tr.established=t;}
    }else if(tr.ambiguity===null){
     const p=tr.p,neighbors=range(p,2),matches=neighbors.filter(k=>b[4*k]===19&&birth[k]===tr.stamp);
     if(matches.length===1&&!tr.priorOthers){
      const q=matches[0];const y=q%n;
      if(y<n-1&&bed(b,q+1)){
       tr.near??={tick:t,p:q};
       if(q===p)tr.land??={tick:t,p:q};
      }
      tr.p=q;tr.priorOthers=range(q,2).some(k=>k!==q&&b[4*k]===19);
     }else if(!matches.length&&!tr.priorOthers&&tr.near&&p!==root&&p%n<n-1&&bedAtLast&&b[4*p]===11&&birth[p]===Math.floor(t/1200)+1&&t%8===0){
      tr.germ={tick:t,p,stamp:birth[p]};
     }else{tr.ambiguity={tick:t,reason:(matches.length>1||tr.priorOthers)?'ambiguous seed identity':'left track, parked or other disappearance'};}
    }
   }
   if(tr)bedAtLast=tr.p%n<n-1&&bed(cs(),tr.p+1);
   if([9600,19200,28800,38400,H].includes(t)){
    const water=vec('ecology_water_ledger');assert.equal(water.reduce((a,b)=>a+b,0),world.budget.liquid+world.budget.soilWater);
    check[t]={hash:hash(cs()),founderSurvives:!!founder&&f0loss===null,water:water.reduce((a,b)=>a+b,0)};
   }
   if(t===28800&&mode==='normal'&&arm==='native'&&archive[[n,id,+mirror].join('/')]){
     const pin=archive[[n,id,+mirror].join('/')][1];assert.equal(check[t].hash,pin[0]);assert.equal(check[t].founderSurvives,pin[5]);
   }
   if(t!==H)w.universe_tick(u);
  }
  return {n,id,mirror,mode,arm,founder,f0loss,first,choices,pre,receipt,negative,track:tr,check,censored:!!tr?.germ&&tr.germ.tick>H-DAY&&tr.established===null&&tr.loss===null};
 }finally{w.__wbg_universe_free(u,0);}
}
const rows=[];
for(const mirror of [false,true]){
 const v=['native','inert','good'].map(a=>run(mirror,a));
 for(const alt of v.slice(1)){
  assert.deepEqual(alt.first,v[0].first);assert.deepEqual(alt.choices,v[0].choices);assert.deepEqual(alt.pre,v[0].pre);
  if(!alt.receipt||!alt.receipt.assisted)assert.deepEqual(alt.check,v[0].check);
 }
 rows.push(v);console.log('MAP_NURSERY '+JSON.stringify(v.map(r=>({n,id,mirror,mode,arm:r.arm,eligible:!!r.receipt,born:!!r.first,land:r.track?.land,germ:r.track?.germ,established:r.track?.established,f0:r.check[H].founderSurvives}))));
}
writeFileSync(out,JSON.stringify(rows)+'\n');
