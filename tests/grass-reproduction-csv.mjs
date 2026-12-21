import assert from "node:assert/strict";
import {grassReproductionCsv as csv} from "../js/grass-reproduction-csv.mjs";
const t=24001;
const b=[0,0,0,1,1,2,3,2,1,0,3,0,0];
const g=[14400,2,0,1,3,0,0];
const lines=csv(b,g,t).trimEnd().split("\r\n");
assert.equal(lines[0].split(",").length,13);
assert.deepEqual(lines.slice(1),[
  "1,partial,0,4799,0,1,1,not_observed,,,,,",
  "2,complete,4800,14399,2,3,5,not_observed,,,,,",
  "3,complete,14400,23999,1,0,1,complete,14400,23999,0,1,1",
  "4,partial,24000,24001,0,0,0,partial,24000,24001,0,0,0",
]);
assert.ok(csv(undefined,g,t).includes("3,not_observed,,,,,,complete,14400,23999,0,1,1"));
assert.equal(csv([],undefined,t),null);
assert.equal(csv([1,0,0,"=evil"],g,t),null);
assert.equal(csv([t+1,3,0,0],g,t),null);
assert.equal(csv(b,[24000,4,0,0],t),null);
assert.equal(csv(b,g,-1),null);
const edge=csv([4799,0,0,0,1,0,0],[4800,1,0,0],4800);
assert.ok(edge.includes("1,partial,4799,4799,0,0,0,not_observed,,,,,"));
assert.ok(edge.includes("2,partial,4800,4800,0,0,0,partial,4800,4800,0,0,0"));
let long=[0];for(let d=65;d<=120;d++)long.push(d,0,0);
let short=[0];for(let d=93;d<=120;d++)short.push(d,0,0);
const archived=csv(long,short,120*9600).trimEnd().split("\r\n");
assert.equal(archived.length,57);
assert.equal(archived[1], "66,complete,619200,628799,0,0,0,not_observed,,,,,");
assert.match(archived.at(-1),/^121,partial,1147200,1152000,0,0,0,partial,1147200,1152000,0,0,0$/);
console.log("Grass real-observation CSV serializer passed: 56/28 days, explicit coverage, no reconstructed dates.");
