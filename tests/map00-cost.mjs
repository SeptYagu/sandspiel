// Creation cost only, not the simulation step rate or a hardware benchmark.
import {performance} from "node:perf_hooks";
import {generateNewWorld} from "../js/worldgen-recipe.mjs";
import {species,environments,seeds} from "./map00-measure.mjs";
for(const size of [300,450]){
  for(const e of environments)generateNewWorld(size,"warmup",e,species);
  const elapsed=[],samples=seeds("baseline").concat(seeds("holdout"));
  for(const seed of samples)for(const env of environments){
    const t=performance.now();const w=generateNewWorld(size,seed,env,species);
    elapsed.push(performance.now()-t);
    if(w.height.length!==size)throw Error("invalid map");
  }
  elapsed.sort((a,b)=>a-b);
  const percentile=p=>+elapsed[Math.ceil(elapsed.length*p)-1].toFixed(3);
  // V1 allocates the four returned arrays and 3 internal Int16 column
  // arrays (wallDepth/left/right). This is not RSS, peak heap or WASM.
  console.log(JSON.stringify({size,measure:"generator only, ms/map",samples:elapsed.length,
    medianMs:percentile(.5),p95Ms:percentile(.95),
    returnedTypedBytes:6*size*size+3*size,internalTypedBytes:6*size,
    node:process.version,arch:process.arch}));
}
