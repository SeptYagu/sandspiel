// Node creation cost; not GPU/device throughput, step rate, heap or peak RSS.
import {performance} from "node:perf_hooks";
import {generateNewWorld} from "../js/worldgen-recipe.mjs";
import {species,seeds} from "./map00-measure.mjs";
const S={...species,Organic:23,TreeSeed:25,Fungus:18},sample=seeds("baseline").concat(seeds("holdout"));
for(const size of [300,450]){
  const elapsed={grassland:[],"wet-bank-meadow":[]};
  for(const mode of Object.keys(elapsed))generateNewWorld(size,"warmup",mode,S);
  for(let i=0;i<sample.length;i++)for(const mode of (i%2?Object.keys(elapsed).reverse():Object.keys(elapsed))){
    const t=performance.now(),w=generateNewWorld(size,sample[i],mode,S);
    elapsed[mode].push(performance.now()-t);if(!w.ledger.seeds)throw Error("invalid test output");
  }
  for(const [mode,times] of Object.entries(elapsed)){
    times.sort((a,b)=>a-b);const q=p=>times[Math.ceil(times.length*p)-1];
    console.log(JSON.stringify({size,mode,samples:times.length,medianMs:q(.5),p95Ms:q(.95),returnedTypedBytes:6*size*size+3*size,additionalTypedBytes:mode==="grassland"?6*size:0}));
  }
}
