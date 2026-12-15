import assert from "node:assert/strict";
import {formatBackup,parseBackup,backupFilename,MAX_BACKUP_BYTES} from "../js/world-backup.mjs";
const snapshot={format:5,size:300,ticks:9599};
const terrain={version:1,environment:"wetland",seed:"坡地 02",simulationSeed:4294967295,extra:1};
assert.deepEqual(parseBackup(formatBackup("湿地世界",snapshot,terrain)),{name:"湿地世界",snapshot,terrain:{version:1,environment:"wetland",seed:"坡地 02",simulationSeed:4294967295}});
assert.equal(parseBackup(formatBackup("湿地世界",snapshot,{...terrain,simulationSeed:-1})).terrain,null);
assert.equal(backupFilename("湿地 / 世界"),"湿地 _ 世界.sandspiel.json");
assert.throws(()=>parseBackup("{}"),/Unsupported/);
assert.throws(()=>parseBackup("x".repeat(MAX_BACKUP_BYTES+1)),/size/);
console.log("Portable world backup envelope, name, metadata, limits and version verified");

const forest={version:2,environment:"forest",seed:"林地 01",simulationSeed:123};
assert.deepEqual(parseBackup(formatBackup("Forest",snapshot,forest)).terrain,forest);
assert.equal(parseBackup(formatBackup("Bad",snapshot,{...forest,version:1})).terrain,null);
assert.equal(parseBackup(formatBackup("Bad",snapshot,{...forest,environment:"wetland"})).terrain,null);
