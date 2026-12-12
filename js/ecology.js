import { Species } from "../crate/pkg/sandtable";

// Each row: simulation tick, plant, mite, predator, fungus, seed,
// free+stored water, modeled mineral units. History is per world.
export const DAY_TICKS = 9600;
export const SAMPLE_TICKS = 120;
export const MAX_SAMPLES = 240;
let history = [];
export function validTicks(n) {
  return Number.isInteger(n) && n >= 0 && n <= 0xffffffff;
}
export function cleanHistory(rows, ticks) {
  if (!Array.isArray(rows) || !validTicks(ticks)) return [];
  const out = [];
  for (const r of rows.slice(-MAX_SAMPLES)) {
    if (!Array.isArray(r) || r.length !== 8 || r.some(n=>!validTicks(n)) ||
        r[0] > ticks || (out.length && r[0] <= out[out.length-1][0])) continue;
    out.push(r.slice());
  }
  return out;
}
export function restoreObservation(u, ticks=0, rows=[]) {
  u.restore_simulation_ticks(validTicks(ticks) ? ticks : 0);
  history=cleanHistory(rows,u.simulation_ticks());
}
export function rewindObservation(u) {
  history=cleanHistory(history,u.simulation_ticks());
  sampleEcology(u,true);
}
export function census(u) {
  const s=u.ecology_stats();
  const w=u.weather_summary();
  const peak=u.wind_peak_vector();
  const season=u.season_state();
  return { ticks:u.simulation_ticks(), light:u.daylight(), plants:s[Species.Plant],
    mites:s[Species.Mite], predators:s[Species.Predator], fungi:s[Species.Fungus],
    seeds:s[Species.Seed], soil:s[Species.Soil], organic:s[Species.Organic],
    liquid:s[Species.Water], vapor:s[Species.Steam], clouds:s[Species.Cloud],
    ice:s[Species.Ice], water:s[25], minerals:s[26],
    season:{index:season[0],day:season[1],year:season[2],light:season[3],dayLength:season[4],offset:season[5]},
    weather:{ cloud:w[0], humidity:w[1], windX:w[2]-126, windY:w[3]-126, rain:w[4], vapor:w[5], snow:w[6]||0,
      peakX:peak[0]-126, peakY:peak[1]-126 } };
}
export function sampleEcology(u, force=false) {
  const tick=u.simulation_ticks();
  const last=history[history.length-1];
  if(!force && last && tick-last[0]<SAMPLE_TICKS && tick>=last[0])return;
  const c=census(u);
  const row=[c.ticks,c.plants,c.mites,c.predators,c.fungi,c.seeds,c.water,c.minerals];
  if(last && tick<last[0])history=[];
  else if(last && tick===last[0])history.pop();
  history.push(row);
  if(history.length>MAX_SAMPLES)history.splice(0,history.length-MAX_SAMPLES);
}
export function observationSnapshot(u) {
  sampleEcology(u,true);
  return {ticks:u.simulation_ticks(), history:history.map(r=>r.slice())};
}
export function observationHistory() {return history.map(r=>r.slice());}
export function clearObservation(u) {history=[];sampleEcology(u,true);}
export function clockLabel(ticks) {
  const minutes=Math.floor(((ticks+DAY_TICKS/2)%DAY_TICKS)*1440/DAY_TICKS);
  return String(Math.floor(minutes/60)).padStart(2,"0")+":"+String(minutes%60).padStart(2,"0");
}
