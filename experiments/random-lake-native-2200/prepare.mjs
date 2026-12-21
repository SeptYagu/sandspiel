import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {readFileSync,mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {choose,measure,ids} from "./family.mjs";
const SHA=b=>createHash("sha256").update(b).digest("hex");
const [command,a0,a1,a2]=process.argv.slice(2);
function prospect(){
 const sizes=[];
 for(const n of [300,450]){
    const base=Array.from({length:16},(_,i)=>`lake-family-prospective-20261221-${n}-setB-${String(i+1).padStart(2,"0")}`);
    const entries=base.map(text=>{
      const c=choose(n,text);assert.deepEqual(choose(n,text),c);return c;
    });
    const deficient=entries.filter(e=>!e.options[0].accepted);
    const rescued=deficient.filter(e=>e.chosen!==null);
    const distinct=new Set(entries.filter(x=>x.selected).map(x=>x.selected.cells));
    const passed=entries.filter(x=>x.selected!==null).length;
    const uniqueShapes=new Set(entries.filter(x=>x.selected).map(x=>{
      const d=x.selected.dims;
      return [Math.floor(d.width/(n*.06)),Math.floor(d.maxDepth/(n*.015)),Math.floor(d.meanDepth/(n*.01))].join(":");
    }));
    const allKeep=entries.filter(e=>e.options[0].accepted).every(e=>e.chosen===0&&e.base===e.selected?.seed);
    assert.equal(allKeep,true);
    const eligible=deficient.length>=4&&rescued.length*4>=deficient.length*3&&rescued.length>=3
       &&passed>=12&&distinct.size===passed&&uniqueShapes.size>=3;
    // First two actually rescued inputs in frozen order, selected by
    // geometry only, before native trials or any actual ecological outcome.
    const chosen=rescued.slice(0,2).map((e,i)=>({key:`${n}-${i+1}`,base:e.base,attempt:e.chosen,
        old:e.options[0],selected:e.selected,evolution:e.options[0].recipe.simulationSeed}));
    sizes.push({n,entries,deficient:deficient.length,rescued:rescued.length,eligible,passed,
                 distinctFullLayouts:distinct.size,distinctShapes:uniqueShapes.size,chosen});
 }
 const ok=sizes.every(r=>r.eligible);
 const result={label:ok?"PROSPECTIVE_RESCUES_PINNED_FOR_NATIVE":"VALID_PROSPECTIVE_FAMILY_SCOPE_NOT_MET",
    nkeys:32,previousDataExcluded:true,sameKernel:true,noUserWorld:true,sizes};
 writeFileSync(a0,JSON.stringify(result,null,2)+"\n");
 console.log("RANDOM_LAKE_PROSPECTIVE "+JSON.stringify(sizes.map(({entries,chosen,...s})=>({...s,chosen:chosen.map(({key,base,attempt})=>({key,base,attempt}))}))));
 if(!ok)process.exitCode=3;
}
function materialize(){
 const [caseName,input,out]=[a0,a1,a2];
 assert.ok(/^(300|450)-[12]$/.test(caseName)&&input&&out);
 const selected=JSON.parse(readFileSync(input));
 assert.equal(selected.label,"PROSPECTIVE_RESCUES_PINNED_FOR_NATIVE");
 const n=Number(caseName.slice(0,3)), k=selected.sizes.find(x=>x.n===n).chosen.find(x=>x.key===caseName);
 for(const arm of ["baseline","selected"]){
    const lock=arm==="baseline"?k.old:k.selected;
    const a=generateWorld(n,lock.seed,"wetland",ids);
    const p=measure(n,lock.seed,a);assert.deepEqual(p,lock);
    assert.equal(arm==="selected",p.accepted);
    const l=a.ledger;
    const h=Buffer.alloc(a.heat.length*2);a.heat.forEach((v,i)=>h.writeInt16LE(v,2*i));
    assert.equal(SHA(a.cells),p.cells);assert.equal(SHA(h),p.heat);
    const list=[];
    for(let i=0;i<n*n;i++)if(a.cells[4*i]===ids.Seed)list.push({x:Math.floor(i/n),y:i%n,kind:"grass"});
    assert.equal(list.length,l.seeds);
    const m=p.dims;
    const margins=(lo,hi)=>[Math.max(0,lo-2),Math.min(n-1,hi+2)];
    const [x0,x1]=m.x0===null?[0,n-1]:margins(m.x0,m.x1);
    const [y0,y1]=m.top===null?[0,n-1]:margins(m.top,m.bottom);
    const area=[x0,x1,y0,y1],initialInWindow=[];
    for(let x=x0;x<=x1;x++)for(let y=y0;y<=y1;y++)if(a.cells[(x*n+y)*4]===ids.Water)initialInWindow.push(x*n+y);
    assert.equal(initialInWindow.length,p.dims.water); // exact v1 single natural basin
    const meta={caseNumber:caseName,arm,size:n,seed:p.seed,environment:"wetland",season:"spring",start:0,rngSeed:k.evolution,
       parentInput:k.base,derivedAttempt:k.attempt,outputRecipe:{...p.recipe,simulationSeed:k.evolution},
       cells:p.cells,temperature:p.heat,initialDepth:m.maxDepth,
       stock:{water:l.liquid+l.soilWater,mineral:l.minerals+l.seeds,soilWater:l.soilWater,soilMineral:l.minerals,liquid:l.liquid,grass:l.seeds,tree:0},
       list,lakeColumns:[...a.waterMask.keys()].filter(x=>a.waterMask[x]),initialConnected:{largest:p.dims.dominant},frozenBasin:area};
    const d=join(out,arm);mkdirSync(d,{recursive:true});
    writeFileSync(join(d,"cells.bin"),a.cells);writeFileSync(join(d,"heat.bin"),h);
    writeFileSync(join(d,"meta.json"),JSON.stringify(meta)+"\n");
    console.log("RANDOM_LAKE_NATIVE_SETUP "+JSON.stringify({...meta,list:undefined}));
 }
}
if(command==="prospect")prospect();else if(command==="materialize")materialize();else throw Error("Unknown stock-family action");
