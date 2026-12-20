// Isolated optional v2 floor. Exchange existing entire particles, not virtual resources.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const H=b=>createHash("sha256").update(b).digest("hex");
const [input,output,arm]=process.argv.slice(2);
assert.ok(input&&output&&["rock","porous"].includes(arm));
const m=JSON.parse(readFileSync(join(input,"meta.json")));
const cell=readFileSync(join(input,"cells.bin"));
const heat=readFileSync(join(input,"heat.bin"));
const n=m.n;
assert.equal(m.arm,"v2");
assert.ok(["300-1","300-4","300-5","450-1","450-4","450-5"].includes(m.label));
assert.equal(m.hash,H(cell));assert.equal(m.heat,H(heat));
assert.equal(cell.length,4*n*n);
const raw=Buffer.from(cell);
const atm=(x,y)=>x*n+y,kind=i=>cell[4*i],kindAfter=i=>raw[4*i];
const bytes=(q,i)=>[...q.subarray(4*i,4*i+4)];
const touched=new Set(), swaps=[], banks=[],ports=[];
let water=0;
for(let b=0;b<2;b++){
 const [lo,hi,line,volume]=m.pools[b];
 assert.ok(lo>2&&hi<n-3&&line>1&&line<n-2);
 const bank=[lo-1,hi+1].map(x=>{
   assert.ok([0,19].includes(kind(atm(x,line-1))));
   const bed=atm(x,line);
   assert.equal(kind(bed),22);
   assert.ok(cell[4*bed+1]>0&&cell[4*bed+2]>0&&heat.readInt16LE(2*bed)>0);
   assert.equal(kind(atm(x===lo-1?x+1:x-1,line)),3,"actual unaltered side contact");
   return [x,bed];
 });
 banks.push(bank);
 let seen=0;
 for(let x=lo;x<=hi;x++){
   let y=line;
   while(y<n-1&&kind(atm(x,y))===3){seen++;y++;}
   assert.ok(y>line&&y+3<n-1);
   const floor=atm(x,y);
   assert.equal(kind(floor),22,"unchanged archived floor is Soil");
   let j=y+1;
   while(j<n-1&&kind(atm(x,j))===22)j++;
   assert.ok(j>=y+3&&j+1<n);
   const rock=atm(x,j);
   assert.equal(kind(rock),13);
   assert.ok([13,1].includes(kind(rock+1)),"existing bedrock is supported");
   assert.ok(!touched.has(floor)&&!touched.has(rock));
   touched.add(floor);touched.add(rock);
   const pre=[bytes(cell,floor),bytes(cell,rock)];
   if(x===lo+1||x===hi-1){
     const direction=x===lo+1?-1:1;
     assert.equal(y,line+1,"fixed shallow contact; no alternate-location search");
     assert.equal(kind(floor-1),3);
     const sx=x+direction*2;
     const route=[floor,floor+1,atm(x+direction,y+1),atm(sx,y+1),atm(sx,y),atm(sx,line)];
     assert.ok(route.every(p=>kind(p)===22&&cell[4*p+1]>0&&heat.readInt16LE(2*p)>0));
     ports.push({b,x,soil:floor,water:floor-1,bedrock:rock,bank_x:sx,route});
     if(arm==="porous") { touched.delete(floor);touched.delete(rock);continue; }
   }
   raw.set(pre[1],floor*4);raw.set(pre[0],rock*4);
   swaps.push({b,x,floor,rock,pre});
 }
 assert.equal(seen,volume);
 water+=seen;
}
const tally=b=>{
 let w=0,n=0,s=0;const c={};
 for(let i=0;i<b.length;i+=4){
  const k=b[i],a=b[i+1],d=b[i+2];
  assert.ok([0,1,3,13,19,22].includes(k));c[k]=(c[k]??0)+1;
  if(k===3)w++;
  if(k===22){n+=a;w+=d;}
  if(k===19){s++;w+=d&15;n+=1+(d>>4);}
 }
 return [w,n,s,c];
};
const counts=tally(cell);assert.deepEqual(counts,tally(raw));assert.deepEqual(counts.slice(0,3),[m.water,m.mineral,m.seeds]);
for(let i=0;i<n*n;i++){
 if(!touched.has(i))assert.ok(cell.subarray(4*i,4*i+4).every((v,k)=>v===raw[4*i+k]));
}
assert.equal(touched.size,2*swaps.length);
assert.equal(ports.length,4);
for(const p of ports){
  const roof=p.route.slice(1);
  assert.ok(roof.every(i=>kindAfter(i)===22));
  assert.equal(kindAfter(p.soil),arm==="porous"?22:13);
  assert.equal(kindAfter(p.bedrock),arm==="porous"?13:22);
  assert.equal(kindAfter(p.water),3);
  if(arm==="porous"){
    assert.deepEqual(bytes(raw,p.soil),bytes(cell,p.soil));
    assert.deepEqual(bytes(raw,p.bedrock),bytes(cell,p.bedrock));
  }
}
assert.equal(swaps.length+Number(arm==="porous")*ports.length,m.pools.reduce((a,[lo,hi])=>a+hi-lo+1,0));
for(const r of swaps){
 assert.equal(kindAfter(r.floor),13);
 assert.equal(kindAfter(r.floor+1),22,"rock does not hang over a void");
 assert.equal(kindAfter(r.floor-1),3,"above remains the actual original liquid");
 assert.equal(kindAfter(r.rock),22);
 assert.deepEqual(bytes(raw,r.rock),r.pre[0],"finite wet fertile soil preserved whole");
}
for(const bank of banks.flat())assert.deepEqual(bytes(raw,bank[1]),bytes(cell,bank[1]));
const receipt={key:m.label,seed:m.seed,n,water,mineral:m.mineral,W:m.water,opening_seeds:m.seeds,bank: banks,
  swaps,ports,arm,heat:m.heat,source:m.hash,result:H(raw),same_opening_waterline:true,same_resource_ledger:true};
mkdirSync(output);
writeFileSync(join(output,"cells.bin"),raw);
writeFileSync(join(output,"heat.bin"),heat);
writeFileSync(join(output,"meta.json"),JSON.stringify({...m,arm,hash:receipt.result}));
writeFileSync(join(output,"receipts.json"),JSON.stringify(receipt)+"\n");
console.log("POND_ROCK_INPUT",JSON.stringify({label:m.label,arm,ports:ports.length,swaps:swaps.length,water,source:m.hash,result:receipt.result,banks}));

