import { Species } from "../crate/pkg/sandtable";

// Each row: simulation tick, plant, mite, predator, fungus, seed,
// free+stored water, modeled mineral units. History is per world.
import { DAY_TICKS, SAMPLE_TICKS, validTicks, retainHistory } from "./observation-history.mjs";
export { DAY_TICKS, SAMPLE_TICKS, MAX_SAMPLES, validTicks } from "./observation-history.mjs";
let history = [], historyRevision = 0;
export function cleanHistory(rows,ticks) {
  return retainHistory(rows,ticks).map(row=>row.slice());
}
export function restoreObservation(u, ticks=0, rows=[]) {
  u.restore_simulation_ticks(validTicks(ticks) ? ticks : 0);
  restoreObservationRows(u,rows);
}
export function restoreObservationRows(u,rows) {
  history=cleanHistory(rows,u.simulation_ticks());
  historyRevision++;
}
export function rewindObservation(u) {
  history=cleanHistory(history,u.simulation_ticks());
  sampleEcology(u,true);
}
export function census(u) {
  const s=u.ecology_stats();
  const w=u.weather_from_census(s[Species.Steam]);
  // The legacy history columns keep their grass-only meaning. Slots 25/26
  // are resource totals, so woody counts start two slots after their IDs.
  const [treeSeeds,roots,stems,leaves]=s.subarray(27,31);
  const peak=u.wind_peak_vector();
  const season=u.season_state();
  return { ticks:u.simulation_ticks(), light:u.daylight(), plants:s[Species.Plant],treeSeeds,roots,stems,leaves,
    mites:s[Species.Mite], predators:s[Species.Predator], fungi:s[Species.Fungus],
    seeds:s[Species.Seed], soil:s[Species.Soil], organic:s[Species.Organic],
    liquid:s[Species.Water], vapor:s[Species.Steam], clouds:s[Species.Cloud],
    ice:s[Species.Ice], water:s[25], minerals:s[26],
    season:{index:season[0],day:season[1],year:season[2],light:season[3],dayLength:season[4],offset:season[5]},
    weather:{ cloud:w[0], humidity:w[1]<0?null:w[1], windX:w[2]-126, windY:w[3]-126, rain:w[4], vapor:w[5], snow:w[6]||0,
      peakX:peak[0]-126, peakY:peak[1]-126 } };
}
export function sampleEcology(u, force=false, data=null) {
  const tick=u.simulation_ticks();
  const last=history[history.length-1];
  if(!force && last && tick-last[0]<SAMPLE_TICKS && tick>=last[0])return;
  // History needs eight numbers, not the panel's wind and season summary.
  let row;
  if (data) row=[tick,data.plants,data.mites,data.predators,data.fungi,data.seeds,data.water,data.minerals];
  else {
    const s=u.ecology_stats();
    row=[tick,s[Species.Plant],s[Species.Mite],s[Species.Predator],s[Species.Fungus],s[Species.Seed],s[25],s[26]];
  }
  if(last && tick<last[0])history=[];
  else if(last && tick===last[0])history.pop();
  history.push(row);
  history=retainHistory(history,tick);
  historyRevision++;
}
export function observationSnapshot(u) {
  sampleEcology(u,true);
  return {ticks:u.simulation_ticks(), history:history.map(r=>r.slice())};
}
export function observationHistoryRevision() {return historyRevision;}
export function observationHistory() {return history.map(r=>r.slice());}
export function clearObservation(u) {history=[];sampleEcology(u,true);}
export function clockLabel(ticks) {
  const minutes=Math.floor(((ticks+DAY_TICKS/2)%DAY_TICKS)*1440/DAY_TICKS);
  return String(Math.floor(minutes/60)).padStart(2,"0")+":"+String(minutes%60).padStart(2,"0");
}
