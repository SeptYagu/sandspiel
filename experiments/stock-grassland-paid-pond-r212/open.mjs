import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld,generateFromRecipe} from "../../js/worldgen-recipe.mjs";
import {mapRecipeText,parseMapRecipe} from "../../js/map-recipe-transfer.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const cases={
 "grass-a":[450,"summer","R210-stock-hundred-grassland-20261223-a",806,49,3768515240,5319],
 "grass-b":[450,"summer","R211-grassland-first-day-water-20261223-b",991,52,2737221528,8310],
 "grass-c":[300,"summer","R212-grassland-pore-300-c",426,24,2123368140,2882],
 "grass-d":[300,"autumn","R212-grassland-pore-300-d",365,20,1843108425,3167],
};
const [label,arm,out]=process.argv.slice(2);
assert(Object.hasOwn(cases,label)&&["stock","paid"].includes(arm)&&out);
const [n,season,seed,liquid,seeds,evolution,frozenWaterNeed]=cases[label],env="grassland";
const w=generateNewWorld(n,seed,env,ids,season);
assert.equal(w.terrain.simulationSeed,evolution);
assert.equal(w.ledger.liquid,liquid);
assert.equal(w.ledger.seeds,seeds);
const recipe=parseMapRecipe(mapRecipeText(n,w.terrain));
const replay=generateFromRecipe(n,recipe,ids);
assert(w.cells.every((v,i)=>v===replay.cells[i]));
assert(w.heat.every((v,i)=>v===replay.heat[i]));
const cells=w.cells.slice(),shape=w.cells.slice();
const sha=x=>createHash("sha256").update(x).digest("hex");
const receive=[],donors=[];
let x0=n,y0=n,x1=0,y1=0;
for(let p=0;p<n*n;p++){
 const i=4*p,x=Math.floor(p/n),y=p%n;
 if(cells[i]===ids.Soil){
   shape[i+2]=0;
   assert(cells[i+2]<=6);
   if (w.waterMask[x]&&cells[i+2]<6) receive.push(i);
 }
 if(cells[i]===ids.Water){
   assert(w.waterMask[x]);x0=Math.min(x,x0);y0=Math.min(y,y0);x1=Math.max(x,x1);y1=Math.max(y,y1);
 }
}
assert(x0<=x1&&y0<=y1);
for(let y=n-2;y>=0;y--){
 for(let k=0;k<n;k++) {
   const x=y%2===0?k:n-1-k,i=(x*n+y)*4;
   if(x<x0-8||x>x1+8) {
     if(y-w.height[x]>=12&&cells[i]===ids.Soil&&cells[i+2]>=3) donors.push(i);
   }
 }
}
const needed=receive.reduce((m,i)=>m+6-w.cells[i+2],0);
assert.equal(needed,frozenWaterNeed);
assert(donors.length>=needed);
const debit=new Set(donors.slice(0,needed)), credit=new Set(receive);
if(arm==="paid"){
 for(const i of debit) cells[i+2]--;
 for(const i of credit) cells[i+2]=6;
}
let paid=0,actualDonorCells=0,actualRecipientCells=0,unitsPlus=0,unitsMinus=0;
let W=0,N=0,countWater=0,countSeeds=0;
for(let i=0;i<cells.length;i+=4){
 assert(cells[i]===w.cells[i]&&cells[i+1]===w.cells[i+1]&&cells[i+3]===w.cells[i+3]);
 if(cells[i]===ids.Soil){
   W+=cells[i+2];N+=cells[i+1];
   const d=cells[i+2]-w.cells[i+2];
   if(d!==0){
    assert.equal(arm,"paid");assert(cells[i+2]>=2&&cells[i+2]<=6);
    if(d<0){assert(debit.has(i)&&!credit.has(i)&&d===-1);actualDonorCells++;unitsMinus++;}
    else{assert(credit.has(i)&&!debit.has(i)&&cells[i+2]===6);actualRecipientCells++;unitsPlus+=d;}
   }
 }else {
   assert.equal(cells[i+2],w.cells[i+2]);
   if(cells[i]===ids.Water){W++;countWater++;}
   if(cells[i]===ids.Seed){N++;countSeeds++;}
 }
}
assert.equal(W,w.ledger.liquid+w.ledger.soilWater);
assert.equal(N,w.ledger.minerals+w.ledger.seeds);
assert.deepEqual([countWater,countSeeds],[liquid,seeds]);
assert.equal(unitsPlus,unitsMinus);
paid=unitsPlus;
assert.equal(paid,arm==="paid"?needed:0);
assert.equal(actualRecipientCells,arm==="paid"?receive.length:0);
assert.equal(actualDonorCells,arm==="paid"?needed:0);
const h=Buffer.alloc(w.heat.length*2);
w.heat.forEach((v,i)=>h.writeInt16LE(v,2*i));
const meta={arm,label,n,env,seed,season,evolution,recipe,openingTick:w.openingTicks,
 box:[Math.max(0,x0-2),Math.max(0,y0-4),Math.min(n-1,x1+2),Math.min(n-1,y1+4)],
 ShaCells:sha(cells),ShaGeometryWithoutSoilW:sha(shape),ShaBaseCells:sha(w.cells),ShaHeat:sha(h),
 W,N,liquid,seeds,needed,eligibleDonors:donors.length,paid,actualDonorCells,actualRecipientCells,
 allocationSHA:sha(Buffer.from(JSON.stringify({source:[...debit],recipient:[...credit]})))};
mkdirSync(out,{recursive:true});
writeFileSync(join(out,"cells.bin"),cells);
writeFileSync(join(out,"heat.bin"),h);
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
