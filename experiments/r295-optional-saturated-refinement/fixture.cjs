'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const [file,mode,out]=process.argv.slice(2);assert(['prior-off','prior-broad','off','broad','refined'].includes(mode));
const active=['prior-broad','broad','refined'].includes(mode),refined=mode==='refined';const mod=new WebAssembly.Module(fs.readFileSync(file));
const im=WebAssembly.Module.imports(mod),ex=WebAssembly.Module.exports(mod),imports={};
for(const {module:ns,name,kind}of im){assert.equal(kind,'function');(imports[ns]??={})[name]=()=>{throw Error('unexpected host call '+name);};}
const w=new WebAssembly.Instance(mod,imports).exports;
const vec=(u,n,a=[])=>{const [p,l]=w['universe_'+n](u,...a);try{return Array.from(new Uint32Array(w.memory.buffer,p,l));}finally{w.__wbindgen_free(p,l*4,4);}};
const results=[],N=12,x=4,y=2,i=x*N+y,src=i-1,gap=(x+1)*N+y-1,bed=(x+1)*N+5,side=(x+2)*N+4,left=x*N+4,t=77920;
assert.equal((Math.floor(t/8)+x*13)%192,0);assert.equal((x+Math.floor(t/9600))%4,0);assert.equal(t%8,0);
const stamp=t=>Math.floor(t/1200)%65535+1;
for(const [name,bedN,bedW,right,age,capW,expected]of [
 ['nutrient-bed',4,2,0,8,2,true],['last-mineral-left',1,2,0,8,2,true],
 ['last-mineral-isolated',1,2,0,8,2,false],['last-mineral-right',1,2,1,8,2,true],
 ['dry-bed',4,0,0,8,2,false],['fresh-cap',4,2,0,0,2,false],
 ['young-unsaturated',4,2,0,3,2,true],['young-saturated',4,2,0,3,6,!refined],
 ['older-saturated',4,2,0,4,6,true],['young-carried-dry',4,2,0,1,0,true],
]){
 const u=w.universe_new(N,N);
 try{
  w.universe_reset(u);w.universe_restore_simulation_ticks(u,t-1);w.universe_restore_simulation_random_state(u,16,0,0);w.universe_confirm_calm_wind(u);
  const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),N*N*4);
  const heat=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),N*N);
  const births=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),N*N);
  const set=(p,k,a=0,b=0)=>cells().set([k,a,b,0],4*p);
  for(let j=0;j<N*N;j++)set(j,1);
  set(x*N,0);for(let yy=0;yy<5;yy++)set((x+1)*N+yy,0);
  set(i,11,95,2);set(i+1,11,50,0);set(src,19,26,16+capW);
  set(left,22,name==='last-mineral-left'?4:0,2);set(bed,22,bedN,bedW);
  if(right)set(side,22,4,2);
  heat().fill(18);births()[i]=births()[i+1]=stamp(t-8*9600);births()[src]=stamp(t-age*1200);
  const initial=vec(u,'ecology_stats').slice(25,27),oldStamp=births()[src],before=vec(u,'grass_seed_birth_observation')[2];
  assert(w.universe_daylight(u)>=35);
  w.universe_tick(u);assert.equal(w.universe_simulation_ticks(u),t);
  const state=p=>Array.from(cells().slice(p*4,p*4+3));
  const moved=state(gap)[0]===19&&state(i)[0]===19&&state(src)[0]===0;
  assert.equal(moved,active&&expected,mode+' '+name+' '+JSON.stringify([state(src),state(i),state(gap),state(bed),state(left),state(side)]));
  assert.deepEqual(vec(u,'ecology_stats').slice(25,27),initial);
  if(moved){assert.equal(births()[gap],oldStamp);assert.equal(births()[i],stamp(t));assert.equal(vec(u,'grass_seed_birth_observation')[2],before+1);}
  else{assert.equal(state(src)[0],19);assert.equal(births()[src],oldStamp);assert.equal(state(i)[0],11);}
  results.push({name,age,capW,moved,source:state(src),crown:state(i),target:state(gap),bed:state(bed),left:state(left),right:state(side),oldStamp,sourceStamp:births()[src],crownStamp:births()[i],gapStamp:births()[gap],initial,final:vec(u,'ecology_stats').slice(25,27)});
 }finally{w.__wbg_universe_free(u,0);}
}
fs.writeFileSync(out,JSON.stringify({mode,active,refined,imports:im,exports:ex,results},null,2)+'\n');
console.log('Actual full-WASM tick, ten true physical crown contexts, source/birth/resource and exact ABI',mode);
