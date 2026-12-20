// The only difference from equal-budget E is preparing already existing outer Soil
// with its usual original reserve rather than removing that finite opening water.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const H=b=>createHash("sha256").update(b).digest("hex");
const [stockDir,closedDir,out]=process.argv.slice(2);
assert.ok(stockDir&&closedDir&&out&&process.argv.length===5);
const read=(dir,fn)=>readFileSync(join(dir,fn));
const readMeta=(dir,fn="meta.json")=>JSON.parse(read(dir,fn));
const stock=readMeta(stockDir), closed=readMeta(closedDir), ledger=readMeta(closedDir,"prewet.json");
const original=read(stockDir,"cells.bin"), patched=read(closedDir,"cells.bin"), heat=read(stockDir,"heat.bin");
assert.ok(stock.arm==="v2"&&closed.arm==="prewet");
assert.equal(stock.label,closed.label);assert.equal(stock.label,ledger.case);
assert.equal(stock.hash,H(original));assert.equal(closed.hash,H(patched));
assert.equal(ledger.source,stock.hash);assert.equal(ledger.result,closed.hash);
assert.equal(stock.heat,H(heat));assert.equal(closed.heat,stock.heat);assert.equal(ledger.heat,stock.heat);
assert.deepEqual(heat,read(closedDir,"heat.bin"));
const fixed=new Map([["300-1",5123],["300-4",6373],["300-5",5961],["450-1",11251],["450-4",14070],["450-5",13274]]);
assert.equal(ledger.amount,fixed.get(stock.label));
for(const k of ["water","mineral","n","seed","rngSeed","startDay","pools","positions","seeds","roster"]){
 assert.deepEqual(stock[k],closed[k]);
}
const cells=Buffer.from(patched);const touched=new Set(),fill=new Set(ledger.fills.map(r=>r[0]));
const species=(b,i)=>b[4*i], store=(b,i)=>b[4*i+2];
let added=0, liquid=0;
for(const [i,w0,w1] of ledger.donors){
 assert.ok(!touched.has(i)&&!fill.has(i)&&species(original,i)===22&&species(patched,i)===22);
 assert.equal(store(original,i),w0);assert.equal(store(patched,i),w1);
 assert.ok(2<=w1&&w1<w0&&w0<=6);
 touched.add(i);
 cells[4*i+2]=w0;
 added+=w0-w1;
}
assert.equal(added,ledger.amount);
const soilW=[0,0,0];const soilN=[0,0,0];
for(let i=0;i<original.length/4;i++){
 const n=species(original,i), at=4*i;
 assert.equal(species(patched,i),n);assert.equal(species(cells,i),n);
 for(const j of [0,1,3])assert.equal(cells[at+j],original[at+j]);
 if(n===3){liquid++;assert.deepEqual(cells.subarray(at,at+4),original.subarray(at,at+4));}
 if(n===22){
  assert.ok(store(cells,i)<=6);
  if(fill.has(i))assert.equal(store(cells,i),store(patched,i));else assert.equal(store(cells,i),store(original,i));
  for(const [k,b] of [original,patched,cells].entries()){soilW[k]+=store(b,i);soilN[k]+=b[at+1];}
 }else {assert.equal(store(cells,i),store(original,i));}
}
assert.equal(soilW[0],soilW[1]);assert.equal(soilW[2]-soilW[1],added);
assert.ok(soilN.every(x=>x===soilN[0])&&soilW[0]===ledger.soil_w_before);
assert.equal(liquid,ledger.opening_liquid);
const sha=H(cells);
const receipt={case:stock.label,source:stock.hash,closed:closed.hash,result:sha,heat:stock.heat,
 initial_W_old:stock.water,initial_W_enriched:stock.water+added,initial_W_increment:added,
 initial_N:stock.mineral,initial_liquid:liquid,initial_seed_count:stock.seeds,soil_W:soilW,
 unchanged_materials:true,unchanged_actual_pools:true,no_runtime_water:true,restored_deep_locations:touched.size};
mkdirSync(out);
writeFileSync(join(out,"cells.bin"),cells);
writeFileSync(join(out,"heat.bin"),heat);
writeFileSync(join(out,"meta.json"),JSON.stringify({...closed,arm:"enriched",hash:sha,water:stock.water+added}));
writeFileSync(join(out,"budget.json"),JSON.stringify(receipt)+"\n");
console.log("PREWET_BUDGET_INPUT",JSON.stringify(receipt));
