import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";
const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22,Organic:23,TreeSeed:25};
const layouts={
 "g300-a":[300,"grassland","autumn","R181-stock-woody-optics-g300-autumn-alder-bank"],
 "w300-w":[300,"wetland","winter","R181-stock-woody-optics-w300-winter-swale"],
 "w450-a":[450,"wetland","autumn","R181-stock-woody-optics-w450-autumn-root-shelf"],
 "g450-w":[450,"grassland","winter","R181-stock-woody-optics-g450-winter-slope"],
};
const [label,out]=process.argv.slice(2);
assert(label in layouts);
const [n,environment,season,seed]=layouts[label],get=()=>generateNewWorld(n,seed,environment,ids,season);
const a=get();assert.deepEqual(a,get());
const cells=Buffer.from(a.cells),original=Buffer.from(a.cells),buf=Buffer.alloc(a.heat.length*2);
const sha=b=>createHash("sha256").update(b).digest("hex");
a.heat.forEach((v,i)=>buf.writeInt16LE(v,2*i));
const getM=(p,k=0)=>cells[4*p+k], open=[];
let water=0,mineral=0,grass=0,liquid=0;
for(let i=0;i<n*n;i++){
 const s=getM(i);assert(Object.values(ids).includes(s)&&s!==ids.TreeSeed&&s!==ids.Organic&&getM(i,3)===0);
 if(s===ids.Water){water++;liquid++;}
 if(s===ids.Soil){water+=getM(i,2);mineral+=getM(i,1);}
 if(s===ids.Seed){assert.equal(getM(i,2),0);grass++;mineral++;}
}
assert.deepEqual([water-liquid,mineral-grass,grass,liquid],[a.ledger.soilWater,a.ledger.minerals,a.ledger.seeds,a.ledger.liquid]);
for(let x=5;x<n-5;x++){
 if(open.some(p=>x-p.x<(n===300?19:25)))continue;
 for(let y=3;y<n-8;y++){
  const at=x*n+y,soil=at+1,deb=at+4;
  if(getM(at)!==ids.Empty||getM(at-1)!==ids.Empty||getM(soil)!==ids.Soil||getM(soil,1)<1||getM(soil,2)<1)continue;
  if([at-n,at+n,at-n+1,at+n+1].some(p=>getM(p)===ids.Water))continue;
  if([at+2,at+3,deb].some(p=>getM(p)!==ids.Soil)||getM(deb,1)<2)continue;
  const old=getM(deb,1);
  cells[deb*4+1]=old-1;cells.set([ids.TreeSeed,25,0,0],at*4);
  open.push({at,x,y,soil,mineralsDebitAt:deb,beforeMineral:old,initialTemperature:a.heat[at]});
  break;
 }
 if(open.length===(n===300?8:12))break;
}
assert(open.length>=6);
const altered=new Set(open.flatMap(g=>[g.at,g.mineralsDebitAt]));assert.equal(altered.size,2*open.length);
let W=0,N=0,G=0,L=0,T=0;
for(let i=0;i<n*n;i++){
 if(!altered.has(i))assert(cells.subarray(i*4,i*4+4).equals(original.subarray(i*4,i*4+4)));
 const sp=getM(i);
 if(sp===ids.Water){W++;L++;}
 if(sp===ids.Soil){W+=getM(i,2);N+=getM(i,1);}
 if(sp===ids.Seed){N++;G++;}
 if(sp===ids.TreeSeed){N++;T++;assert.equal(getM(i,2),0);}
}
assert.deepEqual([W,N,G,L,T],[water,mineral,grass,liquid,open.length]);
const m={label,n,environment,season,seed,evolution:a.terrain.simulationSeed,openingTick:a.openingTicks??0,
          W,N,G,L,authoredTreeSeeds:open,originalCellsSha:sha(original),openCellsSha:sha(cells),heatSha:sha(buf)};
mkdirSync(out,{recursive:true});writeFileSync(join(out,"cells.bin"),cells);writeFileSync(join(out,"heat.bin"),buf);
writeFileSync(join(out,"open.json"),JSON.stringify(m,null,2)+"\n");
