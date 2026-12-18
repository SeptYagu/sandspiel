import assert from "node:assert/strict";
import {DAY_TICKS,SAMPLE_TICKS,MAX_SAMPLES,retainHistory,observationCsv} from "../js/observation-history.mjs";
let rows=[];
const end=400*DAY_TICKS;
const row=tick=>[tick,1,2,3,4,5,6,7];
for(let tick=0;tick<=end;tick+=SAMPLE_TICKS) {
  rows=retainHistory([...rows,row(tick)],tick);
  assert.ok(rows.length<=MAX_SAMPLES);
}
assert.equal(rows.at(-1)[0],end);
assert.ok(rows[0][0]<DAY_TICKS*8);
assert.ok(rows.filter(r=>end-r[0]<DAY_TICKS).length>=75);
assert.ok(rows.filter(r=>end-r[0]<42*DAY_TICKS).length>=110);
assert.ok(rows.every((v,i)=>i===0||rows[i-1][0]<v[0]));
assert.deepEqual(retainHistory(rows,end),rows);
const undo=end-20*DAY_TICKS;
const rewound=retainHistory(rows,undo);
assert.ok(rewound.every(r=>r[0]<=undo));
assert.equal(rows.at(-1)[0],end);
const prev=[row(0),row(120)];
assert.deepEqual(retainHistory([...prev,[121,-1,0,0,0,0,0,0],row(400)],120),prev);
console.log("OBS-03: 400 simulated days, dense recent samples, bounded storage and rewind verified");

const header="tick,grass,mites,predators,fungi,grass_seeds,water_units,mineral_units";
const copy=prev.map(row=>Object.freeze(row.slice()));Object.freeze(copy);
assert.equal(observationCsv(copy),header+"\r\n0,1,2,3,4,5,6,7\r\n120,1,2,3,4,5,6,7\r\n");
assert.equal(observationCsv([prev[1],prev[0]]),null);
assert.equal(observationCsv([prev[0],prev[0]]),null);
assert.equal(observationCsv([['=1+1',...prev[0].slice(1)]]),null);
assert.equal(observationCsv([row(-1)]),null);
assert.equal(observationCsv([]),null);
assert.equal(observationCsv(Array.from({length:MAX_SAMPLES+1},(_,i)=>row(i))),null);
assert.equal(observationCsv(rows).split("\r\n").length,rows.length+2);
assert.deepEqual(copy,prev);
console.log("OBS-01: download only valid immutable history rows with exact ticks and stable headers");
