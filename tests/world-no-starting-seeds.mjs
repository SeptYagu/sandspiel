import assert from "node:assert/strict";
import {pathToFileURL} from "node:url";
import {generateWorld} from "../js/worldgen.mjs";
import {generateFromRecipe,generateNewWorld} from "../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../js/map-recipe-transfer.mjs";
import {formatBackup,parseBackup} from "../js/world-backup.mjs";

const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const oldPath=process.env.SAND_PRIOR_RECIPE_MODULES;
assert.ok(oldPath,"exact previous recipe modules are required");
const old=await import(pathToFileURL(oldPath+"/world-backup.mjs").href);
const oldRecipe=await import(pathToFileURL(oldPath+"/map-recipe-transfer.mjs").href);
const oldGenerate=await import(pathToFileURL(oldPath+"/worldgen-recipe.mjs").href);
const seasons=["spring","summer","autumn","winter"];
const measures=[];
const assertRejectsBadInput=(k,clean,snapshot)=>{
  for(const m of [{...k,noStartingSeeds:false},{...k,noStartingSeeds:1},{...k,noStartingSeeds:"true"},
    {...k,noStartingSeeds:undefined},{...k,startSeason:undefined},{...k,startSeason:"bad"},
    {...k,version:1},{...k,version:2},{...k,version:4},{...k,unknown:0}]) {
    assert.throws(()=>parseMapRecipe(JSON.stringify(m)));
    if(!Object.hasOwn(m,"unknown"))assert.throws(()=>generateFromRecipe(k.size,m,S));
  }
  const good=JSON.parse(formatBackup("Bare",snapshot,clean));
  for(const m of [{...good,version:1},{...good,version:2},{...good,version:4},
    {...good,terrain:null},{...good,terrain:{...clean,noStartingSeeds:false}},{...good,terrain:{...clean,version:2}}])
    assert.throws(()=>parseBackup(JSON.stringify(m)));
  assert.throws(()=>formatBackup("Invalid",snapshot,{...clean,noStartingSeeds:false}));
};
for(const size of [300,450])for(const environment of ["grassland","wetland","mountain","desert"])
  for(const startSeason of seasons){
    const seed=["裸地",size,environment,startSeason].join(" / ");
    const simulationSeed=startSeason==="spring"?0:startSeason==="winter"?0xffffffff:undefined;
    const kernel=generateWorld(size,seed,environment,S);
    const standard=generateNewWorld(size,seed,environment,S,startSeason,simulationSeed);
    const legacy=oldGenerate.generateNewWorld(size,seed,environment,S,startSeason,simulationSeed);
    assert.deepEqual(standard,legacy);
    const bare=generateNewWorld(size,seed,environment,S,startSeason,simulationSeed,true);
    const tally={liquid:0,soilWater:0,minerals:0,seeds:0};
    let removed=0;
    for(let i=0;i<kernel.cells.length;i+=4) {
      if(kernel.cells[i]===S.Seed){
        assert.deepEqual(Array.from(bare.cells.subarray(i,i+4)),[0,0,0,0]);
        removed++;
      }else {
        for(let j=0;j<4;j++)assert.equal(bare.cells[i+j],kernel.cells[i+j]);
      }
      switch(bare.cells[i]){
        case S.Water:tally.liquid++;break;
        case S.Soil:tally.minerals+=bare.cells[i+1];tally.soilWater+=bare.cells[i+2];break;
        case S.Seed:tally.seeds++;break;
      }
    }
    assert.equal(removed,standard.ledger.seeds);
    if(environment!=="desert")assert.ok(removed>0);
    else assert.equal(removed,0);
    assert.deepEqual(bare.ledger,tally);
    assert.deepEqual(bare.ledger,{...standard.ledger,seeds:0});
    for(const k of ["heat","height","waterMask"])assert.deepEqual(bare[k],standard[k]);
    assert.equal(bare.openingTicks??0,standard.openingTicks??0);
    const {terrain}=bare;
    assert.deepEqual(terrain,{...standard.terrain,version:3,startSeason,noStartingSeeds:true});
    const text=mapRecipeText(size,terrain);
    const recipe=parseMapRecipe(text);
    assert.deepEqual(generateFromRecipe(size,recipe,S),bare);
    assert.throws(()=>oldRecipe.parseMapRecipe(text));
    const snapshot={format:5,size,ticks:bare.openingTicks,fixtureOnly:true};
    const backup=formatBackup("Bare",snapshot,terrain);
    assert.equal(JSON.parse(backup).version,3);
    assert.deepEqual(parseBackup(backup),{name:"Bare",snapshot,terrain});
    assert.throws(()=>old.parseBackup(backup));
    const oldBackup=old.formatBackup("Original",snapshot,standard.terrain);
    assert.equal(formatBackup("Original",snapshot,standard.terrain),oldBackup);
    assert.deepEqual(parseBackup(oldBackup),old.parseBackup(oldBackup));
    assertRejectsBadInput(recipe,terrain,snapshot);
    measures.push({size,environment,startSeason,omittedStockSeeds:removed,simSeed:terrain.simulationSeed});
  }
assert.equal(measures.length,32);
console.log("NO_STARTING_SEEDS_PURE "+JSON.stringify({cases:measures,originalParity:true,wNExceptOmittedSeeds:true,oldClientsReject:true}));
