'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs');
const [file,mode,out]=process.argv.slice(2);assert(['off','on','prior-off'].includes(mode));
const mod=new WebAssembly.Module(fs.readFileSync(file)),imports={},im=WebAssembly.Module.imports(mod),ex=WebAssembly.Module.exports(mod);
for(const {module:ns,name,kind}of im){assert.equal(kind,'function');(imports[ns]??={})[name]=()=>{throw Error('unexpected host '+name);};}
const w=new WebAssembly.Instance(mod,imports).exports,N=9,x=4,y=3,i=x*N+y,j=i+1,floor=j+1,t=9600;
const vec=(u,n,a=[])=>{const [p,l]=w['universe_'+n](u,...a);try{return Array.from(new Uint32Array(w.memory.buffer,p,l));}finally{w.__wbindgen_free(p,l*4,4);}};
const stamp=t=>Math.floor(t/1200)%65535+1, results=[];
for(const [kind,seedW,m,ww,solid,open]of [['wet',2,1,1,22,true],['drier',1,1,1,22,true],['dry',0,1,1,22,true],['hydrated',4,1,1,22,true],['mineral',4,2,1,22,true],['water',4,1,2,22,true],['organic-floor',4,1,1,23,true],['sealed',4,1,1,22,false]]){
 const u=w.universe_new(N,N);try{
  w.universe_reset(u);w.universe_restore_simulation_ticks(u,t-1);w.universe_restore_simulation_random_state(u,1,0,0);w.universe_confirm_calm_wind(u);
  const c=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),N*N*4);const heat=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),N*N);const birth=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),N*N);
  const set=(p,k,a=0,b=0)=>c().set([k,a,b,0],4*p);for(let k=0;k<N*N;k++)set(k,1);
  if(open)set(j-N,0);set(i,19,30,seedW);set(j,23,16*m+ww,27);set(floor,solid,solid===22?4:16,solid===22?3:0);
  heat().fill(18);birth()[i]=stamp(t-1200);const initial=vec(u,'ecology_stats').slice(25,27),obs=vec(u,'grass_germination_observation');
  w.universe_tick(u);assert.equal(w.universe_simulation_ticks(u),t);
  const moved=mode==='on'&&['wet','hydrated'].includes(kind),root=moved?j:i,old=moved?i:j;
  let st=p=>Array.from(c().slice(p*4,p*4+3));let end=vec(u,'ecology_stats').slice(25,27),after=vec(u,'grass_germination_observation');
  assert.deepEqual(end,initial);assert.equal(after[2],obs[2]+1);
  assert.deepEqual(st(root),[11,55,17+seedW],mode+' '+kind+' '+JSON.stringify([st(i),st(j),st(floor)]));
  assert.deepEqual(st(old),[23,16*(m-1)+ww-1,27]);assert.equal(birth()[root],stamp(t));assert.equal(birth()[old],0);
  assert.deepEqual(st(floor),[solid,solid===22?4:16,solid===22?3:0]);
  results.push({kind,seedW,m,ww,solid,open,moved,source:st(i),bed:st(j),floor:st(floor),lateral:st(j-N),sourceStamp:birth()[i],bedStamp:birth()[j],initial,end,obs:after[2],cells:Array.from(c()),births:Array.from(birth()),heat:Array.from(heat())});
 }finally{w.__wbg_universe_free(u,0);}
}
fs.writeFileSync(out,JSON.stringify({mode,imports:im,exports:ex,results},null,2)+'\n');console.log('Full real WASM germination: eight actual physical contexts, resources, age and ABI',mode);
