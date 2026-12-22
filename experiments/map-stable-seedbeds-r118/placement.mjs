// Test-only matched starting-seed placement on unchanged stock v1 terrain.
// No production generator change, new biological RNG, or simulation state.
import assert from "node:assert/strict";

export function matchedSeedbeds(world,size,ids){
  assert([300,450].includes(size));
  const {cells,heat,height,waterMask}=world;
  const off=(x,y)=>(x*size+y)*4;
  const role=(x,y)=>cells[off(x,y)];
  const site=x=>[x,height[x]-1];
  const loc=x=>off(...site(x));
  const physics=(x,original=false)=>{
    if(x<2||x>=size-2||waterMask[x])return null;
    const [_,y]=site(x), i=loc(x), base=off(x,y+1);
    if(y<2||y+3>=size||cells[i]!== (original?ids.Seed:ids.Empty)||
       cells[base]!==ids.Soil||!cells[base+1]||!cells[base+2]||
       role(x,y+2)!==ids.Soil||heat[base/4]<=0)return null;
    const support=[x-1,x+1].map(j=>Number(role(j,y+1)===ids.Soil)+Number(role(j,y+2)===ids.Soil));
    const grade=[x-2,x-1,x+1,x+2].reduce((sum,j)=>sum+Math.abs(height[j]-height[x]),0);
    return {x,y,i,water:cells[base+2],minerals:cells[base+1],temp:heat[i/4],
        sideSoil:support[0]+support[1],grade,score:4*(support[0]+support[1])-grade};
  };
  const seeds=[];
  for(let x=0;x<size;x++){
    const i=loc(x);
    if(cells[i]===ids.Seed){
      assert.deepEqual(Array.from(cells.slice(i,i+4)),[ids.Seed,30,0,0]);seeds.push(x);
    }
  }
  assert.equal(seeds.length,world.ledger.seeds);
  const choices=[];
  for(let i=0;i<seeds.length;i++){
    const x=seeds[i];
    if((i>0&&x-seeds[i-1]<9)||(i+1<seeds.length&&seeds[i+1]-x<9))continue;
    if(waterMask.slice(Math.max(0,x-2),Math.min(size,x+3)).some(Boolean))continue;
    const home=physics(x,true),a=physics(x-2),b=physics(x+2);
    if(!home||!a||!b||[a,b].some(v=>v.water!==home.water||v.minerals!==home.minerals||v.temp!==home.temp))continue;
    const [good,mirror]=a.score>b.score?[a,b]:[b,a];
    if(good.score<home.score+2||good.score<mirror.score+2)continue;
    choices.push({home,good,mirror});
  }
  const replace=(key)=>{
    const c=cells.slice();const expected=new Set();
    for(const x of choices){
      const i=x.home.i,j=x[key].i;
      assert.notEqual(i,j);assert(!expected.has(i)&&!expected.has(j));
      expected.add(i);expected.add(j);
      const payload=c.slice(i,i+4);
      assert.deepEqual(Array.from(payload),[ids.Seed,30,0,0]);assert.deepEqual(Array.from(c.slice(j,j+4)),[ids.Empty,0,0,0]);
      c.fill(0,i,i+4);c.set(payload,j);
    }
    let count=0;let last=-4;let actualChanged=0;
    for(let i=0;i<c.length;i+=4){
      let same=true;for(let j=0;j<4;j++)if(c[i+j]!==cells[i+j])same=false;
      assert.equal(!same,expected.has(i));actualChanged+=Number(!same);
      if(c[i]===ids.Seed){
        const x=Math.floor(i/(4*size));assert(x-last>=3);last=x;count++;
      }
    }
    assert.equal(actualChanged,2*choices.length);assert.equal(count,seeds.length);
    return c;
  };
  return {stock:cells,stable:replace("good"),mirror:replace("mirror"),
     openingSeeds:seeds.length,choices};
}
