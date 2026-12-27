// Separate diagnostic over sealed actual #124 compiled WASM and its available
// native logs. Original v331 replay historical gates remain untouched/failed.
// Original public fixture input, raw byte hash and ledger protocol from master
// cf73d78a2... tests/engine-replay.cjs Git ed825efeeb236c62a3f28b6da7b02abca0589347.
const fs=require('fs'),assert=require('node:assert/strict'),{createHash}=require('crypto');
const [path,nativePath,arm]=process.argv.slice(2);assert(['off','root','second'].includes(arm));
const sha=b=>createHash('sha256').update(b).digest('hex');
const bytes=fs.readFileSync(path),wanted={off:'87c818e03d87c709eb87b3eeb3b474c7579de770cd76b3e88d8b4858f950744d',root:'c730e072716704299b2929ca740a21ff46eb245cef341d187884dd333badf609',second:'13568be85188a0fef8f7ba1d653f467521c64010f395f93f1d7abbd9902954d5'}[arm];assert.equal(sha(bytes),wanted);
const parity=fs.readFileSync(nativePath,'utf8').split(/\r?\n/).filter(l=>l.startsWith('ENGINE_PARITY ')).map(l=>l.split(' '));
assert.equal(parity.length,arm==='off'?104:64);
const native=new Map(parity.map(r=>[r[1]+':'+r[2],r.slice(3)]));assert.equal(native.size,parity.length);
const pins={
 93:{prefix:'0897b57f96a344717a464d709ba09e4f3073dcbfd539a45649b613d3ce506292',end:'9d925f2dc54709ac910525b8e714802f7122ee58c2bafbebd8e0771357b879dc',ledger:'c86d98cbb5b72f567e8ef3929c900efcb0fd7bbd9ce59286040a601993fef90f'},
 300:{prefix:'33fb704428047e6b1e4d8e73dd6f2b6d78f4498fe43b4f80914790c2a012e4e0',end:'5dfd7038e7c96b9ef21581816abfb64be147c88ef034cc9e2a3bed2c9934da08',ledger:'fb6b6333f87485bc54f4e91a35fa3010b8ac16880a7c6fd7254a25d93007900e'},
 450:{prefix:'471512364438e171f6152bb61e3b1057c1898ac3cee9c224fe9019dced683210',end:'11d09521d25cc8a655dfbe72217a1b946c32559486c91f991468586d451a8ec6',ledger:'b9c4b4a613186f170187839aa53a607d403d1a99fb6eeebc532b758d582077b5'}
};
const imports={},mod=new WebAssembly.Module(bytes);
for(const {module:ns,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,'function');(imports[ns]??={})[name]=()=>{throw Error('unexpected host call '+name)}}
const w=new WebAssembly.Instance(mod,imports).exports;
function replay(width,height,day,steps){
 const u=w.universe_new(width,height),count=width*height,paint=(x,y,r,id)=>w.universe_paint(u,x,y,r,id);
 const hash=createHash('sha256'),ledger=createHash('sha256'),rows=[],brush={};
 function checkpoint(step){
  function digest(ptr,len){hash.update(new Uint8Array(w.memory.buffer,ptr,len));}
  for(const [name,stride]of [['cells',4],['temperatures',2],['birth_stamps',2],['burns',4]])digest(w['universe_'+name](u),count*stride);
  let water,minerals,expectWater,expectMinerals;
  for(const name of ['weather_checkpoint','simulation_random_state','ecology_stats']){
   const [ptr,len]=w['universe_'+name](u);
   if(name==='ecology_stats'){
    assert(len>=27);[water,minerals]=new Uint32Array(w.memory.buffer,ptr+25*4,2);
    const [initial,base,soilCost,added]={93:[4316,3635,48,16],300:[13660,11708,44,21],450:[20432,17546,44,16]}[width];
    expectMinerals=base+(step===72||step===80?soilCost:0);expectWater=initial+(step>=88?added:0);
    ledger.update(new Uint8Array(w.memory.buffer,ptr+25*4,8));
   }
   digest(ptr,len*4);w.__wbindgen_free(ptr,len*4,4);
  }
  hash.update(String(w.universe_simulation_ticks(u)));
  const state=hash.copy().digest('hex'),ledgerHash=ledger.copy().digest('hex'),n=native.get(width+':'+step);
  const actualNativeMatch=n? n[0]===state&&n[1]===ledgerHash&&Number(n[2])===water&&Number(n[3])===minerals:null;
  rows.push({width,step,actualWasmState:state,actualWasmLedger:ledgerHash,water,minerals,oldExpectedWater:expectWater,oldExpectedMinerals:expectMinerals,oldResourcePinsMatch:water===expectWater&&minerals===expectMinerals,actualNativeRow:n??null,actualNativeMatch});
 }
 try{
  w.universe_seed_initial_simulation(u,73);w.universe_restore_simulation_ticks(u,day*9600+32);
  for(let x=0;x<width;x++){
   paint(x,height-1,1,1);
   for(let y=height-10;y<height-1;y++)paint(x,y,1,22);
   paint(x,height-11,1,[11,19,23,18,25,7,3][x%7]);
   if(x%9===0)paint(x,height-12,1,x%27?15:24);
  }
  const grid=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
  for(let k=0;k<grid.length;k+=4)if(grid[k]===22)grid[k+2]=5;
  paint(8,15,10,3);paint(30,10,7,21);paint(55,20,6,2);paint(41,6,2,15);paint(23,42,3,18);paint(width-3,5,3,6);
  for(let i=1;i<=steps;i++){
   if(i===65){
    w.universe_push_undo(u);const before=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4),empty=[];
    for(let dx=-2;dx<=2;dx++)for(let dy=-2;dy<=2;dy++){const at=((22+dx)*height+12+dy)*4;if(dx*dx+dy*dy<=4&&!before[at])empty.push(at);}
    brush.empty=empty.length;brush.oldExpectedEmpty=width===93?12:11;
    paint(22,12,4,22);const after=new Uint8Array(w.memory.buffer,w.universe_cells(u),count*4);
    brush.actualSoilCorrect=empty.every(at=>[...after.slice(at,at+3)].join(',')==='22,4,0');
   }
   if(i===81){brush.undo=Boolean(w.universe_pop_undo(u));assert(brush.undo);paint(42,14,5,3);}
   if(i===97)w.universe_heat_brush(u,42,18,7,5);
   w.universe_tick(u);if(i%8===0)checkpoint(i);
  }
  const end=hash.digest('hex'),lk=ledger.digest('hex');
  return {width,height,day,steps,brush,actualWasmPrefix:rows[3].actualWasmState,actualWasmEnd:end,actualWasmLedger:lk,oldPins:pins[width],
    oldPrefixMatch:rows[3].actualWasmState===pins[width].prefix,oldEndMatch:end===pins[width].end,oldLedgerMatch:lk===pins[width].ledger,
    allOldResourcePinsMatch:rows.every(r=>r.oldResourcePinsMatch),actualNativeSamples:rows.filter(r=>r.actualNativeMatch!==null).length,nativeMatches:rows.filter(r=>r.actualNativeMatch===true).length,actualRows:rows};
 }finally{w.__wbg_universe_free(u,0);}
}
const actual=[[93,79,0,512],[300,300,30,160],[450,450,12,160]].map(x=>replay(...x));
const rows=actual.flatMap(x=>x.actualRows);assert.equal(rows.length,104);assert.equal(rows.filter(x=>x.actualNativeMatch!==null).length,parity.length);
console.log(JSON.stringify({scope:'actual sealed #124 WASM public open historical case diagnostic; actual native missing 40 ON; old fixed gates remain failed',arm,actualWasmSHA256:wanted,actualAvailableNativeSamples:parity.length,actualMatchedNativeSamples:rows.filter(x=>x.actualNativeMatch===true).length,actualNativeMismatches:rows.filter(x=>x.actualNativeMatch===false),actualMissingNative:rows.filter(x=>x.actualNativeMatch===null).map(x=>[x.width,x.step]),actual},null,2));
