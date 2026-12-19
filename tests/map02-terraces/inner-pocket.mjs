// Reversible inner-bank pocket with paired real seed and no-seed observations.
import assert from "node:assert/strict";
import { createHash } from "node:crypto";
import { readFileSync,writeFileSync } from "node:fs";
import { plan,ids } from "./inner-pocket-plan.mjs";
import { retainedBalance } from "./parity-split.mjs";
const pins={"300/8/0":[["7a9c90d27281728d0f945a14c74a0ed57559bf3f8119b13fb45d9796496fd6a9",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8867},false,true,0],["af2bc3251cd86d0e78594b21c0cf331c0f16b4ccfe43a51fd3150c8c856b7a18",null,0,{"water":1,"span":1,"depth":1,"stood":6,"failedTicks":8961,"dryTicks":0},false,true,30]],"300/8/1":[["0a46a34704564a9ae2e771e9cacae33e7a1b520727d586760de70188dff23232",1216,95,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8879},false,true,0],["19a5e1fac2c29e62200bfcedc9dd309c75f6717422e1fcee8972e8802e2d83a4",1216,187,{"water":1,"span":1,"depth":1,"stood":4,"failedTicks":8961,"dryTicks":0},false,true,10]],"450/2/0":[["d43c3340c23b876d7926e90d99a3ffd5f60757f7623c63195b3ef5727ed1233e",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8679},false,true,0],["cd2aae1304efb85eceefa4ade458c1319181b3ed41aeebc6afe4468c90a99fa6",2304,233,{"water":375,"span":112,"depth":4,"stood":376,"failedTicks":0,"dryTicks":0},true,true,404]],"450/2/1":[["6b31866162f66dcbcf02c888786d54ff2e8c57dac9035563fc46839cce10878b",9280,131,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8725},false,true,0],["a7ba4e558ddefcb2af3a1c0aa9b33eece332d61be44c6a6e9410e3a477cdfda5",null,0,{"water":326,"span":111,"depth":3,"stood":327,"failedTicks":0,"dryTicks":0},true,true,375]],"450/8/0":[["b7da9739840093fab98db313eb08243dba2f056535f2b4f4862c4bdad13a76cc",1408,181,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8848},false,true,0],["830200b1869c201aa15dfc1066b4e66c1b2c57f70c34ce9159ee9aa58632cd01",null,0,{"water":16,"span":16,"depth":1,"stood":38,"failedTicks":8961,"dryTicks":0},false,true,63]],"450/8/1":[["96d4938a3a83ca80b9e4f0b45d7fe5403390cbf30dbb87f7915d63a38e9ff30c",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8799},false,true,0],["85acb26c57efaa367ed3226f7951dd11b720adc461c43450daf3d3022492b6f7",2176,163,{"water":10,"span":10,"depth":1,"stood":28,"failedTicks":8961,"dryTicks":0},false,true,37]],"450/5/0":[["1389da9de4bec437778d7d9a0528c6cc24e92ef5e8d0fd4585cd9d7a2a579ff2",9088,149,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8824},false,true,0],["c249c566eab6eb52aba890472c28eef36d165990861e1bd02bc730d103885a85",9088,149,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8744},false,true,0]],"450/5/1":[["64d1258019abb2a0fd0bb772f544fb68ba95c57c36cd9c89eb7deba4ec675188",2304,110,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8846},false,true,0],["74f7e5d01ae473c53f070cacf322e7b1b0f96a62e71876f1ccf61f49796eb0d9",1600,151,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8753},false,true,0]],"300/14/0":[["f995d1de83ec0c596ffbbee14dfc48b85ec6175b01465e0b7a5d6eb76e85ef8a",1984,92,{"water":5,"span":5,"depth":1,"stood":24,"failedTicks":8961,"dryTicks":0},false,true,47],["b9ac8f0b5250d8f72c645a24051aeae0920c24688c1e84d7b3146f5bb732fe6d",null,0,{"water":226,"span":71,"depth":4,"stood":227,"failedTicks":0,"dryTicks":0},true,true,240]],"300/14/1":[["9cf30beae54708114d400ab5d56c8acae023103098fd4a9481ddc601144270de",null,0,{"water":18,"span":18,"depth":1,"stood":41,"failedTicks":8961,"dryTicks":0},false,true,59],["2f72eadb08dc3953906e223d7c6349ab59d88766aa777d0fa4393dee2f0c0d3f",null,0,{"water":246,"span":71,"depth":4,"stood":246,"failedTicks":0,"dryTicks":0},true,true,269]],"300/2/0":[["1459550ee6a431e6a4b26263b8dccf34c862596cfeb2854451410579995f33ec",2112,95,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8685},false,true,1],["005aa5f9a6a0ae2de4f8728210a5f3df2e5437ebb89b02d4f819ceff32173662",null,0,{"water":82,"span":46,"depth":2,"stood":125,"failedTicks":1451,"dryTicks":0},false,true,153]],"300/2/1":[["5f0053d8c3b198f4aec2cf2ce4f002c42c50b549ddad434cf801aa38865bef55",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8587},false,true,0],["247b809fb1450ee9d6f9b152f25cc4ea18f8b76a050911113cf1c3b36ca5c54d",null,0,{"water":57,"span":40,"depth":2,"stood":105,"failedTicks":3121,"dryTicks":0},false,true,132]],"300/5/0":[["742d16d981be2d9916f7baff09ad87c7a7d2c953245218364754cc196b0edaac",1344,96,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8848},false,true,0],["d9e3591be5cb8d917d9335905a67fd662d3f7844450c347c6936d4c96c51c032",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8799},false,true,0]],"300/5/1":[["a971a9dbf293ea6d58f34861bd60003fbc1fa69d54e66388a3d28972ff1933c5",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8850},false,true,0],["90d11e27e2022ffff57e7c2ffe18ce6c2e135fff414d74ac560f590e19daa8d2",null,0,{"water":0,"span":0,"depth":0,"stood":0,"failedTicks":8961,"dryTicks":8841},false,true,0]],"450/14/0":[["14e7b0a7ce5c1d7b258acf341eb0ff922eb61337bd0856cac49b7a0a2d433bfe",null,0,{"water":15,"span":15,"depth":1,"stood":62,"failedTicks":8961,"dryTicks":0},false,true,67],["0c7302ec99636c63affeeb7752959a1edc883d3e5844db6c184fe12ef394afad",1472,271,{"water":616,"span":110,"depth":6,"stood":618,"failedTicks":0,"dryTicks":0},true,true,656]],"450/14/1":[["21c1f495d5e36352766fe1511229b8a505d2cac6729d0dc0e95bfe87643e7323",1344,136,{"water":40,"span":38,"depth":1,"stood":101,"failedTicks":8949,"dryTicks":0},false,true,129],["b61597f61610ae036c4a7f52e5120a6cf377af2ee49fe5ed1fd3d87b16fe141e",2176,107,{"water":677,"span":111,"depth":7,"stood":678,"failedTicks":0,"dryTicks":0},true,true,726]],"300/11/0":[["16bbab58c8f3f15816347909784c011b9d6d0d3271eac46b08c6a688371dcd96",2688,76,{"water":22,"span":20,"depth":1,"stood":42,"failedTicks":8954,"dryTicks":0},false,true,72],["f9584e9bf23470d5214856f082ddb104760661a88ca4d3ad834c0d4f98b9fc06",9024,93,{"water":195,"span":49,"depth":5,"stood":195,"failedTicks":0,"dryTicks":0},true,true,234]],"300/11/1":[["8a36e759bca162ebda277da27e40eac3c655301007ab6c13f101442979f2af5c",1984,72,{"water":37,"span":19,"depth":2,"stood":65,"failedTicks":2997,"dryTicks":0},false,true,95],["f1953db0637f7e66d31bf64deba6dcd04fec052404bbd117eab390aaee864dd9",null,0,{"water":220,"span":50,"depth":5,"stood":222,"failedTicks":0,"dryTicks":0},true,true,236]],"450/11/0":[["3727ae3e0060a48082d5e411b50e4572066633bcf430a4d7cf7cecf6aa8e721c",1472,101,{"water":45,"span":31,"depth":2,"stood":80,"failedTicks":8916,"dryTicks":0},false,true,102],["1e2dad60f63daa719ad4e4d73c606f39652a114d4f8ad533abb75d9c022f2e66",2032,213,{"water":472,"span":73,"depth":7,"stood":473,"failedTicks":0,"dryTicks":0},true,true,496]],"450/11/1":[["3e965b65226a4f02ee9eb76af89aa77e34538f2e060f0695c8b02d5a5ccf336a",1664,148,{"water":75,"span":41,"depth":2,"stood":107,"failedTicks":2384,"dryTicks":0},false,true,125],["5d11ce3297da5f5795ba7a362cc83489ab3c6bcadb05b566e688ba27c7189494",1472,149,{"water":511,"span":75,"depth":8,"stood":512,"failedTicks":0,"dryTicks":0},true,true,535]]};
const H=9600,START=640,WATER=3,WALL=1,STONE=13,SOIL=22,PLANT=11,SEED=19;
const sample=new Set([0,1,8,32,128,640,1280,2560,4800,7200,8960,H]);
const digest=a=>createHash("sha256").update(a).digest("hex");
const sum=a=>a.reduce((v,x)=>v+x,0),solid=x=>x===WALL||x===STONE||x===SOIL;
const n=Number(process.argv[5]),id=Number(process.argv[6]);
assert.ok([300,450].includes(n)&&ids.includes(id));
const index=(x,y)=>4*(x*n+y),
  minUnits=Math.ceil(n/4),minSpan=Math.ceil(.06*n),minShore=Math.ceil(.01*n);
const manifest=JSON.parse(readFileSync(process.argv[4],"utf8"));assert.equal(manifest.length,20);
const blob=new WebAssembly.Module(readFileSync(process.argv[2])),imports={};
for(const {module,name,kind} of WebAssembly.Module.imports(blob)){
  assert.equal(kind,"function");(imports[module]??={})[name]=()=>{throw Error("unexpected host call "+name)};
}
const w=new WebAssembly.Instance(blob,imports).exports;
const v=(u,k)=>{const [p,l]=w["universe_"+k](u);
  try{return Array.from(new Uint32Array(w.memory.buffer,p,l));}finally{w.__wbindgen_free(p,l*4,4);}
};
function outlines(b,d){
  const columns=[];
  for(let x=d.lo;x<=d.hi;x++){
    let y=d.line;
    while(y<n&&b[index(x,y)]===WATER)y++;
    assert.ok(y>d.line&&y<n-1&&solid(b[index(x,y)]));
    columns.push({x,bed:y,base:index(x,y)});
  }
  return columns;
}
function standing(b,d,columns){
  let total=0,wetCols=0, largest={water:0,span:0,depth:0}, c={water:0,span:0,depth:0};
  let prevTop=-1,prevBottom=-1,prevX=-2;
  for(const {x,bed,base} of columns){
    if(!solid(b[base]))continue; // cannot falsely count a falling column
    let top=bed;
    while(top>d.line&&b[index(x,top-1)]===WATER)top--;
    const h=bed-top;
    if(h===0)continue;
    total+=h;wetCols++;
    if(x!==prevX+1||top>prevBottom||prevTop>bed-1)c={water:0,span:0,depth:0};
    c.water+=h;c.span++;c.depth=Math.max(c.depth,h);
    if(c.water>largest.water||(c.water===largest.water&&(c.span>largest.span||(c.span===largest.span&&c.depth>largest.depth))))largest={...c};
    prevTop=top;prevBottom=bed-1;prevX=x;
  }
  return {total,wetCols,...largest};
}
function shore(b,temp,g,initial){
  const width=Math.ceil(.04*n);
  const banks=[[-width,width-1,g.down.lo],[-width+1,width,g.down.hi]];
  return banks.map(([a,z,c])=>{
    let longest=0,run=0,sites=0,support=0,dry=0;
    for(let x=Math.max(0,c+a);x<=Math.min(n-1,c+z);x++){
      let y=0;while(y<n&&!solid(b[index(x,y)]))y++;
      const p=index(x,y);
      const same=y===initial[x];
      const live=same&&y>0&&y+3<n&&[0,1,2,3].every(k=>b[p+4*k]===SOIL);
      support+=+live;
      const open=live&&b[p-4]===0;dry+=+open;
      const t=temp[x*n+y],air=temp[x*n+y-1];
      const ready=open&&b[p+1]>0&&b[p+2]>0&&t>0&&air>=3&&air<=42;
      if(ready){sites++;run++;longest=Math.max(longest,run);}else run=0;
    }
    return {sites,longest,support,openSites:dry};
  });
}
function run(world,original,layout,site,plannedSite){
  const {id,g,budget,mirrored}=world,{out}=retainedBalance(n,original,g,mirrored,true);
  const lower=outlines(out,g.down),u=w.universe_new(n,n),checkpoint=[];
  const root=site?index(site.x,site.rootY):null;
  const summary={water:Infinity,span:Infinity,depth:Infinity,stood:Infinity,failedTicks:0,dryTicks:0};
  let firstSide=null,sideTicks=0,shoreCheck=true;
  let landed=null,landingSoil=false,firstPocketSoilLoss=null,germinated=null,lostSeed=null,brokenRoot=null,priorRaw=-1,founderAmbiguous=false;
  const firstOtherCells={species:null,tick:null};
  try{
    w.universe_reset(u);w.universe_seed_initial_simulation(u,0x4d415000+id);
    const cell=()=>new Uint8Array(w.memory.buffer,w.universe_cells(u),n*n*4);
    const heat=()=>new Int16Array(w.memory.buffer,w.universe_temperatures(u),n*n);
    const birth=()=>new Uint16Array(w.memory.buffer,w.universe_birth_stamps(u),n*n);
    cell().set(out);heat().fill(19);
    const initial=v(u,"ecology_stats");
    const top=Array.from({length:n},(_,x)=>{let y=0;while(y<n&&!solid(out[index(x,y)]))y++;return y;});
    const exactWater=budget.liquid+budget.soilWater;
    if(site){
      const drop=index(site.x,site.releaseY);
      assert.equal(out[drop],0);assert.equal(out[root],0);assert.ok(solid(out[root+4]));
      w.universe_paint(u,site.x,site.releaseY,1,SEED);
      const seeded=cell();
      assert.equal(seeded[drop],SEED);assert.equal(seeded[drop+2]&15,0);
      assert.equal(birth()[drop/4],1);
      const after=v(u,"ecology_stats");
      assert.equal(after[19]-initial[19],1);assert.equal(after[25],initial[25]);assert.equal(after[26]-initial[26],1);
      assert.deepEqual(seeded.subarray(0,drop),out.subarray(0,drop));
      assert.deepEqual(seeded.subarray(drop+4),out.subarray(drop+4));
    }
    for(let tick=0;tick<=H;tick++){
      const b=cell();
      if(plannedSite&&layout==="pocket"&&b[index(plannedSite.x,plannedSite.bed)]!==SOIL)firstPocketSoilLoss??=tick;
      if(site){
        const here=b[root];
        if(landed===null&&tick>0&&tick<=8&&here===SEED&&birth()[root/4]===1&&solid(b[root+4])){
          landed=tick;landingSoil=b[root+4]===SOIL;
        }
        if(landed!==null&&lostSeed===null&&germinated===null&&tick>landed&&priorRaw===SEED&&here!==SEED){
          if(here===PLANT&&b[root+4]===SOIL){
            const stamps=birth(),stamp=stamps[root/4];
            assert.equal(stamp,Math.floor(tick/1200)+1);
            let nHere=0;
            for(let i=0;i<stamps.length;i++)nHere+=Number(b[i*4]===PLANT&&stamps[i]===stamp);
            germinated={tick,stamp,simultaneousCohort:nHere,x:site.x,y:site.rootY};
            founderAmbiguous=nHere!==1;
          }else lostSeed=tick;
        }
        if(germinated&&!founderAmbiguous&&brokenRoot===null&&(here!==PLANT||birth()[root/4]!==germinated.stamp))brokenRoot=tick;
        priorRaw=here;
      }
      let edge=false;
      for(let y=0;y<n;y++)if(b[index(0,y)]===WATER||b[index(n-1,y)]===WATER){edge=true;break}
      if(edge){firstSide??=tick;sideTicks++;}
      const due=sample.has(tick),lake=tick>=START||due?standing(b,g.down,lower):null;
      if(tick>=START){
        summary.water=Math.min(summary.water,lake.water);summary.span=Math.min(summary.span,lake.span);
        summary.depth=Math.min(summary.depth,lake.depth);summary.stood=Math.min(summary.stood,lake.total);
        if(lake.water<minUnits||lake.span<minSpan||lake.depth<3)summary.failedTicks++;
        if(lake.total===0)summary.dryTicks++;
      }
      if(due){
        const shoreNow=shore(b,heat(),g,top);
        if([7200,8960,H].includes(tick))shoreCheck&&=shoreNow.every(z=>z.longest>=minShore);
        const stats=v(u,"ecology_stats"),ledger=v(u,"ecology_water_ledger");
        assert.equal(sum(ledger),exactWater);assert.equal(stats[25],exactWater);
        assert.equal(stats[26],initial[26]+(site?1:0),"modeled mineral ledger diverged");
        const species={grassCells:stats[11],seedsIncludingBed:stats[19],fungus:stats[18],mites:stats[15],predators:stats[24],
          treeSeeds:stats[27],treeRoot:stats[28],treeStem:stats[29],treeLeaf:stats[30]};
        if(!site&&firstOtherCells.tick===null&&sum(Object.values(species))>0){
          firstOtherCells.tick=tick;firstOtherCells.species=species;
        }
        checkpoint.push({tick,lake,shore:shoreNow,stats:species,water:ledger,
          rooted:!!germinated&&!founderAmbiguous&&brokenRoot===null,
          rootSpecies:site?cell()[root]:null,rootStamp:site?birth()[root/4]:null});
      }
      if(tick<H)w.universe_tick(u);
    }
    const hash=digest(cell());assert.equal(w.universe_simulation_ticks(u),H);
    const result={layout,site:site?.side??null,hash,firstSide,sideTicks,full:summary,shoreCheck,landingSoil,firstPocketSoilLoss,
      lakeHydrology:summary.failedTicks===0,landed,germinated,lostSeed,brokenRoot,founderAmbiguous,
      retainedRootAt9600:!!germinated&&!founderAmbiguous&&brokenRoot===null,firstObservedSpontaneousInControl:site?null:firstOtherCells,
      checkpoint};
    if(!site&&layout==="subsoil")assert.deepEqual([hash,firstSide,sideTicks,summary,result.lakeHydrology,shoreCheck,checkpoint.at(-1).lake.total],
      pins[[n,id,+mirrored].join("/")][layout==="capOnly"?0:1],"unseeded one-day outcomes changed");
    return result;
  }finally{w.__wbg_universe_free(u,0);}
}
const output=[];
for(const mirrored of [false,true]){
  const a=plan(n,id,mirrored),{world,summary}=a;
  assert.deepEqual(summary,manifest.find(x=>x.n===n&&x.id===id&&x.mirrored===mirrored));
  const models=[["subsoil",a.base]];
  if(summary.eligible)models.push(["pocket",a.pocket],["reverse",a.reverse]);
  const modes=models.map(([layout,board])=>({
    layout,control:run(world,board,layout,null,summary.site),
    seed:summary.eligible?run(world,board,layout,summary.site,summary.site):null,
  }));
  if(summary.eligible){
    for(const k of ["control","seed"])assert.deepEqual({...modes[2][k],layout:"subsoil"},modes[0][k],
      "reverse did not restore exact prior initializer, stages and endpoint");
  }
  const row={n,id,mirrored,direction:world.g.direction,static:{eligible:summary.eligible,base:summary.before,new:summary.after,site:summary.site},modes};
  output.push(row);
  console.log("MAP02_INNER_POCKET "+JSON.stringify(row));
}
writeFileSync(process.argv[3],JSON.stringify(output)+"\n");
