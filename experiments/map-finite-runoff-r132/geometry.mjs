import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,writeFileSync} from "node:fs";
import {join} from "node:path";
import {generateWorld} from "../../js/worldgen.mjs";
import {species, stock, runoff} from "./generate.mjs";
const mode=process.argv[2],where=process.argv[3];
const sha=b=>createHash("sha256").update(b).digest("hex");
const native={
 "r300-s":[300,"spring","r132-native-fresh-rutaceae-300-spring"],
 "r300-u":[300,"summer","r132-native-fresh-alfalfa-300-summer"],
 "r450-a":[450,"autumn","r132-native-fresh-galium-450-autumn"],
 "r450-u":[450,"summer","r132-native-fresh-origanum-450-summer"],
};
function validate(base,a,n) {
  const m=a.audit,x=z=>m.sign===1?z:n-1-z;
  const at=(z,y)=>(x(z)*n+y)*4;
  const g=(z,y)=>a.cells[at(z,y)];
  const h=z=>a.height[x(z)];
  assert.deepEqual(base.ledger,a.ledger);
  assert.deepEqual(base.heat,a.heat);
  assert.equal(base.openingTicks??0,a.openingTicks);
  assert.equal(base.terrain.simulationSeed,a.terrain.simulationSeed);
  assert(m.tLine-m.hLine>=.19*n&&m.tail0-m.head1>=.36*n);
  assert.equal(m.water,m.headW+m.tailW);assert(m.paid>0&&m.paid<=m.donorW);
  assert.equal(m.oldSoil,m.newSoil);
  for(const [lo,hi,line] of [[m.head0,m.head1,m.hLine],[m.tail0,m.tail1,m.tLine]]){
    for(let z=lo;z<hi;z++){
      assert.equal(g(z,line-1),species.Empty);
      for(let y=line;y<h(z);y++)assert.equal(g(z,y),species.Water);
      assert.equal(g(z,h(z)),species.Soil);
      assert.equal(a.cells[at(z,h(z))+2],6);
      assert.equal(g(z,h(z)+1),species.Soil);
      assert.equal(a.cells[at(z,h(z)+1)+2],6);
    }
  }
  // No modeled liquid is painted in the corridor; the physically
  // existing uphill surface is open at its own water row.
  assert.equal(g(m.head1-1,m.hLine),species.Water);
  assert.equal(g(m.head1,m.hLine),species.Empty);
  assert.equal(g(m.head1,m.hLine+1),species.Soil);
  for(let z=m.head1+1;z<m.tail0;z++)assert(h(z)>=h(z-1)&&h(z)<=h(z-1)+1);
  for(const z of m.gates){
    assert(z>m.head1&&z<m.tail0&&h(z)>m.hLine&&h(z)<m.tLine);
    for(let y=0;y<h(z);y++)assert.notEqual(g(z,y),species.Water);
  }
  const seeded=m.habitats.map(([lo,hi])=>{
    let hits=0;
    for(let z=lo;z<hi;z++) if(g(z,h(z)-1)===species.Seed&&g(z,h(z))===species.Soil
        &&a.cells[at(z,h(z))+1]>0&&a.cells[at(z,h(z))+2]>=3)hits++;
    return hits;
  });
  assert(seeded.every(k=>k>=3));
  assert(m.habitats[1][0]-m.habitats[0][1]>=.35*n);
  return {geom:m,seeded,surfaceSha:sha(Buffer.from(a.height.buffer)),cellsSha:sha(a.cells)};
}
if(mode==="geometry"){
  const rows=[],fresh=[];
  for(const n of [300,450])for(const suite of ["original","fresh"])for(let k=1;k<=(suite==="original"?24:12);k++){
    const seed=(suite==="original"?"R132-geometry-independent-":"R132B-extra-frozen-runoff-geometry-")+String(k).padStart(2,"0");
    const base=stock(n,seed,"spring"),raw=generateWorld(n,seed,"grassland",species);
    assert.deepEqual(base.cells,raw.cells);
    assert.deepEqual(base.heat,raw.heat);
    let result=null,failure=null;
    try {
      const a=runoff(n,seed,"spring"),b=runoff(n,seed,"spring");
      assert.deepEqual(a,b);
      result=validate(base,a,n);
    } catch(e) {failure=e.message;}
    (suite==="original"?rows:fresh).push({n,k,seed,heldOut:k>(suite==="original"?16:4),result,failure,stockCellsSha:sha(base.cells)});
  }
  let good=true;
  for(const n of [300,450]){
    const s=rows.filter(x=>x.n===n);
    const hold=s.filter(x=>x.heldOut&&x.result);
    const tune=s.filter(x=>!x.heldOut&&x.result);
    good&&=hold.length>=7&&tune.length>=14&&new Set(hold.map(x=>x.result.geom.sign)).size===2;
    good&&=new Set(hold.map(x=>x.result.surfaceSha)).size===hold.length;
    const r=fresh.filter(x=>x.n===n);
    const newHold=r.filter(x=>x.heldOut&&x.result);
    const newDev=r.filter(x=>!x.heldOut&&x.result);
    good&&=newHold.length>=7&&newDev.length>=3&&new Set(newHold.map(x=>x.result.geom.sign)).size===2;
    good&&=new Set(newHold.map(x=>x.result.surfaceSha)).size===newHold.length;
  }
  writeFileSync(where,JSON.stringify({status:good?"R132_GEOMETRY_ADMITS_NATIVE_RUNOFF":"R132_GEOMETRY_REJECTED",rows,fresh},null,2)+"\n");
  if(!good)process.exitCode=2;
}else if(mode==="native") {
  const label=process.argv[4],arm=process.argv[5];
  const [n,season,seed]=native[label];
  assert(["stock","runoff"].includes(arm));
  const base=stock(n,seed,season),a=runoff(n,seed,season);
  const signature=validate(base,a,n);
  const data=arm==="stock"?base:a;
  const heat=Buffer.alloc(n*n*2);data.heat.forEach((h,i)=>heat.writeInt16LE(h,2*i));
  mkdirSync(where,{recursive:true});
  writeFileSync(join(where,"cells.bin"),data.cells);
  writeFileSync(join(where,"heat.bin"),heat);
  writeFileSync(join(where,"open.json"),JSON.stringify({label,arm,n,season,seed,env:"grassland",evolution:base.terrain.simulationSeed,openingTick:base.openingTicks??0,
    ShaCells:sha(data.cells),ShaHeat:sha(heat),candidateOpening:signature,casesShareLedger:data.ledger,
    W:data.ledger.liquid+data.ledger.soilWater,N:data.ledger.minerals+data.ledger.seeds,
    Seed:data.ledger.seeds,Water:data.ledger.liquid},null,2)+"\n");
}else {throw new Error("known release-independent geometry or native case required");}

