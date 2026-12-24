// One finite actual W allocation above R270's exact existing local N.
// The equal-W control uses the same N near the same original real seeds.
export function hydratedFertilePockets(nutritious,size,S,mode){
 if(!['nearwet','remotewet'].includes(mode))throw RangeError('Unknown water dose');
 const source=nutritious.world;
 const v={...source,cells:source.cells.slice(),ledger:{...source.ledger}};
 const {cells,height,waterMask}=v;const seeds=nutritious.seeds;
 const dist=x=>seeds.length?Math.min(...seeds.map(z=>Math.abs(z-x))):size;
 const selected=nutritious.paid.map(p=>p[0]); // same cells genuinely paid N in R270
 const required=selected.reduce((a,i)=>a+6-cells[4*i+2],0);
 let added=0;const paid=[];
 function pay(i){
  const j=4*i+2,before=cells[j];const delta=Math.min(required-added,6-before);
  if(delta>0){cells[j]+=delta;added+=delta;paid.push([i,before,cells[j]]);}
 }
 if(mode==='nearwet')for(const i of selected)pay(i);
 else if(required>0){
  const order=[...height.keys()].filter(x=>!waterMask[x]&&dist(x)>1)
    .sort((x,y)=>dist(y)-dist(x)||x-y).flatMap(x=>[0,1,2].map(y=>x*size+height[x]+y)
      .filter(i=>i<(x+1)*size&&cells[4*i]===S.Soil&&cells[4*i+2]>0));
  for(const i of order){pay(i);if(added===required)break;}
 }
 if(added!==required)throw Error('Insufficient equal remote physical water capacity');
 v.ledger.soilWater+=added;
 return {world:v,added,required,paid};
}
