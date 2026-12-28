// Exact real non-test WASM, no lifetime Trial or fabricated inputs.
// Restore two already-active physical layer checkpoints; full ordinary
// state/Bank/graph daily outputs are retained for independent actual comparison.
const fs=require('node:fs'),path=require('node:path'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const [wasmPath,opening,out,expected]=process.argv.slice(2);assert(wasmPath&&opening&&out&&/^[0-9a-f]{64}$/.test(expected));
const sha=b=>crypto.createHash('sha256').update(b).digest('hex'),shaJSON=v=>sha(JSON.stringify(v));
const wasm=fs.readFileSync(wasmPath);assert.equal(sha(wasm),expected);
const meta=JSON.parse(fs.readFileSync(path.join(opening,'opening.json')));
const {n,start,normalExpiry:deadline}=meta,nn=n*n;assert.equal(n,300);assert.equal(start,1199);assert.equal(deadline,331200);
const moduleW=new WebAssembly.Module(wasm),imports={};
for(const {module,name,kind}of WebAssembly.Module.imports(moduleW)){assert.equal(kind,'function');(imports[module]??={})[name]=()=>{throw Error('unexpected WASM import '+name)}}
const e=new WebAssembly.Instance(moduleW,imports).exports;
const required=['activate_quarter_bank_research','quarter_bank_research_active','quarter_bank_research_checkpoint','restore_quarter_bank_research_checkpoint'];
for(const x of required)assert.equal(typeof e['universe_'+x],'function');
const fn=(name,u,...v)=>e['universe_'+name](u,...v);
function vector(u,name,signed=false){const [p,l]=fn(name,u);try{return Array.from(new(signed?Int32Array:Uint32Array)(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4)}}
function putVector(u,name,words){const bytes=words.length*4,p=e.__wbindgen_malloc(bytes,4);new Uint32Array(e.memory.buffer,p,words.length).set(words);return fn(name,u,p,words.length)}
function view(u,name,bytes){return new Uint8Array(e.memory.buffer,fn(name,u),bytes)}
function bin(name){const b=fs.readFileSync(path.join(opening,name+'.bin'));assert.equal(b.length,meta.files[name].bytes);assert.equal(sha(b),meta.files[name].sha256);return b}
function startWorld(){
 const u=fn('new',n,n);fn('seed_initial_simulation',u,meta.simulationSeed);fn('restore_simulation_ticks',u,start);
 for(const [name,method,count]of [['cells','cells',4],['birth','birth_stamps',2],['temperature','temperatures',2],['wind','winds',4],['burn','burns',4]])view(u,method,count*nn).set(bin(name));
 fn('restore_simulation_random_state',u,...meta.rng);
 assert.equal(putVector(u,'restore_weather_checkpoint',meta.weather),1);
 assert.equal(fn('quarter_bank_research_active',u),0);assert.deepEqual(vector(u,'quarter_bank_research_checkpoint'),[]);
 assert.equal(putVector(u,'restore_quarter_bank_research_checkpoint',[]),0);
 const physical=snapshot(u);
 assert.equal(physical.cellsSha,meta.opening);assert.equal(physical.birthSha,meta.birthOpening);
 for(const name of ['seed','germ','birth','death','arrivals','shared','water','minerals'])assert.deepEqual(physical[name],meta.observations[name],name);
 assert.deepEqual(physical.rng,meta.rng);assert.deepEqual(physical.weather,meta.weather);assert.deepEqual(physical.stats.slice(25,27),meta.stock);
 return u;
}
function snapshot(u){
 const a={tick:fn('simulation_ticks',u)};
 for(const [name,method,count]of [['cellsSha','cells',4],['birthSha','birth_stamps',2],['temperatureSha','temperatures',2],['windSha','winds',4],['burnSha','burns',4]])a[name]=sha(view(u,method,count*nn));
 for(const [name,method]of [['rng','simulation_random_state'],['weather','weather_checkpoint'],['stats','ecology_stats'],['water','ecology_water_ledger'],['minerals','ecology_mineral_ledger'],['seed','grass_seed_birth_observation'],['germ','grass_germination_observation'],['birth','animal_birth_observation'],['death','animal_death_observation'],['arrivals','natural_colony_arrivals'],['shared','shared_bed_checkpoint']])a[name]=vector(u,method,name==='weather');
 return a;
}
const u64=(a,i)=>{const n=a[i]+a[i+1]*4294967296;assert(Number.isSafeInteger(n));return n};
function state(u,physical){
 const words=vector(u,'quarter_bank_research_checkpoint');assert(words.length>=33);
 assert.equal(words[0],0x51423101);assert.equal(21+words[1]+words[2],words.length);
 const bankWords=words.slice(21,21+words[1]),graphWords=words.slice(21+words[1]),counters=Array.from({length:7},(_,i)=>u64(words,3+2*i)),stock=[u64(words,17),u64(words,19)];
 assert.equal(bankWords.length%5,0);let live=0,w=0,q=0,last=-1;
 for(let i=0;i<bankWords.length;i+=5){
  const [idx,flags,born,mineral,water]=bankWords.slice(i,i+5);assert(idx>last&&idx<4*nn);last=idx;q+=mineral;w+=water;
  if(flags){assert.equal(flags>>>16,1);assert(born<=physical.tick);assert((flags&255)>=12&&(flags&255)<=100);assert(((flags>>>8)&255)<=1);live++;q++;w+=(flags>>>8)&255;}else{assert.equal(born,0);assert(mineral||water);}
 }
 assert.equal(counters[0]*4,q+counters[4]);assert(counters[2]+counters[3]<=counters[0]*4-live&&counters[6]>=counters[0]);
 assert.deepEqual(stock,[physical.stats[25]+w,physical.stats[26]*4+q]);
 const bank={actualPhysicalOnlyBankSHA:shaJSON(bankWords),actualBankCheckpointWords:bankWords,actualPhysicalCounters:counters,actualLiveGrains:live,actualWaterInLayer:w,actualQuarterMineralInLayer:q};
 assert.deepEqual(graphWords.slice(0,3),[0x504c3101,n,n]);assert.equal(graphWords.length,12+2*graphWords[3]);
 const graphCounts=[4,6,8,10].map(i=>u64(graphWords,i));const flags=new Uint8Array(nn);last=-1;let edges=0,direct=0;
 // The codec itself verifies real Plant endpoints. Falsify from actual coarse bytes too.
 const cells=view(u,'cells',4*nn);
 for(let i=12;i<graphWords.length;i+=2){const k=graphWords[i],mask=graphWords[i+1];assert(k>last&&k<nn&&mask>0&&mask<=7);last=k;flags[k]=mask;
  assert.equal(cells[k*4],11);if(mask&5){assert(k%n+1<n);assert.equal(cells[(k+1)*4],11);}
  if(mask&2){assert(k+n<nn);assert.equal(cells[(k+n)*4],11);}edges+=Number(!!(mask&1))+Number(!!(mask&2));direct+=Number(!!(mask&4));
 }
 assert.equal(graphCounts[0]-graphCounts[1],edges);assert(graphCounts[3]<=graphCounts[2]*2);
 const [actualInsertedEdges,actualInvalidatedEdges,actualAtomicProjections,actualDirectRestorations]=graphCounts;
 const graph={physicalLinkSHA:sha(flags),actualDirectMarks:direct,actualGraphEdges:edges,actualInsertedEdges,actualInvalidatedEdges,actualAtomicProjections,actualDirectRestorations};
 return {words,bank,graph,stock};
}
fs.mkdirSync(out);
const fd=fs.openSync(path.join(out,'actual-runtime-physical.ndjson'),'wx'),tx=fs.openSync(path.join(out,'actual-runtime-restores.ndjson'),'wx');
function emit(f,x){fs.writeSync(f,JSON.stringify(x)+'\n')}
const u=startWorld();
try{
 // Ordinary old coarse undo remains available until explicit activation.
 const guard=fn('new',9,9);
 try{assert(fn('push_undo',guard)>0);assert.equal(fn('activate_quarter_bank_research',guard),0);assert.equal(fn('quarter_bank_research_active',guard),0);assert(fn('pop_undo_checkpoint',guard)>0);assert.equal(fn('activate_quarter_bank_research',guard),1);}finally{e.__wbg_universe_free(guard,0)}
 assert.equal(fn('activate_quarter_bank_research',u),1);assert.equal(fn('quarter_bank_research_active',u),1);assert.equal(fn('activate_quarter_bank_research',u),0);
 assert.equal(fn('push_undo',u),0);assert.equal(fn('pop_undo_checkpoint',u),0);assert.equal(fn('undo_edit_checkpoint',u),0);assert.equal(fn('redo_edit_checkpoint',u),0);assert.equal(putVector(u,'restore_shared_bed_checkpoint',[]),0);
 const total=state(u,snapshot(u)).stock;assert.deepEqual(total,[meta.stock[0],meta.stock[1]*4]);
 const restores=[start+7*9600,start+28*9600],stops=[start,deadline,...Array.from({length:42},(_,i)=>start+(i+1)*9600)].sort((a,b)=>a-b);
 let restoreCount=0,previous=[0,0,0,0,0,0,0];
 for(const tick of stops){
  while(fn('simulation_ticks',u)<tick)fn('tick',u);
  assert.equal(fn('simulation_ticks',u),tick);
  const physical=snapshot(u),s=state(u,physical);assert.deepEqual(s.stock,total);assert(s.bank.actualPhysicalCounters.every((v,i)=>v>=previous[i]));previous=s.bank.actualPhysicalCounters;
  if(restores.includes(tick)){
   assert(s.bank.actualLiveGrains>0&&s.bank.actualQuarterMineralInLayer>s.bank.actualLiveGrains&&s.graph.actualGraphEdges>0&&s.graph.actualDirectMarks>0);
   const bad=[],w=s.words,bStart=21,gStart=21+w[1];
   bad.push(w.slice(0,-1));let a=w.slice();a[bStart+5]=a[bStart];bad.push(a);
   a=w.slice();let live=bStart;while(live<gStart&&a[live+1]===0)live+=5;assert(live<gStart);a[live+2]=tick+1;bad.push(a);
   a=w.slice();a[gStart]=0;bad.push(a);a=w.slice();a[17]++;bad.push(a);a=w.slice();a[3]++;bad.push(a);bad.push([]);
   for(const b of bad){assert.equal(putVector(u,'restore_quarter_bank_research_checkpoint',b),0);assert.deepEqual(vector(u,'quarter_bank_research_checkpoint'),w);}
   assert.deepEqual(snapshot(u),physical);
   assert.equal(putVector(u,'restore_quarter_bank_research_checkpoint',w),1);
   assert.deepEqual(snapshot(u),physical);assert.deepEqual(state(u,physical),s);restoreCount++;
   emit(tx,{tick,words:w,malformedRejected:bad.length,completePhysicalUnchanged:true,actualRestored:true});
  }
  emit(fd,{tick,physical,bank:s.bank,graph:s.graph,stock:s.stock,actualRestoreCount:restoreCount});
 }
 assert.equal(restoreCount,2);assert(previous[0]>0&&previous[2]>0&&previous[3]>0);
 fn('reset',u);assert.equal(fn('quarter_bank_research_active',u),0);assert.deepEqual(vector(u,'quarter_bank_research_checkpoint'),[]);
 emit(fd,{kind:'actual-complete',lastTick:stops.at(-1),actualRestoreCount:restoreCount,defaultInactive:true,unsupportedActiveOldCoarseUndoRefused:true,wholeResetClearsRuntime:true,nonTestWasm:true,wasmSHA256:expected});
}finally{e.__wbg_universe_free(u,0);fs.closeSync(fd);fs.closeSync(tx)}
