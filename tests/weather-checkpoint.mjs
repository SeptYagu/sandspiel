import assert from "node:assert/strict";
import {validateWeatherCheckpoint as validate} from "../js/weather-checkpoint.mjs";
for (const size of [300,450]) {
  const n = Math.ceil(size/16)**2;
  const state=[1,5,2,16,...Array.from({length:n},()=>[5,12,-80,80,256,16]).flat()];
  assert.deepEqual(validate(state,size),state);
  const broken=state.slice();broken[7]=81;
  assert.throws(()=>validate(broken,size),/weather block/);
  assert.throws(()=>validate(state.slice(0,-1),size),/checkpoint/);
}
console.log("Checked bounded CPU weather checkpoints at both save dimensions.");
