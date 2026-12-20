// New optional MAP-02 setup only. Liquid, geological materials and RNG are unchanged.
import assert from "node:assert/strict";
import {createHash} from "node:crypto";
import {mkdirSync,readFileSync,writeFileSync} from "node:fs";
import {join} from "node:path";
const H=x=>createHash("sha256").update(x).digest("hex");
const [input,output]=process.argv.slice(2);
assert.ok(input&&output&&process.argv.length===4);
const m=JSON.parse(readFileSync(join(input,"meta.json")));
assert.ok(m.arm==="v2"&&["300-1","300-4","300-5","450-1","450-4","450-5"].includes(m.label));
const original=readFileSync(join(input,"cells.bin"));
const heat=readFileSync(join(input,"heat.bin"));
const n=m.n, area=n*n;
assert.equal(original.length,area*4);assert.equal(heat.length,2*area);
assert.equal(H(original),m.hash);assert.equal(H(heat),m.heat);
const cells=Buffer.from(original), soil=22, water=3;
const ids=(x,y)=>x*n+y,kind=i=>original[4*i], w=i=>original[4*i+2], here=i=>cells[4*i+2];
const temperature=i=>heat.readInt16LE(i*2);
const ground=new Map(), opened=[];
for(let x=0;x<n;x++){
 const p=Array.from({length:n},(_,y)=>ids(x,y)).filter(i=>kind(i)===soil);
 assert.ok(p.length>=3&&p.every((i,j)=>i===p[0]+j&&w(i)<=6));
 assert.ok([1,13].includes(kind(p.at(-1)+1)),"actual original underlying geologic material");
 ground.set(x,p);
}
const fills=[], start=[0,0], shore=[0,0,0,0], donorSpace=[];
const mapSeedX=new Set(m.positions.map(v=>v.x));
const zones=new Set();
for(const [k, [lo,hi,line,volume]] of m.pools.entries()){
 let lake=0;
 for(let x=lo;x<=hi;x++){
  assert.ok(!zones.has(x));zones.add(x);
  const p=ground.get(x);
  assert.ok(p[0]%n>line&&kind(p[0]-1)===water);
  for(let i=ids(x,line);i<p[0];i++){
   assert.equal(kind(i),water);opened.push(i);lake++;
  }
  for(const i of p){
   assert.ok(temperature(i)>0,"do not spend water on frozen soil");
   if(w(i)<6){fills.push([i,w(i),6,k]);start[k]+=6-w(i);}
  }
 }
 assert.equal(lake,volume);
 for(let side=0;side<2;side++){
  for(let d=1;d<=4;d++){
   const x=side===0?lo-d:hi+d,z=k*2+side,p=ground.get(x);
   assert.ok(!zones.has(x));zones.add(x);
   assert.ok(p.length>=6&&p[0]%n===line);
   const target=d<=2?5:4;
   for(const i of p.slice(0,6)){
    assert.ok(temperature(i)>0);
    if(w(i)<target){fills.push([i,w(i),target,2+z]);shore[z]+=target-w(i);}
   }
  }
 }
}
assert.equal(opened.length,m.pools.reduce((a,p)=>a+p[3],0));
const need=[...start,...shore].reduce((a,b)=>a+b,0);
for(const [x, p] of ground.entries()){
 if(zones.has(x)||[-2,-1,0,1,2].some(z=>mapSeedX.has(x+z)))continue;
 for(let d=12;d<p.length;d++)if(temperature(p[d])>0&&w(p[d])>2)donorSpace.push([p[d],d]);
}
const reservoir=donorSpace.reduce((a,[i])=>a+w(i)-2,0);
assert.ok(reservoir>=need,"insufficient stock finite deep water; decline, never draw liquid or add water");
donorSpace.sort(([i,d],[j,e])=>e-d||i-j);
const debits=new Map();let left=need;
for(let level=6;level>=3&&left;level--)for(const [i] of donorSpace){
 if(!left)break;
 if(here(i)!==level)continue;
 if(!debits.has(i))debits.set(i,w(i));
 cells[4*i+2]--;left--;
}
assert.equal(left,0);
const recipients=new Set();
for(const [i,b,a] of fills){
 assert.ok(!recipients.has(i)&&!debits.has(i)&&here(i)===b);recipients.add(i);cells[4*i+2]=a;
}
const donors=[...debits].map(([i,pre])=>[i,pre,here(i)]);
assert.equal(donors.reduce((a,[,b,c])=>a+b-c,0),need);
let finalW=0, openingW=0;
for(let i=0;i<area;i++){
 const [s,a,b,c]=original.subarray(i*4,i*4+4);
 assert.equal(cells[i*4],s);assert.equal(cells[i*4+1],a);assert.equal(cells[i*4+3],c);
 if(!recipients.has(i)&&!debits.has(i))assert.equal(cells[i*4+2],b);
 if(debits.has(i))assert.ok(s===soil&&here(i)>=2&&i%n-ground.get(Math.floor(i/n))[0]%n>=12);
 if(recipients.has(i))assert.ok(s===soil&&here(i)<=6);
 if(s===soil){openingW+=b;finalW+=here(i);}
}
assert.equal(openingW,finalW);
assert.ok(opened.every(i=>kind(i)===water&&cells[4*i]===water));
const digest=H(cells);
assert.notEqual(digest,m.hash);
const receipt={case:m.label,n,source:m.hash,result:digest,heat:m.heat,
 opening_liquid:opened.length,actual_total_w:m.water,actual_total_n:m.mineral,opening_seeds:m.seeds,
 bottom_w:start,shore_w:shore,soil_w_before:openingW,soil_w_after:finalW,amount:need,donor_space:reservoir,
 floors_all_to_capacity:true,retained_real_liquid:true,changes_only_soil_w:true,fills,donors};
mkdirSync(output);
writeFileSync(join(output,"cells.bin"),cells);
writeFileSync(join(output,"heat.bin"),heat);
writeFileSync(join(output,"meta.json"),JSON.stringify({...m,arm:"prewet",hash:digest}));
writeFileSync(join(output,"prewet.json"),JSON.stringify(receipt)+"\n");
console.log("POND_PREWET_INPUT",JSON.stringify({case:m.label,n,liquid:opened.length,source:m.hash,result:digest,
 amount:need,bottom_w:start,shore_w:shore,deep_available:reservoir}));
