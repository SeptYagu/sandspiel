import assert from "node:assert/strict";
import {pathToFileURL} from "node:url";
import {generateWorld as original} from "../js/worldgen.mjs";
import {generateNewWorld, generateFromRecipe} from "../js/worldgen-recipe.mjs";
import {mapRecipeText, parseMapRecipe} from "../js/map-recipe-transfer.mjs";
import {formatBackup,parseBackup} from "../js/world-backup.mjs";
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const t={summer:[96000,8],autumn:[192000,0],winter:[288000,-16]};
const old=process.env.SAND_OLD_BACKUP?await import(pathToFileURL(process.env.SAND_OLD_BACKUP).href):null;
let priorDeclined=0,seen=0;
for(const size of [300,450])for(const env of ["grassland","mountain","wetland","desert"]){
  const seed="Opening soil 湿地 / "+size+" / "+env;
  const v1=original(size,seed,env,S);
  assert.deepEqual(generateNewWorld(size,seed,env,S),v1);
  assert.deepEqual(generateNewWorld(size,seed,env,S,"spring"),v1);
  const oldText=mapRecipeText(size,v1.terrain);
  assert.equal(oldText,JSON.stringify({kind:"sandspiel-map-recipe",version:1,size,environment:env,
    seed,simulationSeed:v1.terrain.simulationSeed}));
  assert.deepEqual(generateFromRecipe(size,parseMapRecipe(oldText),S),v1);
  for(const [startSeason,[ticks,delta]] of Object.entries(t)){
    const g=generateNewWorld(size,seed,env,S,startSeason);
    assert.deepEqual(g.terrain,{...v1.terrain,version:2,startSeason});
    assert.deepEqual(g.cells,v1.cells);
    assert.deepEqual(g.ledger,v1.ledger);
    for(let i=0;i<g.heat.length;i++)assert.equal(g.heat[i],v1.heat[i]+delta);
    assert.equal(g.openingTicks,ticks);
    const text=mapRecipeText(size,g.terrain);
    assert.deepEqual(generateFromRecipe(size,parseMapRecipe(text),S),g);
    const checkpoint={format:5,size,ticks,exampleOnly:true};
    const b=formatBackup("Seasonal",checkpoint,g.terrain);
    assert.equal(JSON.parse(b).version,2);
    if(old){
      assert.throws(()=>old.parseBackup(b),/Unsupported world backup/);
      assert.deepEqual(old.parseBackup(formatBackup("Legacy",checkpoint,v1.terrain)),
        {name:"Legacy",snapshot:checkpoint,terrain:v1.terrain});
      priorDeclined++;
    }
    assert.deepEqual(parseBackup(b),{name:"Seasonal",snapshot:checkpoint,terrain:g.terrain});
    const noNewMetadata={...JSON.parse(b),version:1};
    assert.throws(()=>parseBackup(JSON.stringify(noNewMetadata)),/Unsupported world backup/);
    const backupWithoutOpening={...JSON.parse(b),terrain:v1.terrain};
    assert.throws(()=>parseBackup(JSON.stringify(backupWithoutOpening)),/Unsupported world backup/);
    const rule=JSON.parse(text);
    for(const bad of [{...rule,startSeason:"spring"},{...rule,startSeason:"constructor"},
      {...rule,startSeason:23},{...rule,version:1},{...rule,openingTicks:288001},
      {...rule,version:3},Object.fromEntries(Object.entries(rule).filter(([k])=>k!=="startSeason"))]){
      assert.throws(()=>parseMapRecipe(JSON.stringify(bad)),/recipe/);
    }
    assert.equal(JSON.parse(formatBackup("Legacy",checkpoint,v1.terrain)).version,1);
    // An unknown later world recipe cannot masquerade as a supported backup schema.
    assert.throws(()=>parseBackup(JSON.stringify({...JSON.parse(b),version:37})),/Unsupported/);
    seen++;
  }
}
assert.equal(seen,24);
if(old)assert.equal(priorDeclined,24);
console.log("WORLD_OPENING_SEASON_PURE "+JSON.stringify({cases:seen,v1Identical:true,
     actualTerrainAndResourcesIdentical:true,newClockAndHeat:true,localBackupGuards:true,previousVersionRefused:priorDeclined}));
