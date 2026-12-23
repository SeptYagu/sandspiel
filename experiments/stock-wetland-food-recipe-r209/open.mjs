import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld,generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../../js/map-recipe-transfer.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23};
const cases={
 "w300-a":[300,"autumn","R179-finite-deadwood-w300-autumn-carr"],
 "w450-u":[450,"summer","R201-branch-site-450-summer-wetland-wetgrain"],
};
const arms=["default","holdout1","holdout2","holdout3"];
const [label,arm,out]=process.argv.slice(2);
assert(Object.hasOwn(cases,label)&&arms.includes(arm)&&out);
const [n,season,seed]=cases[label],env="wetland";
const held=()=>createHash("sha256").update(["R209-independent-stock-holdout",label,arm].join("|")).digest().readUInt32LE(0);
const reference=generateNewWorld(n,seed,env,ids,season);
const evolution=arm==="default"?reference.terrain.simulationSeed:held();
const a=generateNewWorld(n,seed,env,ids,season,evolution);
assert.deepEqual([...a.cells],[...reference.cells]);
assert.deepEqual([...a.heat],[...reference.heat]);
assert.equal(evolution,a.terrain.simulationSeed);
assert.equal(a.openingTicks,reference.openingTicks);
const recipeText=mapRecipeText(n,a.terrain),recipe=parseMapRecipe(recipeText);
assert.deepEqual(recipe,{kind:"sandspiel-map-recipe",version:2,size:n,seed,environment:env,startSeason:season,simulationSeed:evolution});
const replay=generateFromRecipe(n,recipe,ids);
assert.deepEqual([...a.cells],[...replay.cells]);
assert.deepEqual([...a.heat],[...replay.heat]);
assert.deepEqual(a.ledger,replay.ledger);assert(a.ledger.seeds>0);
const {cells,heat}=a;
const hn=Buffer.alloc(heat.length*2);heat.forEach((v,i)=>hn.writeInt16LE(v,2*i));
const sha=b=>createHash("sha256").update(b).digest("hex");
let W=0,N=0,Seed=0,Water=0,deepestColumn=0;
const wet=new Uint8Array(n*n);
for(let i=0;i<cells.length;i+=4) {
 const c=cells[i];assert(Object.values(ids).includes(c)&&c!==ids.Organic&&cells[i+3]===0);
 if(c===ids.Water) {Water++;W++;wet[i/4]=1;}
 if(c===ids.Soil) {W+=cells[i+2];N+=cells[i+1];}
 if(c===ids.Seed) {assert.equal(cells[i+2],0);N++;Seed++;}
}
for(let x=0;x<n;x++){
 let depth=0;
 for(let y=0;y<n;y++){
  depth=wet[x*n+y]?depth+1:0;
  deepestColumn=Math.max(deepestColumn,depth);
 }
}
let largest=0,seen=new Uint8Array(n*n);
for(let p=0;p<n*n;p++){
 if(!wet[p]||seen[p])continue;
 const q=[p];seen[p]=1;
 for(let k=0;k<q.length;k++){
  const i=q[k],x=Math.floor(i/n),y=i%n;
  for(const j of [y>0?i-1:-1,y+1<n?i+1:-1,x>0?i-n:-1,x+1<n?i+n:-1]){
   if(j>=0&&wet[j]&&!seen[j]){seen[j]=1;q.push(j);}
  }
 }
 largest=Math.max(q.length,largest);
}
assert.deepEqual([W-Water,N-Seed,Seed,Water],[a.ledger.soilWater,a.ledger.minerals,a.ledger.seeds,a.ledger.liquid]);
const meta={label,arm,n,env,season,seed,openingTick:a.openingTicks,evolution,automaticEvolution:reference.terrain.simulationSeed,
 ShaCells:sha(cells),ShaHeat:sha(hn),W,N,Seed,Water,largestLiquidPool:largest,deepestLiquidColumn:deepestColumn,recipe};
mkdirSync(out,{recursive:true});writeFileSync(join(out,"cells.bin"),cells);writeFileSync(join(out,"heat.bin"),hn);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
