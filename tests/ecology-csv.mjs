import assert from "node:assert/strict";
import { makeEcologyCsv } from "../js/ecology-csv.mjs";

const existing = [
  Object.freeze([0,0,0,0,0,0,0,0]),
  Object.freeze([9600,12,2,1,5,7,246,11]),
  Object.freeze([201600,18,4,0,9,1,277,15]),
];
Object.freeze(existing);
assert.deepEqual(makeEcologyCsv(existing),{
  filename:"sandspiel-ecology-t201600.csv",
  text:"simulation_tick,grass_cells,mites,predators,fungus_cells,grass_seeds,water_units,modeled_mineral_units\r\n0,0,0,0,0,0,0,0\r\n9600,12,2,1,5,7,246,11\r\n201600,18,4,0,9,1,277,15\r\n"
});
assert.equal(makeEcologyCsv([]),null);
assert.equal(makeEcologyCsv([[1,2,3]]),null);
assert.equal(makeEcologyCsv([[0,,0,0,0,0,0,0]]),null);
assert.equal(makeEcologyCsv([[0,0,0,0,0,0,"",0]]),null);
assert.deepEqual(makeEcologyCsv([existing[0],existing[0],existing[2],existing[1]]),
                makeEcologyCsv([existing[0],existing[2]]));
const longer=Array.from({length:500},(_,tick)=>[tick,0,0,0,0,0,0,0]);
assert.equal(makeEcologyCsv(longer).text.split("\r\n").length,242);
assert.match(makeEcologyCsv(longer).text,/\r\n260,0,0,0,0,0,0,0/);
console.log("CSV preserves actual observation ticks and numeric columns without writing history");
