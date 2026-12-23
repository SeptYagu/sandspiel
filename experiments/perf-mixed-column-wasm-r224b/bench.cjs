const assert=require('node:assert/strict');
const fs=require('node:fs');
const path=require('node:path');
const {createHash}=require('node:crypto');
const {chromium}=require('playwright');
const root=path.resolve(process.argv[2]);
const cwd=process.argv[3];
const names=['grass300','wet450','active300','active450','mixedcap300','mixedcap450','interrupted450','empty300','dense450'];
const wasm=Object.fromEntries(['baseline','candidate'].map(arm=>{
 const f=fs.readdirSync(path.join(root,arm)).filter(n=>n.endsWith('.module.wasm'));assert.equal(f.length,1);
 const p=path.join(arm,f[0]);return[arm,{path:p,sha256:createHash('sha256').update(fs.readFileSync(path.join(root,p))).digest('hex')}];
}));
(async()=>{
 const browser=await chromium.launch({args:['--disable-background-timer-throttling','--disable-renderer-backgrounding']});
 let result;const errors=[], requests=[];
 try{
 const page=await browser.newPage({viewport:{width:900,height:700}});
 page.on('pageerror',e=>errors.push(e.message));
 await page.route('**/*',route=>{const url=route.request().url();requests.push(url);if(!url.startsWith(cwd+'/'))return route.abort();return route.continue();});
 await page.goto(cwd+'/probe.html',{waitUntil:'load'});
 result=await page.evaluate(async({wasm,names})=>{
  const check=(ok,label)=>{if(!ok)throw Error(label);};
  const hex=x=>Array.from(new Uint8Array(x),b=>b.toString(16).padStart(2,'0')).join('');
  const sha=async x=>hex(await crypto.subtle.digest('SHA-256',x));
  const get=async p=>{const r=await fetch(p,{cache:'no-store'});check(r.ok,'fixture HTTP '+p);return r.arrayBuffer();};
  async function engine(a){
   const data=await get(a.path);check(await sha(data)===a.sha256,'WASM bytes');
   const module=await WebAssembly.compile(data);
   const imports={};
   for(const {module:ns,name,kind} of WebAssembly.Module.imports(module)){
    check(kind==='function','import kind '+name);
    (imports[ns]??={})[name]=()=>{throw Error('unexpected host import '+name);};
   }
   return (await WebAssembly.instantiate(module,imports)).exports;
  }
  const a=await engine(wasm.baseline),b=await engine(wasm.candidate);
  const opening={};
  for(const name of ['grass300','wet450']){
   const meta=JSON.parse(new TextDecoder().decode(await get('layout/'+name+'/meta.json')));
   const cells=await get('layout/'+name+'/cells.bin'),heat=await get('layout/'+name+'/heat.bin');
   check(await sha(cells)===meta.cells&&await sha(heat)===meta.heat,'opening '+name);
   opening[name]={meta,cells,heat};
  }
  function world(w,name,observed){
   const n=name.endsWith('300')?300:450;
   const u=w.universe_new(n,n);
   if(opening[name]){
    const o=opening[name];
    w.universe_seed_initial_simulation(u,o.meta.rng);
    w.universe_restore_simulation_ticks(u,o.meta.ticks);
    new Uint8Array(w.memory.buffer,w.universe_cells(u),4*n*n).set(new Uint8Array(o.cells));
    new Uint8Array(w.memory.buffer,w.universe_temperatures(u),2*n*n).set(new Uint8Array(o.heat));
   }else if(name.startsWith('active')||name.startsWith('mixedcap')||name==='dense450'){
    w.universe_seed_initial_simulation(u,98153213+n);w.universe_restore_simulation_ticks(u,192000);
    const cells=new Uint8Array(w.memory.buffer,w.universe_cells(u),4*n*n);
    // All selected material temperatures have the same stock ambient 20°C.
    const set=(x,y,s,r=110,v=0)=>{cells.set([s,r,v,0],4*(x*n+y));};
    for(let x=0;x<n;x++){
      const y=Math.floor(n/2)+(Math.floor(x/23)%9);
      for(let yy=y;yy<n-1;yy++){
        if((Math.floor(x/29)+Math.floor(yy/37))%23===9)set(x,yy,23,66,7);
        else set(x,yy,22,5,3);
      }
      set(x,n-1,1);
      if(x%4===1)set(x,y-1,11,55,18);
      if(x%27===3)set(x,y-1,18,33,18);
      if(x%23===2)set(x,y-2,15,55,18);
      if(x%53===3)set(x,y-3,24,65,18);
      if(x%17===0)set(x,y-1,3);
      if(x%37===0)set(x,y-2,19,30,0);
      if(x%43===11){set(x,y,26,55,35);set(x,y-1,27,60,35);set(x,y-2,27,60,35);set(x,y-3,28,60,35);}
      if(name.startsWith('mixedcap')){
       for(let yy=y-80;yy<y;yy++){
        const dx=(Math.floor(x/7)+yy)%13,dy=(x+yy*3)%19;
        if(dx===0||dx===7)set(x,yy,1);
        else if(dy<=6)set(x,yy,22,5,3);
        else if(dy===7)set(x,yy,23,66,7);
        else if(dy===8)set(x,yy,3);
        else if(dy===9)set(x,yy,13);
        else if(dy===10)set(x,yy,11,55,18);
       }
      }
      if(name==='dense450'&&x%43!==11){for(let k=1;k<=16;k++)set(x,y-k,11,55,18);}
    }
   }else if(name==='interrupted450'){
    w.universe_seed_initial_simulation(u,237104166);
    const cells=new Uint8Array(w.memory.buffer,w.universe_cells(u),4*n*n);
    for(let x=0;x<n;x++)for(let y=0;y<n;y++){
      const v=(x+y)%8;cells.set([[22,23,22,13,2,3,1,0][v],v===1?18:v===0||v===2?4:v===7?0:110,v===0||v===2?4:0,0],4*(x*n+y));
    }
   }
   if(observed){w.universe_start_water_flow_observation(u);w.universe_start_grass_mineral_flow_observation(u);}
   const snapshots=['ecology_stats','simulation_random_state','weather_checkpoint','shared_bed_checkpoint','natural_colony_arrivals','water_flow_observation','grass_mineral_flow_observation','grass_seed_birth_observation','grass_germination_observation','animal_birth_observation','animal_death_observation','ecology_water_ledger','ecology_mineral_ledger'];
   function words(key){const [p,len]=w['universe_'+key](u);const bytes=new Uint8Array(w.memory.buffer,p,len*4).slice();w.__wbindgen_free(p,len*4,4);return bytes;}
   async function digest(){
    const parts=[];
    for(const [k,bytes] of [['cells',4],['temperatures',2],['birth_stamps',2],['winds',4],['burns',4]]){
      parts.push(new Uint8Array(w.memory.buffer,w['universe_'+k](u),bytes*n*n).slice());
    }
    for(const k of snapshots)parts.push(words(k));
    parts.push(new Uint8Array(new Uint32Array([w.universe_simulation_ticks(u)]).buffer));
    const total=parts.reduce((s,p)=>s+4+p.length,0),all=new Uint8Array(total);const view=new DataView(all.buffer);let i=0;
    for(const p of parts){view.setUint32(i,p.length,true);i+=4;all.set(p,i);i+=p.length;}
    return sha(all);
   }
   return {n,step(k){for(let i=0;i<k;i++)w.universe_tick(u);},edit(stage){const x=Math.floor(n/4),y=x;
      if(stage===0){for(const [dx,dy,kind] of [[0,1,22],[0,0,11],[4,1,22],[4,0,26],[4,-1,27],[4,-2,28]])w.universe_paint(u,x+dx,y+dy,1,kind);}
      else{for(let dx=-1;dx<=5;dx++)for(let dy=-3;dy<=2;dy++)w.universe_paint(u,x+dx,y+dy,1,0);}
    },digest,close(){w.__wbg_universe_free(u,0);}};
  }
  const cases=[];
  for(const name of names){
   const aa=world(a,name,true),bb=world(b,name,true);
   const checkpoints=[];
   try{
    let last=0;check(await aa.digest()===await bb.digest(),'initial '+name);
    for(let i=1;i<=4800;i++){
      if(i===801||i===1601){aa.edit(i===801?0:1);bb.edit(i===801?0:1);}
      aa.step(1);bb.step(1);
      if(i<=128||i%32===0||i===801||i===1601){const x=await aa.digest(),y=await bb.digest();check(x===y,'state '+name+' '+i);checkpoints.push([i,x]);last=i;}
    }check(last===4800&&checkpoints.length===276,'checkpoints '+name);
   } finally{aa.close();bb.close();}
   async function measure(w){const q=world(w,name,false);try{q.step(120);const start=performance.now();q.step(1024);const ms=performance.now()-start;return{ms,hash:await q.digest()};}finally{q.close();}}
   const times=[],stateHashes=[];
   for(let i=0;i<9;i++){
     let x,y;if(i%2){y=await measure(b);x=await measure(a);}else{x=await measure(a);y=await measure(b);}
     check(x.hash===y.hash,'timed state '+name+' '+i);times.push([x.ms,y.ms]);stateHashes.push(x.hash);
   }
   check(new Set(stateHashes).size===1,'repeat stable state '+name);
   cases.push({name,checkpoints,times,stateHashes});
  }
  return {userAgent:navigator.userAgent,visibility:document.visibilityState,wasm,actualWasm:true,actualBrowser:true,cases};
 },{wasm,names});
 assert.equal(result.visibility,'visible');assert.equal(errors.length,0);assert.equal(requests.filter(x=>!x.startsWith(cwd+'/')).length,0);
 } finally{await browser.close();}
 const med=x=>[...x].sort((a,b)=>a-b)[Math.floor(x.length/2)];
 const pairs=result.cases.map(c=>({name:c.name,ratio:med(c.times.map(([a,b])=>{assert(a>0&&b>0);return b/a;})),wins:c.times.filter(([a,b])=>b<a).length}));
 const required=pairs.filter(x=>['active300','active450','mixedcap300','mixedcap450'].includes(x.name));
 assert.equal(required.length,4);const gain=required.every(x=>x.ratio<=.995&&x.wins>=7);
 const noRegress=pairs.every(x=>x.ratio<=1.03);
 const status=gain&&noRegress?'ADVANCE_PHYSICAL_PREVIEW':'NO_WASM_ADMISSION';
 fs.writeFileSync(path.join(root,'wasm-results.json'),JSON.stringify({...result,requests,errors,pairs,gain,noRegress,status,notHardware:true,notTimeScaleAcceptance:true,noDeployment:true},null,2)+'\n');
 console.log(status,JSON.stringify(pairs));
})().catch(e=>{console.error(e);process.exit(1);});
