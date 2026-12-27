/* Exact released-v330 one-visit natural arrival controls using actual
   edible species patches, identical finite stocks and actual paid Soil.
   This is a controlled native physical/colonization test, not a field
   ecosystem run; no fake recruitment, no test-only built engine. */
const fs=require("node:fs"),assert=require("node:assert/strict"),crypto=require("node:crypto");
const p=process.env.SAND_RESEARCH_WASM, wanted=process.env.EXPECT_WASM_SHA, factor=process.env.ARRIVAL_FACTOR;
assert(p&&/^[0-9a-f]{64}$/.test(wanted||"")&&["off","mite","prey","both"].includes(factor));
const alt=factor==="mite"||factor==="both", preyAware=factor==="prey"||factor==="both";
const bytes=fs.readFileSync(p),sha=b=>crypto.createHash("sha256").update(b).digest("hex");assert.equal(sha(bytes),wanted);
const mod=new WebAssembly.Module(bytes),imports={};for(const {module,name,kind}of WebAssembly.Module.imports(mod)){assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error(name);};}
const e=new WebAssembly.Instance(mod,imports).exports,n=11,X=5,Y=7,I=X*n+Y,at=(x,y)=>x*n+y,VISIT=150,T=8*(I%VISIT),cap=(t,a)=>a.some(x=>x===t),mask=(1n<<64n)-1n;
assert(T===496&&n*n<VISIT);const modes={"grass4":[11,11,11,11],"fungus4":[18,18,18,18],"seed4":[19,19,19,19],"treeSeed4":[25,25,25,25],"leaf4-root":[28,28,28,28],"leaf4-stem":[28,28,28,28],"grass3-fungus1":[11,11,11,18],"grass3-seed1":[11,11,11,19],"organic4":[23,23,23,23]};
function hashDraw(pos,tick,cell){let z=(pos^(BigInt(tick)<<32n)^BigInt(cell))&mask;z=(z+0x9e3779b97f4a7c15n)&mask;z=((z^(z>>30n))*0xbf58476d1ce4e5b9n)&mask;z=((z^(z>>27n))*0x94d049bb133111ebn)&mask;return Number((z^(z>>31n))&0xffffffffn);}
function vec(u,name){const [p,l]=e["universe_"+name](u);try{return Array.from(new Uint32Array(e.memory.buffer,p,l));}finally{e.__wbindgen_free(p,l*4,4);}}
function fixture(mode,seed){
 const u=e.universe_new(n,n);
 try{
  const g=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n);for(let k=0;k<n*n;k++)g.set([1,0,0,0],4*k);
  g.set([22,5,3,0],I*4);g.set([0,0,0,0],(I-1)*4);
  for(const [k,x]of [3,4,6,7].entries()){
   const species=modes[mode][k],i=at(x,Y)*4;
   if(species===23)g.set([23,50,0,0],i);else g.set([species,species===19?30:species===25?25:80,34,0],i);
   // Same finite substrate reserve in all modes. Tree leaf controls
   // have actual adjacent tree roots and supported tissue, not detached leaves.
   const sub=species===28?(mode==="leaf4-stem"&&k===0?27:26):23;
   g.set(sub===23?[23,83,0,0]:[sub,80,67,0],i+4);
   g.set([22,5,3,0],i+8);
  }
  e.universe_seed_initial_simulation(u,seed);e.universe_restore_simulation_ticks(u,T-1);new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n).fill(20);e.universe_flush_undos(u);
  const before=vec(u,"ecology_stats"),initial=[before[25],before[26]];
  e.universe_tick(u);assert.equal(e.universe_simulation_ticks(u),T);
  const q=new Uint8Array(e.memory.buffer,e.universe_cells(u),4*n*n),heat=new Int16Array(e.memory.buffer,e.universe_temperatures(u),n*n),after=vec(u,"ecology_stats");assert.deepEqual([after[25],after[26]],initial);
  const rng=vec(u,"simulation_random_state"),pos=(BigInt(rng[1])<<32n)|BigInt(rng[0]),hash=hashDraw(pos,T,I),route=(hash&15)===0?(hash>>>4)%4:255,obs=vec(u,"natural_colony_arrivals");
  assert.deepEqual(obs.slice(0,2),[T-1,T]);
  const target=q[(I-1)*4],mite=obs[5],pred=obs[6],other=obs[2]+obs[3]+obs[4];
  assert(mite+pred+other<=1);if(mite)assert.equal(target,15);if(pred)assert.equal(target,24);
  let grass=0,seedFood=0,treeSeed=0,fungus=0,leaf=0,stems=0,edible=0,adjEdible=0,hazard=false,localMites=0,localPred=0,actualFood=0;
  for(let x=0;x<n;x++)for(let y=0;y<n;y++){
   if(Math.abs(x-X)+Math.abs(y-Y)>4)continue;const k=4*at(x,y),s=q[k],E=q[k+1];if(s===11&&E>=40)grass++;if(s===19)seedFood++;if(s===25)treeSeed++;if(s===18)fungus++;if(s===28&&E>=20)leaf++;if(s===27)stems++;if(s===15)localMites++;if(s===24)localPred++;
   if(cap(s,[11,19,18,25,28])){edible++;if(s!==11||E>=40)actualFood++;}
   if(Math.abs(x-X)<=1&&Math.abs(y-(Y-1))<=1&&cap(s,[11,19,18,25,28]))adjEdible++;
   if(Math.abs(x-X)<=1&&y>=Y-2&&y<=Y&&cap(s,[6,8,12]))hazard=true;
  }
  const source=[q[I*4],q[I*4+1],q[I*4+2]],bedEligible=source[0]===22&&(source[1]+mite+pred)>0&&(source[2]+mite+pred)>0&&heat[I]>0&&heat[I-1]>=5&&heat[I-1]<=37&&!hazard;
  const free=target===0||mite===1||pred===1,eligible=route===3&&bedEligible&&free;
  const flags=Number(eligible)|(Number(bedEligible)<<1)|(Number(free)<<2);
  const record=[route,flags,grass,seedFood,treeSeed,fungus,leaf,stems,edible,adjEdible,mite,pred,other,target,source[1],source[2],localMites,localPred];
  return {record,initial,rng,hash,T,actualFood,gridSha:sha(Buffer.from(q)),root:source};
 }finally{e.__wbg_universe_free(u,0);}
}
const MAX=1024;
for(const mode of Object.keys(modes)){
 const all=Buffer.alloc(MAX*18),seal=crypto.createHash("sha256"),positive=[],eligibleRows=[],routeCounts={},result={trials:0,route3:0,eligible:0,mite:0,predator:0,totalOtherArrivals:0,eligibleFood4OrMore:0,eligibleDirectFood:0,eligibleGrass4:0,eligibleNoGrass:0,eligibleMite:0,eligiblePredator:0,eligibleFalseExpected:0};let stock=null;
 for(let seed=1;seed<=MAX;seed++){
  const z=fixture(mode,seed),a=z.record;if(!stock)stock=z.initial;assert.deepEqual(z.initial,stock);assert(a.every(x=>x>=0&&x<=255));
  Buffer.from(a).copy(all,(seed-1)*18);seal.update(JSON.stringify([seed,...a,z.gridSha,z.rng,z.hash]));
  result.trials++;routeCounts[a[0]]=(routeCounts[a[0]]||0)+1;if(a[0]===3)result.route3++;
  result.mite+=a[10];result.predator+=a[11];result.totalOtherArrivals+=a[12];
  if(a[1]&1){result.eligible++;result.eligibleFood4OrMore+=Number(a[8]>=4);result.eligibleDirectFood+=Number(a[9]>0);result.eligibleGrass4+=Number(a[2]>=4);result.eligibleNoGrass+=Number(a[2]===0);result.eligibleMite+=a[10];result.eligiblePredator+=a[11];
   // Native source-derived post-state eligibility inference, not the arrival
   // count; observer counts a newly arrived animal only via actual ABI.
   assert.equal(a[16]-a[10],0,"fixtures start with no prey");
   const pred=!preyAware&&a[6]>=3&&a[7]>0&&(a[17]-a[11])===0, mite=!pred&&(alt?z.actualFood:a[2])>=4&&(a[16]-a[10])<2;
   result.eligibleFalseExpected+=Number(Number(pred)!==a[11]||Number(mite)!==a[10]);eligibleRows.push({seed,record:a,qualifiedFood:z.actualFood,rng:z.rng,hash:z.hash,gridSha:z.gridSha});
  }
  if(a[10]||a[11])positive.push({seed,row:a});
 }
 console.log(JSON.stringify({mode,stock,columns:["nativeRoll3OrOther","eligibleFlags","grassE40","physicalSeeds","physicalTreeSeeds","fungus","treeLeafE20","stems","allEdibleWithinPatch","actualAdjacentEdible","actualMiteArrival","actualPredatorArrival","actualOtherArrival","candidateSpeciesAfter","baseNAfter","baseWAfter","localMitesAfter","localPredatorsAfter"],seedRange:[1,MAX],tick:T,visitIndex:I,recordStride:18,compactAllActualRowsBase64:all.toString("base64"),allActualRowsSHA256:sha(all),completeStateAndRngSeal:seal.digest("hex"),routeCounts,result,eligibleRows,positive,factor,wasmSha256:wanted}));
 assert.equal(result.eligibleFalseExpected,0,mode+" actual source-derived event mismatch");
}

