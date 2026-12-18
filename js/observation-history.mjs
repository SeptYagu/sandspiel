// Preserve actual samples, never synthesize values. The newest day keeps
// dense samples, the previous season-plus keeps daily samples, then up to
// about 700 days use one sample per seven-day bucket. The serialized format
// still contains at most 240 ordered rows of eight integer fields.
export const DAY_TICKS=9600;
export const SAMPLE_TICKS=120;
export const MAX_SAMPLES=240;
export function validTicks(n) {
  return Number.isInteger(n) && n>=0 && n<=0xffffffff;
}
export function retainHistory(rows,ticks) {
  if(!Array.isArray(rows)||!validTicks(ticks))return [];
  const out=[];
  let lastKey, lastTime=-1;
  for(const row of rows.slice(-MAX_SAMPLES-1)) {
    if(!Array.isArray(row)||row.length!==8||row.some(n=>!validTicks(n)))continue;
    const time=row[0],age=ticks-time;
    if(age<0||age>=700*DAY_TICKS||time<=lastTime)continue;
    const step=age<DAY_TICKS?SAMPLE_TICKS:age<42*DAY_TICKS?DAY_TICKS:7*DAY_TICKS;
    const key=step+":"+Math.floor(time/step);
    if(key===lastKey)out[out.length-1]=row;
    else {out.push(row);lastKey=key;}
    lastTime=time;
  }
  return out.slice(-MAX_SAMPLES);
}

// Export retained observations exactly as captured, in a locale-independent
// schema so two worlds can be compared without translating column names.
export function observationCsv(rows) {
  if(!Array.isArray(rows)||!rows.length||rows.length>MAX_SAMPLES ||
    !rows.every((r,i)=>Array.isArray(r)&&r.length===8&&r.every(validTicks)&&(!i||r[0]>rows[i-1][0])))return null;
  const columns="tick,grass,mites,predators,fungi,grass_seeds,water_units,mineral_units";
  return columns+"\r\n"+rows.map(row=>row.join(",")).join("\r\n")+"\r\n";
}
