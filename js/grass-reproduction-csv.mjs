import {DAY_TICKS,validTicks} from "./observation-history.mjs";
import {observationDay,validateGrassSeedBirths,validateGrassGerminations} from "./birth-observation.mjs";

const header=[
  "simulation_day",
  "seed_birth_coverage","seed_birth_observed_from_tick","seed_birth_observed_through_tick",
  "grass_seeds_on_stem","grass_seeds_from_branch","grass_seeds_total",
  "seed_germination_coverage","seed_germination_observed_from_tick","seed_germination_observed_through_tick",
  "grass_germinations_direct","grass_germinations_shared_bed","grass_germinations_total",
].join(",");
const absent=["not_observed","","","","",""];
const halfDay=DAY_TICKS/2;

function measured(value,tick,validate) {
  if(value===undefined || (Array.isArray(value) && value.length===0)) return new Map();
  const checked=validate(value,tick);
  const [since,...words]=checked;
  const out=new Map();
  for(let n=0;n<words.length;n+=3) {
    const [day,first,second]=words.slice(n,n+3);
    const nominalStart=day*DAY_TICKS-halfDay;
    const from=Math.max(since,nominalStart,0);
    const through=Math.min(tick,nominalStart+DAY_TICKS-1);
    const coverage=from!==nominalStart || day===observationDay(tick) ? "partial" : "complete";
    out.set(day,[coverage,from,through,first,second,first+second]);
  }
  return out;
}

// Independent observed series; a germination is not attributed to the day
// of any preceding birth, and no row is filled with numbers before coverage.
export function grassReproductionCsv(births,germinations,tick) {
  if(!validTicks(tick))return null;
  try {
    const born=measured(births,tick,validateGrassSeedBirths);
    const sprouted=measured(germinations,tick,validateGrassGerminations);
    const days=[...new Set([...born.keys(),...sprouted.keys()])].sort((a,b)=>a-b);
    if(!days.length)return null;
    return header+"\r\n"+days.map(d=>[d+1,...(born.get(d)??absent),...(sprouted.get(d)??absent)].join(",")).join("\r\n")+"\r\n";
  } catch {return null;}
}
