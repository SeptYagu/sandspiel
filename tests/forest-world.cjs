const assert=require("node:assert/strict"),fs=require("node:fs");
module.exports=async function forestWorld(browser,url){
 const ready=(p,size)=>p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,numeric(size));
 const numeric=n=>Number(n);
 for(const q of [{lang:"en",size:300,w:1280,h:800},{lang:"zh",size:450,w:390,h:844},{lang:"en",size:300,w:568,h:320}]){
  const context=await browser.newContext({viewport:{width:q.w,height:q.h},hasTouch:q.w<800,isMobile:q.w<800,locale:q.lang==="zh"?"zh-CN":"en-US",acceptDownloads:true});
  try{
   const p=await context.newPage(),u=new URL(url);
   u.searchParams.set("lang",q.lang);u.searchParams.set("size",q.size);
   await p.goto(u.toString());await ready(p,q.size);
   const blank=new URL(p.url()).searchParams.get("world");
   const open=async()=>{if(!(await p.locator(".world-name").isVisible()))await p.locator(".world-manager-button").click();};
   await open();
   await p.locator(".world-name").fill("Grove fixture");
   await p.locator(".world-new-size").selectOption(String(q.size));
   await p.locator(".world-terrain-options summary").click();
   const option=p.locator('.world-environment option[value="forest"]');
   assert.equal(await option.textContent(),q.lang==="zh"?"林地":"Forest");
   await p.locator(".world-environment").selectOption("forest");
   const seed="林地 01";
   await p.locator(".world-terrain-seed").fill(seed);
   await p.locator(".world-create-button").click();
   await p.waitForURL(s=>!!s.searchParams.get("world")&&s.searchParams.get("world")!==blank);
   await ready(p,q.size);
   const stats=()=>p.evaluate(()=>Array.from(window.u.ecology_stats()));
   const initial=await stats();
   assert.ok(initial[27]>=8&&initial[28]===0&&initial[29]===0);
   if(q.w===1280){
    await p.evaluate(()=>{for(let i=0;i<4800;i++)window.u.tick();});
    const evolved=await stats();
    console.log("Forest 4800 ticks",JSON.stringify({initial,evolved}));
    assert.ok(evolved[28]>0&&evolved[29]>0&&evolved[30]>0,"forest has no live roots, stems or leaves");
    assert.deepEqual(evolved.slice(25,27),initial.slice(25,27),"initial forest resource ledger drifted");
   }
   await p.evaluate(()=>window.u.paint(2,2,1,window.species.Wall));
   await open();
   await p.locator(".world-save").click();
   await p.waitForFunction(()=>window.UI.state.worldStorage.status==="saved");
   await p.reload();await ready(p,q.size);
   assert.equal(await p.evaluate(()=>window.u.species_at(2,2)===window.species.Wall),true);
   await open();
   assert.match(await p.locator(".world-terrain-info").innerText(),q.lang==="zh"?/林地.*林地 01/:/Forest.*林地 01/);
   const download=p.waitForEvent("download");await p.locator(".world-backup-export").click();
   const f=await download,b=fs.readFileSync(await f.path()),saved=JSON.parse(b);
   assert.deepEqual({environment:saved.terrain.environment,version:saved.terrain.version,seed:saved.terrain.seed},
    {environment:"forest",version:2,seed});
   const current=new URL(p.url()).searchParams.get("world");
   await p.locator(".world-backup-file").setInputFiles({name:"Forest.sandspiel.json",mimeType:"application/json",buffer:b});
   await p.waitForURL(s=>!!s.searchParams.get("world")&&s.searchParams.get("world")!==current);
   await ready(p,q.size);
   assert.equal(await p.evaluate(()=>window.u.species_at(2,2)===window.species.Wall),true);
   await open();
   assert.match(await p.locator(".world-terrain-info").innerText(),/林地 01/);
   assert.equal(await p.locator(".world-row").count(),3);
   console.log("Forest browser acceptance",q.lang,q.w,q.h,q.size,"isolated create/reload/backup import");
  }finally{await context.close();}
 }
};
