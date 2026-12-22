import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateNewWorld} from "../../js/worldgen-recipe.mjs";

const ids={Empty:0,Wall:1,Sand:2,Water:3,Stone:13,Seed:19,Soil:22};
const spec={
  "m300-s":[300,"spring","fresh-r136-ordinary-spring-shore"],
  "m300-u":[300,"summer","fresh-r136-ordinary-summer-shore"],
  "lake450-s":[450,"spring",null],
  "m450-u":[450,"summer","fresh-r136-ordinary-summer-longshore"],
};
const [label,out]=process.argv.slice(2);const [n,season,sampler]=spec[label];
const fixed="dry-ridges-native-heldout-20261221-01";
const tests=sampler?Array.from({length:16},(_,i)=>sampler+"-"+String(i+1).padStart(2,"0")):[fixed];
const hash=b=>createHash("sha256").update(b).digest("hex");
function cohort(a){
 const {cells,heat}=a;
 const L=new Uint8Array(n*n), state=new Uint8Array(n*n);
 let largest=[],liquid=0,W=0,N=0,openingSeed=0;
 for(let i=0;i<n*n;i++){
   const sp=cells[4*i];assert(Object.values(ids).includes(sp));
   if(sp===ids.Water){liquid++;W++;}
   if(sp===ids.Soil){W+=cells[4*i+2];N+=cells[4*i+1];}
   if(sp===ids.Seed){assert.equal(cells[4*i+2],0);N++;openingSeed++;}
 }
 for(let x=0;x<n;x++){
   let sun=100*65536; // tick zero on each starting native calendar is noon
   for(let y=0;y<n;y++){
      const i=x*n+y; L[i]=(sun+32768)>>>16;const sp=cells[4*i];
      if(sp===ids.Empty)continue;
      const q=sp===ids.Water?92:sp===ids.Soil?74:sp===ids.Seed?99:0;
      sun=Math.floor((sun*q+50)/100);
   }
 }
 for(let i=0;i<n*n;i++){
   if(state[i]||cells[4*i]!==ids.Water)continue;
   const q=[i];state[i]=1;
   for(let k=0;k<q.length;k++){
      const h=q[k],x=Math.floor(h/n),y=h%n;
      for(const j of [y?h-1:-1,y<n-1?h+1:-1,x?h-n:-1,x<n-1?h+n:-1]){
         if(j>=0&&!state[j]&&cells[4*j]===ids.Water){state[j]=1;q.push(j);}
      }
   }
   if(q.length>largest.length)largest=q;
 }
 const ready=largest.filter(i=>i%n+2<n&&L[i]>=35&&heat[i]>=3&&heat[i]<=42
   &&cells[4*(i+1)]===ids.Soil&&cells[4*(i+2)]===ids.Soil&&heat[i+1]>0&&cells[4*(i+1)+1]>0&&cells[4*(i+1)+2]>0)
   .sort((x,y)=>x-y);
 const picked=[];
 if(ready.length){picked.push(ready[0]);}
 while(picked.length>0&&picked.length<8){
    let winner=null, gap=-1;
    for(const i of ready){
      const x=Math.floor(i/n),min=Math.min(...picked.map(j=>Math.abs(x-Math.floor(j/n))));
      if(min>=3&&min>gap){gap=min;winner=i;}
    }
    if(winner===null)break;
    picked.push(winner);
 }
 picked.sort((x,y)=>x-y);
 return {picked,ready:ready.length,largest:largest.length,W,N,liquid,openingSeed};
}
let chosen=null;
const attempts=[];
for(const seed of tests){
 const opening=generateNewWorld(n,seed,"wetland",ids,season);const c=cohort(opening);
 attempts.push({seed,largest:c.largest,ready:c.ready,cohort:c.picked.length,openingSeed:c.openingSeed});
 if(c.picked.length===8&&c.largest>=100&&c.openingSeed>0){chosen={seed,opening,c};break;}
}
mkdirSync(out,{recursive:true});
writeFileSync(join(out,"geometry-attempts.json"),JSON.stringify({label,n,season,attempts},null,2)+"\n");
assert(chosen,"frozen candidates exhausted without eight real supported independent positions");
const {seed,opening,c}=chosen,{cells,heat}=opening;
const h=Buffer.alloc(heat.length*2);heat.forEach((v,i)=>h.writeInt16LE(v,2*i));
const meta={label,n,season,seed,openingTick:opening.openingTicks??0,evolution:opening.terrain.simulationSeed,
 shaCells:hash(cells),shaHeat:hash(h),...c};
writeFileSync(join(out,"open.json"),JSON.stringify(meta,null,2)+"\n");
writeFileSync(join(out,"cells.bin"),cells);writeFileSync(join(out,"heat.bin"),h);
