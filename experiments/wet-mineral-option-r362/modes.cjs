const fs=require('node:fs'),assert=require('node:assert/strict'),crypto=require('node:crypto');
const sha=b=>crypto.createHash('sha256').update(b).digest('hex');
function load(path){const b=fs.readFileSync(path),m=new WebAssembly.Module(b),im={};for(const x of WebAssembly.Module.imports(m)){assert.equal(x.kind,'function');(im[x.module]??={})[x.name]=()=>{throw Error('unexpected '+x.name)};}return {sha:sha(b),imports:WebAssembly.Module.imports(m),exports:WebAssembly.Module.exports(m),w:new WebAssembly.Instance(m,im).exports};}
function fixture(w,seed,kind){const width=3,height=7,n=width*height,u=w.universe_new(width,height),a=10,b=11;try{
 w.universe_reset(u);w.universe_restore_simulation_random_state(u,seed,0,2);w.universe_confirm_calm_wind(u);w.universe_restore_simulation_ticks(u,kind===11?7:15);
 const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*4),born=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n),temp=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n);
 const vec=name=>{const [p,len]=w['universe_'+name](u);try{return Array.from(new Uint32Array(w.memory.buffer,p,len));}finally{w.__wbindgen_free(p,len*4,4);}};
 for(let q=0;q<n;q++)cells().set([1,0,0,0],4*q);born().fill(0);temp().fill(20);
 const an=({5:4,6:5,10:1,12:253,13:254,14:255})[kind]??0,bn=({6:0,10:3,12:255,13:255,14:255})[kind]??5;
 const aw=({1:0,2:1,9:6})[kind]??2,bw=({1:1,2:0,9:6})[kind]??2;
 cells().set([22,an,aw,0],a*4);cells().set([kind===7?13:22,bn,bw,0],b*4);
 if(kind===3)temp()[b]=0;if(kind===4)temp()[a]=0;if(kind===8)cells().set([22,8,2,0],(b+1)*4);
 const snap=()=>({tick:w.universe_simulation_ticks(u),cells:Array.from(cells()),birth:Array.from(born()),heat:Array.from(temp()),rng:vec('simulation_random_state'),stats:vec('ecology_stats')});
 const before=snap();w.universe_tick(u);const after=snap();assert.equal(after.tick,kind===11?8:16);assert.deepEqual(before.stats.slice(25,27),after.stats.slice(25,27));return {seed,kind,upper:a,lower:b,before,after};
}finally{w.__wbg_universe_free(u,0);}}
const modes=process.argv.slice(2,4).map(load),logs=process.argv.slice(4,6),directLogs=process.argv.slice(6,8);
assert.deepEqual(modes[0].imports,modes[1].imports);assert.deepEqual(modes[0].exports,modes[1].exports);
function records(path,tag,which){return new Map(fs.readFileSync(path,'utf8').split('\n').filter(x=>x.startsWith(tag+' ')).map(x=>JSON.parse(x.slice(tag.length+1))).map(x=>[x.seed+'|'+x[which],x]));}
const native=logs.map(p=>records(p,'R355_OPTIONAL_FULL_ENGINE','kind')),direct=directLogs.map(p=>records(p,'R355_OPTIONAL_MODE_ROW','fixture'));
assert(native.every(x=>x.size===480)&&direct.every(x=>x.size===480));
const cell=(r,i)=>r.cells.slice(i*4,i*4+4);let fullChanges=0,realPaidWitness=0,eligible=0,neutral=0,paidTransfers=0,root=0;
for(let seed=1;seed<=32;seed++)for(let kind=0;kind<15;kind++){
 const [a,b]=direct.map(m=>m.get(seed+'|'+kind));assert.deepEqual(a.soilBefore,b.soilBefore);assert.deepEqual(a.ledger,b.ledger);assert.deepEqual(a.rng,b.rng);
 const pay=[0,8,9,10,12].includes(kind);assert.equal(a.payable,pay);assert.equal(b.payable,pay);assert.equal(a.actualTransfers,0);
 const ab=[...a.soilAfter],bb=[...b.soilAfter];assert.equal(ab.length,3);assert.equal(bb.length,3);
 for(let j=0;j<3;j++) {const x=ab[j],y=bb[j];assert.deepEqual([x.species,x.rb,x.clock],[y.species,y.rb,y.clock]);
  const delta=pay?(j===0?1:((kind===8&&j===2)||(kind!==8&&j===1)?-1:0)):0;assert.equal(y.ra-x.ra,delta);
 }
 assert.equal(a.rootAfter.rb&15,b.rootAfter.rb&15);assert.equal((b.rootAfter.rb>>4)-(a.rootAfter.rb>>4),Number(kind===0));
 if(pay){eligible++;paidTransfers+=b.actualTransfers;root+=Number(kind===0);}else{neutral++;assert.deepEqual(ab,bb);assert.equal(b.actualTransfers,0);}
 const rows=modes.map(m=>fixture(m.w,seed,kind));rows.forEach((r,m)=>assert.deepEqual(r,native[m].get(seed+'|'+kind)));assert.deepEqual(rows[0].before,rows[1].before);
 const off=rows[0].after,on=rows[1].after;fullChanges+=Number(JSON.stringify(off)!==JSON.stringify(on));
 if(cell(on,rows[1].upper)[1]===cell(off,rows[0].upper)[1]+1)realPaidWitness++;
}
assert.equal(eligible,160);assert.equal(neutral,320);assert.equal(paidTransfers,192);assert.equal(root,32);assert(realPaidWitness>0);
console.log(JSON.stringify({actualWasmSHAs:modes.map(m=>m.sha),actualABIIdentical:true,actualNativeWasmFullTicksPerMode:480,actualNativeDirectControlsPerMode:480,actualEligible:eligible,actualNeutral:neutral,actualPaidTransfers:paidTransfers,actualNativeRootUptakes:root,actualCompleteChangedStatePairs:fullChanges,actualPublicEnginePaidUpperWitness:realPaidWitness,actualMaterialLedgerAndIdentityNoSyntheticGain:true},null,2));
