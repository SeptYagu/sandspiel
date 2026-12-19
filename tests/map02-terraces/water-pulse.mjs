// Finite-pulse experiment using the unmodified compiled game engine, not a
// second water model. Inputs are the frozen static fixture's final cell bytes.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync } from "node:fs";
import { pathToFileURL } from "node:url";
import { terracedFixture } from "./terraced-fixture.mjs";
import { inspectTerraces } from "./inspect-terraces.mjs";
import { compactSaddle, variants } from "./compact-saddle.mjs";

const HORIZON=640, SEED_IDS=[1,7];
const LIQUID=3, AIR=0;
const blob=new WebAssembly.Module(readFileSync(process.argv[2]));
const imports={};
for(const {module,name,kind} of WebAssembly.Module.imports(blob)){
  assert.equal(kind,"function");
  (imports[module]??={})[name]=()=>{throw Error("unexpected host call: "+name);};
}
const w=new WebAssembly.Instance(blob,imports).exports;
const fingerprint=b=>createHash("sha256").update(b).digest("hex");
function vector(u,name) {
  const [ptr,len]=w["universe_"+name](u);
  try{return Array.from(new Uint32Array(w.memory.buffer,ptr,len));}
  finally{w.__wbindgen_free(ptr,len*4,4);}
}
export function assay(n, pristine, g, evolutionSeed, pulse, diagnostic=null) {
  const u=w.universe_new(n,n);
  try{
    w.universe_reset(u);
    w.universe_seed_initial_simulation(u,evolutionSeed);
    const cells=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const heat=new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
    heat.fill(19);
    cells().set(pristine);
    const initial=vector(u,"ecology_water_ledger");
    const total=a=>a.reduce((x,y)=>x+y,0);
    const startTotal=total(initial);
    assert.equal(initial.length,8);
    assert.equal(initial[0],g.up.volume+g.down.volume);
    assert.equal(startTotal,vector(u,"ecology_stats")[25]);
    const x1=g.crestX+g.direction;
    const receiveY=Math.floor((g.spillY+g.down.line)/2);
    const index=(x,y)=>4*(x*n+y);
    let added=0;
    if(pulse){
      const dest=cells();
      // Single tick-0 pulse: two rows above the independently derived
      // spill row, only over the initially wet upper pool footprint.
      // No placement on crest, its uphill ramp, downhill or lower basin.
      for(let x=g.up.lo;x<=g.up.hi;x++)for(let y=g.spillY-2;y<g.up.line;y++){
        const p=index(x,y);
        assert.equal(dest[p],AIR);
        const pulseBit=diagnostic?.pulseParityAt?.(x,y)??diagnostic?.pulseParity??0;
        assert.ok(pulseBit===0 || pulseBit===1,"invalid pulse direction bit");
        dest.set([LIQUID,110+pulseBit,0,0],p);
        added++;
      }
    }
    const afterPulse=vector(u,"ecology_water_ledger");
    assert.equal(afterPulse[0]-initial[0],added);
    assert.equal(total(afterPulse)-startTotal,added);
    const first={crestSpillRow:null,downstreamNeighbor:null,downhillRunoff:null,sideEdge:null};
    const crossingBand=diagnostic?.bands?{crest:null,landing:null}:null;
    const checkpoints=[];
    let peakReceivingLiquid=-1;
    let atPeakTick=0;
    const history=[], bowlHistory=[];
    for(let tick=0;tick<=HORIZON;tick++){
      const b=cells();
      const at=(x,y)=>b[index(x,y)];
      diagnostic?.observe?.(tick,b,()=>vector(u,"ecology_water_ledger")); // optional present-tick census
      if(crossingBand) for(const name of ["crest","landing"])
        if(crossingBand[name]===null && diagnostic.bands[name].some(i=>b[i]===LIQUID))crossingBand[name]=tick;
      if(at(g.crestX,g.spillY)===LIQUID)first.crestSpillRow??=tick;
      if([g.spillY,g.spillY+1].some(y=>at(x1,y)===LIQUID))first.downstreamNeighbor??=tick;
      const mouth=g.direction===1?g.down.lo:g.down.hi;
      // The top of the descent was dry in both arms at tick zero. This wider
      // strip may also see released soil water: report separately from crest.
      for(let x=x1;x!==mouth;x+=g.direction)
        for(let y=g.spillY;y<receiveY;y++)
          if(at(x,y)===LIQUID)first.downhillRunoff??=tick;
      for(let y=0;y<n;y++)
        if(at(0,y)===LIQUID||at(n-1,y)===LIQUID)first.sideEdge??=tick;
      // Fixed receiving catchment: downstream of crest and below half of
      // the total descent. Excludes mid-air water and water perched on lip.
      let receive=0, bowl=0;
      for(let x=x1;x>=0&&x<n;x+=g.direction) {
        let col=0;
        for(let y=receiveY;y<n;y++)col+=Number(at(x,y)===LIQUID);
        receive+=col;
        // Separate terminal basin from transit slope, independent of any
        // new crest location. Original wet mouth stays identical by design.
        if((x-mouth)*g.direction>=0) bowl+=col;
      }
      history.push(receive); bowlHistory.push(bowl);
      if(receive>peakReceivingLiquid){peakReceivingLiquid=receive;atPeakTick=tick;}
      if([0,16,32,64,128,256,512,HORIZON].includes(tick)){
        const water=vector(u,"ecology_water_ledger");
        assert.equal(total(water),vector(u,"ecology_stats")[25]);
        checkpoints.push({tick,receivingLiquid:receive,lowerBasinLiquid:bowl,water,
          modeledDelta:total(water)-startTotal,unaccounted:total(water)-startTotal-added});
      }
      if(tick!==HORIZON)w.universe_tick(u);
    }
    assert.equal(w.universe_simulation_ticks(u),HORIZON);
    assert.equal(history[0],g.down.volume,"pulse contaminated receiving catchment before any engine tick");
    assert.equal(bowlHistory[0],g.down.volume);
    assert.ok(Object.values(first).every(t=>t!==0),"experiment crossed at initialization");
    return {initial,afterPulse,added,startTotal,first,checkpoints,peakReceivingLiquid,atPeakTick,
      digestAtHorizon:fingerprint(cells()),history,bowlHistory,...(crossingBand?{crossingBand}:{})};
  }finally{w.__wbg_universe_free(u,0);}
}

if(process.argv[1]&&import.meta.url===pathToFileURL(process.argv[1]).href){
const records=[];
for(const n of [300,450]) for(const id of SEED_IDS) for(const variant of variants){
  const seed="rw2-baseline-"+String(id).padStart(2,"0");
  const base=terracedFixture(n,seed);
  const {cells,projection,budget}=compactSaddle(n,base,variant);
  const geometry=inspectTerraces(n,cells);
  const initialDigest=fingerprint(cells);
  const evolutionSeed=0x4d415000+id;
  const {history:controlTrace,bowlHistory:controlBowl,...control}=assay(n,cells,geometry,evolutionSeed,false);
  const {history:pulseTrace,bowlHistory:pulseBowl,...pulse}=assay(n,cells,geometry,evolutionSeed,true);
  assert.equal(fingerprint(cells),initialDigest,"fixture modified by engine");
  assert.equal(control.startTotal,budget.liquid+budget.soilWater);
  assert.equal(control.added,0);
  assert.equal(pulse.added,(geometry.up.hi-geometry.up.lo+1)*(geometry.freeboard+2));
  const deltas=pulseTrace.map((v,i)=>v-controlTrace[i]);
  const maxDelta=Math.max(...deltas);
  const bowlDelta=pulseBowl.map((v,i)=>v-controlBowl[i]);
  const bowlMax=Math.max(...bowlDelta), bowlPeakTick=bowlDelta.indexOf(bowlMax);
  const earliestPositive=deltas.findIndex((v,i)=>i>0&&v>0);
  const budgetOk=[...control.checkpoints,...pulse.checkpoints].every(x=>x.unaccounted===0);
  const observedDelivery=budgetOk&&pulse.first.crestSpillRow!==null&&pulse.first.downstreamNeighbor!==null&&
    pulse.first.downstreamNeighbor>=pulse.first.crestSpillRow&&control.first.crestSpillRow===null&&
    control.first.downstreamNeighbor===null&&pulse.first.sideEdge===null&&bowlDelta.at(-1)>0;
  const row={n,seed,variant,evolutionSeed,horizon:HORIZON,baseDigest:fingerprint(base),initialDigest,geometry,projection,budget,control,pulse,budgetOk,observedDelivery,
    lowerBasinPaired:{initial:bowlDelta[0],atHorizon:bowlDelta.at(-1),max:bowlMax,atPeakTick:bowlPeakTick},
    pairedReceiving:{initial:deltas[0],atHorizon:deltas.at(-1),max:maxDelta,atPeakTick:deltas.indexOf(maxDelta),
      firstPositiveTick:earliestPositive<0?null:earliestPositive}};
  records.push(row);
  console.log("MAP02_PULSE "+JSON.stringify(row));
}
// CI success confirms a valid measurement, not that all flow expectations passed.
console.log("MAP02_PULSE_SUMMARY "+JSON.stringify({pairs:records.length,
  budgetClean:records.filter(x=>x.budgetOk).length,
  observedDelivery:records.filter(x=>x.observedDelivery).length}));

}
