import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {generateWorld,VERSION} from "../../js/worldgen.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const hash=b=>createHash("sha256").update(b).digest("hex");
const attemptCount=8;
const FOOTER="warm moist fertile literal Soil directly under the deepest connected liquid";
function derive(n,base,i){
  assert.ok([300,450].includes(n)&&typeof base==="string"&&base.trim()&&base.length<=80);
  assert.ok(Number.isInteger(i)&&i>=0&&i<attemptCount);
  const text=i===0?base:`lake-v1:${n}:${i}:${hash(Buffer.from(base,"utf8"))}`;
  assert.ok(text.length<=80);
  return text;
}
function measure(n,seed,made){
  assert.equal(made.cells.length,4*n*n);assert.equal(made.heat.length,n*n);
  assert.equal(made.terrain.version,1);assert.equal(made.terrain.seed,seed);
  assert.equal(made.terrain.environment,"wetland");
  const c=made.cells,kind=i=>c[4*i];
  const visible=[],bedSeeds=[];
  let mineral=0,poreWater=0,seeds=0;
  for(let i=0;i<n*n;i++){
    const y=i%n;
    const p=kind(i);
    if(p===ids.Water)visible.push(i);
    if(p===ids.Soil){mineral+=c[4*i+1];poreWater+=c[4*i+2];}
    if(p===ids.Seed){
      seeds++;
      if(y+1<n&&kind(i+1)===ids.Soil&&c[4*(i+1)+1]>0&&c[4*(i+1)+2]>0&&
            made.heat[i]>=3&&made.heat[i]<=42&&made.heat[i+1]>0)bedSeeds.push(i);
    }
  }
  assert.deepEqual(made.ledger,{liquid:visible.length,soilWater:poreWater,minerals:mineral,seeds});
  const pending=new Set(visible),groups=[];
  while(pending.size){
    const p=pending.values().next().value;pending.delete(p);
    const group=[p];
    for(let k=0;k<group.length;k++){
      const i=group[k],x=Math.floor(i/n),y=i%n;
      for(const v of [x>0?i-n:-1,x+1<n?i+n:-1,y>0?i-1:-1,y+1<n?i+1:-1]){
        if(pending.delete(v))group.push(v);
      }
    }
    groups.push(group);
  }
  groups.sort((a,b)=>b.length-a.length);
  const basin=groups[0]??[];
  const ends=new Map();
  let x0=n,x1=-1,top=n,y1=-1;
  for(const i of basin){
    const x=Math.floor(i/n),y=i%n;
    const pair=ends.get(x)??[n,-1];
    pair[0]=Math.min(pair[0],y);pair[1]=Math.max(pair[1],y);ends.set(x,pair);
    x0=Math.min(x0,x);x1=Math.max(x1,x);top=Math.min(top,y);y1=Math.max(y1,y);
  }
  const width=basin.length?x1-x0+1:0;
  let actualBottom=0,warmNaturalFooter=0,openLevel=0,maxDepth=0;
  for(const [x,[low,high]] of ends){
    const end=x*n+high,next=end+1;
    maxDepth=Math.max(maxDepth,high-low+1);
    if(kind(end)===ids.Water)actualBottom++;
    if(high+1<n&&kind(next)===ids.Soil&&c[4*next+1]>0&&c[4*next+2]>0&&made.heat[next]>0)warmNaturalFooter++;
    if(low>0&&low===top&&kind(x*n+low-1)===ids.Empty)openLevel++;
  }
  const shoreSeeds=bedSeeds.filter(i=>{
    const col=Math.floor(i/n);
    return col<x0&&x0-col<=Math.ceil(n/12)||col>x1&&col-x1<=Math.ceil(n/12);
  }).length;
  const dims={water:visible.length,dominant:basin.length,width,maxDepth,meanDepth:width?basin.length/width:0,
    top:basin.length?top:null,bottom:basin.length?y1:null,x0:basin.length?x0:null,x1:basin.length?x1:null,
    actualBottom,warmNaturalFooter,openLevel,openingSeedCount:seeds,wetFertileSeedBeds:bedSeeds.length,shoreSeeds};
  const checks={
    literalConcentratedBasin:width>=Math.ceil(n*.12)&&width<=Math.floor(n*.43)&&basin.length>=Math.ceil(n*n*.0085)&&basin.length*100>=visible.length*95,
    distinctDepth:maxDepth>=Math.ceil(n*.068)&&basin.length*1000>=width*n*37,
    physicalNaturalFooter:actualBottom===width&&warmNaturalFooter===width&&openLevel===width&&x0>0&&x1+1<n,
    usableProducerSites:bedSeeds.length>=Math.ceil(n*.035)&&shoreSeeds>=2,
  };
  const heat=Buffer.alloc(made.heat.length*2);
  made.heat.forEach((v,i)=>heat.writeInt16LE(v,2*i));
  return {seed,recipe:{kind:"sandspiel-map-recipe",version:1,size:n,environment:"wetland",seed,
      simulationSeed:made.terrain.simulationSeed},dims,checks,accepted:Object.values(checks).every(Boolean),
    material:made.ledger,cells:hash(c),heat:hash(heat),footerMeaning:FOOTER};
}
function choose(n,seed){
  const options=[];
  for(let i=0;i<attemptCount;i++){
    const candidate=derive(n,seed,i);
    const row=measure(n,candidate,generateWorld(n,candidate,"wetland",ids));
    options.push(row);
    if(row.accepted)return {base:seed,n,chosen:i,options,selected:row};
  }
  return {base:seed,n,chosen:null,options,selected:null};
}

assert.equal(VERSION,1);
export {choose,measure,derive,ids};
