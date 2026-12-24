'use strict';
const assert=require('node:assert/strict');
const fs=require('node:fs');
const [file,mode,out]=process.argv.slice(2);assert(['old','off','reference','on'].includes(mode));
const active=mode==='reference'||mode==='on';const mod=new WebAssembly.Module(fs.readFileSync(file));const importDefs=WebAssembly.Module.imports(mod),exportDefs=WebAssembly.Module.exports(mod),imports={};
for(const {module:ns,name,kind}of importDefs){assert.equal(kind,'function');(imports[ns]??={})[name]=()=>{throw Error('unexpected host call '+name);};}
const w=new WebAssembly.Instance(mod,imports).exports;
function vec(u,name,args=[],byte=false){const [ptr,len]=w['universe_'+name](u,...args);try{return Array.from(byte?new Uint8Array(w.memory.buffer,ptr,len):new Uint32Array(w.memory.buffer,ptr,len));}finally{w.__wbindgen_free(ptr,len*(byte?1:4),byte?1:4);}}
const cases=[];
for(const [own,soilN,soilW,expectedGate,expectedGerm]of [
  [1,1,0,active?0:1,active], [1,2,0,1,false], [1,0,0,active?2:1,false],
  [0,1,0,1,false], [1,1,4,0,true], [0,2,4,0,true],
]){
  const n=12,x=5,y=6,i=x*n+y,u=w.universe_new(n,n);
  try{
    w.universe_reset(u);w.universe_restore_simulation_random_state(u,16,0,0);w.universe_confirm_calm_wind(u);
    w.universe_restore_simulation_ticks(u,9600);
    const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const heat=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
    const set=(k,s,a=0,b=0)=>cells().set([s,a,b,0],4*k);
    for(let k=0;k<n*n;k++)set(k,1);
    for(let q=0;q<y;q++)set(x*n+q,0);
    set(i,19,30,own);set(i+1,22,soilN,soilW);heat().fill(20);
    const budget=()=>vec(u,'ecology_stats').slice(25,27);const initial=budget();
    const report=vec(u,'spot_report',[x,y]);assert.equal(report[0],19);assert.equal(report[8],expectedGate);
    const code={0:0,1:2,2:3}[expectedGate],count=vec(u,'grass_seed_conditions');assert.equal(count[code],1);assert.equal(count.slice(0,8).reduce((a,b)=>a+b,0),1);assert.equal(count[8],0);assert.equal(vec(u,'grass_seed_condition_map',[],true)[i],code+1);
    let germ=false;let germTick=null;
    for(let j=0;j<256;j++){
      w.universe_tick(u);
      assert.deepEqual(budget(),initial);
      const s=cells()[i*4];if(s===11){germ=true;germTick=w.universe_simulation_ticks(u);break;}
      assert.equal(s,19);
    }
    assert.equal(germ,expectedGerm);
    if(germ&&!soilW){assert.equal(cells()[i*4+2]&15,own);assert.equal(cells()[i*4+2]>>4,1);assert.equal(cells()[(i+1)*4+1],soilN-1);assert.equal(cells()[(i+1)*4+2],0);}
    else if(germ){assert(cells()[i*4+2]>>4>=1);assert(cells()[(i+1)*4+1]<soilN);}
    else{assert.equal(cells()[i*4+2],own);assert.equal(cells()[(i+1)*4+1],soilN);assert.equal(cells()[(i+1)*4+2],soilW);}
    cases.push({ownWater:own,bedMineral:soilN,bedWater:soilW,actualCode:report[8],actualGerminated:germ,actualGermTick:germTick,afterSeedOrPlant:Array.from(cells().slice(i*4,i*4+3)),afterSoil:Array.from(cells().slice((i+1)*4,(i+2)*4)).slice(0,3),trueInitialBudget:initial,trueFinalBudget:budget()});
  }finally{w.__wbg_universe_free(u,0);}
}
const r={mode,actualActive:active,imports:importDefs,exports:exportDefs,cases};fs.writeFileSync(out,JSON.stringify(r,null,2)+'\n');console.log('OPTIONAL_WASM actual ABI and six true paid/negative direct source cases',mode);
