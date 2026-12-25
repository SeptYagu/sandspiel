import assert from "node:assert/strict";
import {readFileSync} from "node:fs";
import {createHash} from "node:crypto";
import {generateWorld} from "../js/worldgen.mjs";
import {generateNewWorld,generateFromRecipe,DEFAULT_RECIPE_VERSION} from "../js/worldgen-recipe.mjs";
import {planWetShoreMeadow} from "../js/worldgen-basin-plans.mjs";
import {mapRecipeText,parseMapRecipe,openingMetadata} from "../js/map-recipe-transfer.mjs";
import {formatBackup,parseBackup} from "../js/world-backup.mjs";
const S={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const fixture=JSON.parse(readFileSync(new URL("./worldgen-wet-shore-fixtures.json",import.meta.url)));
assert.equal(fixture.original_run,51580844671);
assert.equal(fixture.artifact,17765678437);
assert.equal(fixture.rows.length,60);
assert.equal(DEFAULT_RECIPE_VERSION,1);
const hash=b=>createHash("sha256").update(b).digest("hex");
const checkpoint={cells:"old-physical-snapshot"};
for(const [id,n,seed,season,start,rng,cells,temperature,stock,allocation] of fixture.rows){
  const old=generateWorld(n,seed,"grassland",S), oldCells=hash(old.cells);
  const p=planWetShoreMeadow(old,n,S);
  assert.equal(hash(old.cells),oldCells,id+" input mutated");
  assert.deepEqual([p.addedPoolWater,p.addedMinerals,p.addedPocketWater],allocation,id+" finite allocation");
  assert.deepEqual(p.opening.height,old.height);assert.deepEqual(p.opening.heat,old.heat);
  assert.deepEqual(p.opening.waterMask,old.waterMask);
  const w=generateNewWorld(n,seed,"grassland",S,season,undefined,false,true);
  assert.equal(w.terrain.version,4);assert.equal(w.openingTicks,start);assert.equal(w.terrain.simulationSeed,rng);
  assert.equal(hash(w.cells),cells,id+" original actual nearwet cells");
  const heat=Buffer.alloc(n*n*2);w.heat.forEach((t,i)=>heat.writeInt16LE(t,2*i));
  assert.equal(hash(heat),temperature,id+" historical heat");
  assert.deepEqual([w.ledger.liquid,w.ledger.soilWater,w.ledger.minerals,w.ledger.seeds],stock,id+" physical water and mineral stock");
  assert.deepEqual(w.terrain,{...old.terrain,version:4,startSeason:season,wetShore:true});
  const raw=mapRecipeText(n,w.terrain),recipe=parseMapRecipe(raw);
  assert.deepEqual(generateFromRecipe(n,recipe,S),w);
  const blank=generateNewWorld(n,seed,"grassland",S,season,undefined,true,true);
  assert.equal(blank.ledger.seeds,0);assert.equal(blank.terrain.noStartingSeeds,true);
  for(let i=0;i<w.cells.length;i+=4){
    assert.equal(w.cells[i],old.cells[i],id+" terrain/seed movement");
    if(w.cells[i]!==S.Soil){
      for(let j=1;j<4;j++)assert.equal(w.cells[i+j],old.cells[i+j]);
    }else{
      assert.ok(w.cells[i+1]>=old.cells[i+1]&&w.cells[i+1]<=9);
      assert.ok(w.cells[i+2]>=old.cells[i+2]&&w.cells[i+2]<=6);
      assert.equal(w.cells[i+3],old.cells[i+3]);
    }
    for(let j=0;j<4;j++)assert.equal(blank.cells[i+j],w.cells[i]===S.Seed?0:w.cells[i+j]);
  }
  assert.deepEqual(blank.heat,w.heat);assert.deepEqual(blank.waterMask,w.waterMask);
  assert.deepEqual(blank.ledger,{...w.ledger,seeds:0});
  assert.deepEqual(generateFromRecipe(n,parseMapRecipe(mapRecipeText(n,blank.terrain)),S),blank);
  const file=formatBackup("Wet meadow",checkpoint,w.terrain);
  assert.equal(JSON.parse(file).version,4);
  assert.deepEqual(parseBackup(file),{name:"Wet meadow",snapshot:checkpoint,terrain:w.terrain});
  assert.deepEqual(parseBackup(formatBackup("Bare wet meadow",checkpoint,blank.terrain)).terrain,blank.terrain);
  for(const version of [1,2,3]){
    assert.throws(()=>parseMapRecipe(JSON.stringify({...recipe,version})),/recipe/);
    assert.throws(()=>parseBackup(JSON.stringify({...JSON.parse(file),version})),/backup/);
  }
  assert.throws(()=>parseMapRecipe(JSON.stringify({...recipe,wetShore:false})),/recipe/);
  assert.throws(()=>parseMapRecipe(JSON.stringify({...recipe,noStartingSeeds:false})),/recipe/);
  assert.throws(()=>parseMapRecipe(JSON.stringify({...recipe,environment:"desert"})),/recipe/);
  assert.throws(()=>parseBackup(JSON.stringify({...JSON.parse(file),terrain:old.terrain})),/backup/);
}
const control=generateWorld(300,"shore-prewet-20261224-c-300-spring","grassland",S);
const dry={...control,cells:control.cells.slice(),waterMask:new Uint8Array(300),ledger:{...control.ledger,liquid:0}};
for(let i=0;i<dry.cells.length;i+=4)if(dry.cells[i]===S.Water)dry.cells[i]=S.Empty;
const noPool=planWetShoreMeadow(dry,300,S);
assert.deepEqual(noPool.opening.cells,dry.cells);assert.deepEqual(noPool.opening.ledger,dry.ledger);
assert.equal(noPool.addedMinerals+noPool.addedPocketWater+noPool.addedPoolWater,0);
for(const env of ["grassland","wetland","mountain","desert"]){
  const a=generateWorld(300,"old source",env,S);
  assert.deepEqual(generateNewWorld(300,"old source",env,S),a);
  assert.equal(openingMetadata({...a.terrain,wetShore:true}),null);
  if(env!=="grassland")assert.throws(()=>generateNewWorld(300,"old source",env,S,"spring",undefined,false,true),/wet meadow/);
}
const chosen=generateNewWorld(300,"old source","grassland",S,"summer",0,false,true);
assert.equal(chosen.terrain.simulationSeed,0);
assert.deepEqual(generateFromRecipe(300,parseMapRecipe(mapRecipeText(300,chosen.terrain)),S),chosen);
console.log(JSON.stringify({historicalRun:fixture.original_run,historicalArtifact:fixture.artifact,exactCellsTemperatureRngStock:fixture.rows.length,blankVariants:fixture.rows.length,oldRecipeDefault:DEFAULT_RECIPE_VERSION,explicitNewVersion:4,negativeNoPoolNoDose:true}));
