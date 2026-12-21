const assert=require("node:assert/strict");
const startTick=4800;
const routes=["soil","new-tissue","cover-tissue","branch-seed"];
function fixture(n){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const put=(x,y,s,a=0,b=0)=>cells.set([s,a,b,0],4*(x*n+y));
  for(let x=10;x<=18;x++){
    put(x,50,11,55,1);put(x,51,22,4,2);put(x,52,1);
  }
  for(let y=49;y<=52;y++){put(9,y,1);put(19,y,1);}
  return {kind:"sandspiel-world-backup",version:1,name:"Grass mineral flow fixture",snapshot:{
    format:6,size:n,ticks:startTick,cells:cells.toString("base64"),heat:heat.toString("base64"),birth:birth.toString("base64"),
    random:[73,1,0],history:[],sharedBed:[]}};
}
module.exports=async function checkGrassMineralFlow(browser,base){
  for(const [layout,language,n,viewport] of [
    ["desktop","en",300,{width:1320,height:850}],
    ["portrait","zh",450,{width:320,height:568}],
    ["landscape","en",300,{width:667,height:375}]
  ]){
    const ctx=await browser.newContext({viewport,hasTouch:layout!=="desktop",locale:language==="zh"?"zh-CN":"en-US",serviceWorkers:"block"});
    try{
      await ctx.addInitScript(()=>{window.stopboot=true;});
      await ctx.route("**/*",r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
      const page=await ctx.newPage(),errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      const ready=()=>page.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
      const pause=()=>page.evaluate(()=>{if(!UI.state.paused)UI.pause();});
      await page.goto(base+"?size="+n+"&lang="+language);await ready();await pause();
      const first=new URL(page.url()).searchParams.get("world");
      await page.locator(".world-manager-button").click();
      await page.locator(".world-backup-file").setInputFiles({name:"grass-mineral.sandspiel.json",
        mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(n)))});
      await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==first);
      await ready();await pause();
      const read=()=>page.evaluate(()=>({tick:u.simulation_ticks(),rng:Array.from(u.simulation_random_state()),
        inventory:Array.from(u.ecology_stats()),phases:Array.from(u.ecology_water_ledger()),
        weather:Array.from(u.weather_checkpoint()),bank:Array.from(u.shared_bed_checkpoint()),
        undo:u.undo_depth(),redo:u.redo_depth(),revision:UI.state.worldStorage.current.revision,
        water:Array.from(u.water_flow_observation()),counts:Array.from(u.grass_mineral_flow_observation())}));
      const initial=await read();
      assert.equal(initial.tick,startTick);
      assert.deepEqual([initial.water,initial.counts],[[],[]]);
      assert.equal(initial.inventory[11],9);
      assert.deepEqual(initial.inventory.slice(25,27),[27,45]);
      if(!(await page.locator(".ecology-menu").isVisible()))await page.locator(".ecology-button").press("Enter");
      const menu=page.locator(".ecology-grass-mineral-flow"),head=menu.locator("summary");
      assert.equal(await head.textContent(),language==="zh"?"草本养分流向":"Grass mineral flow");
      await head.press("Enter");
      const rows=menu.locator("[data-grass-flow-route]");
      const start=menu.locator("[data-grass-flow-start]");
      const sample=menu.locator("[data-grass-flow-read]");
      const stop=menu.locator("[data-grass-flow-stop]");
      await sample.press("Enter");
      assert.equal(await rows.count(),0);
      assert.deepEqual(await read(),initial);
      await start.press("Enter");
      await rows.first().waitFor();
      assert.deepEqual(await read(),{...initial,counts:[startTick,startTick,1,0,0,0,0]});
      assert.deepEqual(await rows.allTextContents(),routes.map(()=>"0"));
      await head.press("Enter");
      await page.evaluate(()=>{for(let i=0;i<64;i++)u.tick();});
      const moved=await read();
      assert.equal(moved.tick,startTick+64);
      assert.deepEqual(moved.inventory.slice(25,27),initial.inventory.slice(25,27));
      assert.ok(moved.counts[3]>0,"actual soil-to-grass mineral uptake not observed");
      await head.press("Enter");
      assert.deepEqual(await rows.allTextContents(),routes.map(()=>"0"),"old reading silently changed without request");
      await sample.press("Enter");
      await page.waitForFunction(t=>document.querySelector("[data-grass-flow-end-tick]")?.textContent===String(t),startTick+64);
      assert.deepEqual(await rows.evaluateAll(e=>e.map(v=>v.dataset.grassFlowRoute)),routes);
      assert.deepEqual(await rows.allTextContents(),moved.counts.slice(3).map(String));
      assert.deepEqual(await read(),moved);
      await stop.press("Enter");
      await page.waitForFunction(label=>document.querySelector("[data-grass-flow-active]")?.textContent===label,language==="zh"?"已停止":"Stopped");
      const frozen=[...moved.counts];frozen[2]=0;
      assert.deepEqual(await read(),{...moved,counts:frozen});
      await page.evaluate(()=>{for(let i=0;i<8;i++)u.tick();});
      const continued=await read();
      assert.equal(continued.tick,startTick+72);
      assert.deepEqual(continued.counts,frozen);
      await sample.press("Enter");
      assert.equal(await menu.locator("[data-grass-flow-end-tick]").textContent(),String(startTick+64));
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);
      if(layout==="desktop"){
        page.once("dialog",d=>d.accept());
        await page.locator(".clear-canvas").click();
        await rows.first().waitFor({state:"detached"});
        assert.deepEqual((await read()).counts,[]);
      }
      await page.locator(".world-manager-button").click();
      await page.locator('.world-open[data-world-id="'+first+'"]').click();
      await page.waitForURL(u=>u.searchParams.get("world")===first);
      await ready();await pause();
      if(!(await page.locator(".ecology-menu").isVisible()))await page.locator(".ecology-button").press("Enter");
      if(!(await menu.evaluate(e=>e.open)))await head.press("Enter");
      assert.equal(await rows.count(),0);
      assert.deepEqual((await read()).counts,[]);
      assert.deepEqual(errors,[]);
      console.log("GRASS_MINERAL_FLOW_BROWSER "+JSON.stringify({layout,language,n,observed:moved.counts,frozen,
        waterAndMineral:moved.inventory.slice(25,27),readOnly:true,checkedWorldSwitch:true,cleared:layout==="desktop"}));
    }finally{await ctx.close();}
  }
};
