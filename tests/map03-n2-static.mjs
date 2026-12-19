import assert from 'node:assert/strict';
import {createHash} from 'node:crypto';
import {mkdirSync,writeFileSync} from 'node:fs';
import {makeBenches} from './fixtures/map03-n2-benches.mjs';
const hash=b=>createHash('sha256').update(b).digest('hex');
const air=0,water=3,seedId=19,soil=22;
const i4=(n,x,y)=>(x*n+y)*4;
const at=(n,b,x,y)=>b.cells[i4(n,x,y)];
function scan(n,b){
  const ground=[],waterTops=[],seedCols=[],stock={waterCells:0,soilWater:0,soilMinerals:0,grassSeeds:0,seedWater:0,seedMinerals:0},geometry=b.cells.slice(),materials={},profiles=[];
  const seedBytes=[];
  for(let x=0;x<n;x++){
    let top=null,liquid=null,wetCount=0,dirt=0,rock=0,prev=0,seenDirt=false;
    for(let y=0;y<n;y++){
      const j=x*n+y,i=j*4,[id,a,z,t]=b.cells.subarray(i,i+4);
      materials[id]=(materials[id]||0)+1;
      if (id===seedId) {
        seedCols.push({x,y});seedBytes.push([id,a,z,t].join(':'));
        stock.grassSeeds++;stock.seedWater+=z&15;stock.seedMinerals+=1+(z>>4);
        geometry.fill(0,i,i+4);
      }
      if([soil,13,1].includes(id)&&top===null) top=y;
      if(id===water){assert(!seenDirt);liquid??=y;wetCount++;stock.waterCells++;}
      if(id===soil){assert(!rock);seenDirt=true;dirt++;stock.soilMinerals+=a;stock.soilWater+=z;}
      if(id===13)rock++;
      if(id===1)assert.equal(y,n-1);
      if(prev===water&&id!==water)assert.equal(id,soil);
      prev=id;
    }
    assert(top!==null&&dirt>=3&&rock>0);assert.equal(at(n,b,x,n-1),1);
    if(liquid!==null)assert.equal(wetCount,top-liquid);
    ground.push(top);waterTops.push(liquid);profiles.push([top,dirt,b.cells[i4(n,x,top)+1],b.cells[i4(n,x,top)+2]]);
  }
  for(const q of seedCols)assert.equal(q.y,ground[q.x]-1);
  const xs=seedCols.map(q=>q.x),halves=[xs.filter(x=>x<n/2),xs.filter(x=>x>=n/2)];
  const focal=halves.map(group=>group.filter(c=>group.length===9&&!group.includes(c-1)&&!group.includes(c+1)&&
    Array.from({length:8},(_,i)=>i+2).every(r=>Number(group.includes(c-r))+Number(group.includes(c+r))===1)));
  const lakes=[];
  for(let x=0;x<n;x++)if(waterTops[x]!==null){
    const l=lakes.at(-1);if(l&&l.end===x-1)l.end=x;else lakes.push({start:x,end:x,top:waterTops[x]});
    assert.equal(waterTops[x],lakes.at(-1).top);
  }
  const enclosed=lakes.length===1&&lakes.every(l=>l.start>0&&l.end<n-1&&ground[l.start-1]<=l.top&&ground[l.end+1]<=l.top);
  const suitable=x=>{
    if(x<0||x>=n||waterTops[x]!==null)return false;
    const y=ground[x],i=i4(n,x,y);
    return b.cells[i]===soil&&b.cells[i+1]>0&&b.cells[i+2]>0&&b.heat[i/4]>0&&b.heat[i/4-1]>=3&&b.heat[i/4-1]<=42&&at(n,b,x,y-2)===air&&[air,seedId].includes(at(n,b,x,y-1));
  };
  function bench(c){
    if(c===null)return null;
    let symmetric=true,wetBed=true;
    for(let r=1;r<=12;r++){
      const left=c-r,right=c+r;
      wetBed&&=suitable(left)&&suitable(right)&&Math.abs(ground[left]-ground[left+1])<=1&&Math.abs(ground[right]-ground[right-1])<=1;
      if(ground[left]!==ground[right]){symmetric=false;continue;}
      // Check the entire mirror column: ignoring *only seed occupancy*, not soil texture/heat or hidden sublayers.
      for(let y=0;y<n;y++){
        const l=i4(n,left,y),h=i4(n,right,y);
        if(b.heat[l/4]!==b.heat[h/4]||geometry[l]!==geometry[h]||geometry[l+1]!==geometry[h+1]||geometry[l+2]!==geometry[h+2]||geometry[l+3]!==geometry[h+3]){symmetric=false;break;}
      }
    }
    const runs=[-1,1].map(dir=>{let count=0;for(let x=c+dir;x>=0&&x<n;x+=dir){
      if(!suitable(x)||at(n,b,x,ground[x]-1)!==air||Math.abs(ground[x]-ground[x-dir])>1)break;count++;
    }return count;});
    const adj=[];const y=ground[c]-1;
    for(let x=c-1;x<=c+1;x++)for(let yy=y-1;yy<=y+1;yy++){
      const i=i4(n,x,yy);adj.push(...b.cells.subarray(i,i+4),b.heat[i/4]);
    }
    const group=xs.filter(x=>Math.abs(x-c)<=9),signed=group.map(x=>x-c);
    return {c,y,wetBed:wetBed&&suitable(c),symmetric,runs,longest:Math.max(...runs),side:Math.sign(runs[1]-runs[0]),signed,
      radial:signed.map(d=>Math.abs(d)).sort((a,b)=>a-b),fixed3:hash(JSON.stringify(adj)),
      sampleProfiles:profiles.slice(c-12,c+13),slopeRange:[Math.min(...ground.slice(c-12,c+13)),Math.max(...ground.slice(c-12,c+13))]};
  }
  const regions=[];let active;
  for(let x=0;x<=n;x++){
    const ok=x<n&&suitable(x);
    if(active&&(!ok||Math.abs(ground[x]-ground[x-1])>1)){if(active.hi-active.lo+1>=Math.ceil(.02*n)&&active.seeds>0)regions.push(active);active=null;}
    if(ok){active??={lo:x,hi:x,seeds:0};active.hi=x;if(at(n,b,x,ground[x]-1)===seedId)active.seeds++;}
  }
  const twoRegions=regions.some((r,i)=>regions.slice(i+1).some(other=>other.lo-r.hi-1>=Math.ceil(.025*n)));
  const qualities=seedCols.map(({x,y})=>{
    const q=[b.heat[x*n+y]];for(let d=1;d<=3;d++){const i=i4(n,x,y+d);q.push(...b.cells.subarray(i,i+4),b.heat[i/4]);}return q.join('.');
  }).sort();
  return {focal,benches:focal.map(v=>bench(v.length===1?v[0]:null)),stock,materials,seedBytes:seedBytes.sort(),qualities,
    terrain:hash(geometry),heat:hash(Buffer.from(b.heat.buffer)),array:hash(b.cells),enclosed,lakes,twoRegions,regions,ground};
}
const rows=[],negative=[];
for(const n of [300,450])for(let k=1;k<=16;k++){
  const seed='rw2-N2-dev-'+String(k).padStart(2,'0'),boards={},arm={};
  for(const id of ['A','B','C']){
    boards[id]=makeBenches(n,seed,id);arm[id]=scan(n,boards[id]);
    const s=arm[id];assert.equal(s.stock.grassSeeds,18);assert.equal(s.seedBytes.every(v=>v==='19:30:0:0'),true);
    for(const key of ['stock','materials','seedBytes','qualities','terrain','heat','ground','lakes'])assert.deepEqual(s[key],arm.A[key]);
  }
  const reasons=[];if(Object.values(arm).some(s=>!s.enclosed||!s.twoRegions))reasons.push('water-or-regions');
  for(let j=0;j<2;j++){
    const [a,b,c]=['A','B','C'].map(id=>arm[id].benches[j]);
    if(!a||!b||!c){reasons.push('ambiguity'+j);continue;}
    assert.equal(a.c,b.c);assert.equal(a.c,c.c);assert.equal(a.fixed3,b.fixed3);assert.equal(a.fixed3,c.fixed3);
    assert.deepEqual(a.radial,b.radial);assert.deepEqual(a.radial,c.radial);
    if([a,b,c].some(z=>!z.wetBed||!z.symmetric))reasons.push('wet-or-mirror'+j);
    if(!(c.longest>a.longest&&c.longest>b.longest))reasons.push('no-longer-corridor'+j);
    const positive=q=>q.signed.filter(x=>x>0).length;assert.equal(positive(a),4);assert.equal(positive(b),4);assert([0,8].includes(positive(c)));
    if(k===1&&j===0){
      const x=a.c,y=arm.A.ground[x-5],z=i4(n,x-5,y);
      const dry={heat:boards.A.heat,cells:boards.A.cells.slice()};dry.cells[z+2]=0;dry.cells[i4(n,x+5,y)+2]=0;
      const uneven={heat:boards.A.heat,cells:boards.A.cells.slice()};uneven.cells[z+4*4+1]++;
      const d=scan(n,dry).benches[0],u=scan(n,uneven).benches[0];assert(d.symmetric&&!d.wetBed&&u.wetBed&&!u.symmetric);
      negative.push({n,dryMirrorRejected:true,asymmetricSupportRejected:true});
    }
  }
  for(const id of ['A','B','C']){delete arm[id].ground;}
  const row={n,seed,pass:reasons.length===0,reasons,arm};rows.push(row);
  console.log('N2_ROW',JSON.stringify({n,k,pass:row.pass,reasons,focal:arm.A.focal,corridor:['A','B','C'].map(id=>arm[id].benches.map(x=>x?.longest??null))}));
}
const summary=[300,450].map(n=>{
 const set=rows.filter(x=>x.n===n),wins=set.filter(x=>x.pass).length;
 const ranges={};for(const id of ['A','B','C']){const arr=set.flatMap(r=>r.arm[id].benches.map(b=>b?.longest).filter(Number.isFinite));ranges[id]=arr.length?[Math.min(...arr),Math.max(...arr)]:null;}
 const cOpenRight=[0,1].map(i=>set.filter(r=>r.arm.C.benches[i]?.signed.every(d=>d<=0)).length);
 const unique=set.every(r=>r.arm.C.benches.every(Boolean));if(unique)assert.deepEqual(cOpenRight,[8,8]);
 return {n,maps:set.length,wins,required:12,pass:wins>=12,ranges,cOpenRight,orientationsMeasured:unique,distinctTerrainHashes:new Set(set.map(r=>r.arm.A.terrain)).size};
});
mkdirSync('evidence',{recursive:true});writeFileSync('evidence/boards.json',JSON.stringify({rows,negative}));writeFileSync('evidence/summary.json',JSON.stringify(summary,null,2));
console.log('N2_SUMMARY',JSON.stringify(summary));console.log('N2_NEGATIVES',JSON.stringify(negative));console.log('N2_GATE',summary.every(s=>s.pass)?'STATIC_PASS_ONLY':'STOP_NO_KINETIC');
