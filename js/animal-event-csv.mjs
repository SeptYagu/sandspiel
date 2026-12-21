import {DAY_TICKS,validTicks} from "./observation-history.mjs";
import {observationDay,validateBirthObservation} from "./birth-observation.mjs";
import {DEATH_ROW_WIDTH,validateDeathObservation} from "./death-observation.mjs";

const causes=["old_age","exhaustion","extreme_temperature","nearby_hazard","eaten"];
const deathCols=["mite","predator"].flatMap(s=>[...causes.map(c=>s+"_deaths_"+c),s+"_recorded_deaths_total"]);
const birthCols=["mite_births","predator_births"];
const range=label=>[label+"_coverage",label+"_observed_from_tick",label+"_observed_through_tick"];
const header=["simulation_day",...range("birth"),...birthCols,...range("death"),...deathCols].join(",");
const absent=n=>["not_observed","","",...Array(n).fill("")];
const amount=l=>l.reduce((total,n)=>total+n,0);

function stream(input,tick,validate,width,append) {
  if(input===undefined || (Array.isArray(input)&&input.length===0))return new Map();
  const [since,...rows]=validate(input,tick), result=new Map();
  for(let i=0;i<rows.length;i+=width){
    const day=rows[i],nominal=day*DAY_TICKS-DAY_TICKS/2;
    const from=Math.max(0,since,nominal);
    const through=Math.min(tick,nominal+DAY_TICKS-1);
    const coverage=from!==nominal||day===observationDay(tick)?"partial":"complete";
    result.set(day,[coverage,from,through,...append(rows.slice(i+1,i+width))]);
  }
  return result;
}

// These are separate observed series, not individual animal biographies.
// Missing coverage is neither an observed zero nor reconstructed history.
export function animalEventCsv(births,deaths,tick){
  if(!validTicks(tick))return null;
  try{
    const b=stream(births,tick,validateBirthObservation,3,x=>x);
    const d=stream(deaths,tick,validateDeathObservation,DEATH_ROW_WIDTH,x=>{
      const mite=x.slice(0,causes.length),predator=x.slice(causes.length);
      return [...mite,amount(mite),...predator,amount(predator)];
    });
    const days=[...new Set([...b.keys(),...d.keys()])].sort((x,y)=>x-y);
    if(!days.length)return null;
    return header+"\r\n"+days.map(day=>[day+1,...(b.get(day)??absent(birthCols.length)),
      ...(d.get(day)??absent(deathCols.length))].join(",")).join("\r\n")+"\r\n";
  }catch{return null;}
}
