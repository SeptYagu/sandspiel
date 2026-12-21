const assert=require("node:assert/strict");
const sample=4800;
const keys=["above","side","cover","seep","surface","falling","soil-vapor"];
function fixture(n){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const put=(x,y,s,a=0,b=0)=>cells.set([s,a,b,0],4*(x*n+y));
  for(let x=10;x<=18;x++){
    put(x,50,3,110);put(x,51,22,4,2);put(x,52,1);
  }
  for(let y=49;y<=52;y++){put(9,y,1);put(19,y,1);}
  return {kind:"sandspiel-world-backup",version:1,name:"Water flow fixture",snapshot:{
    format:6,size:n,ticks:sample,cells:cells.toString("base64"),heat:heat.toString("base64"),birth:birth.toString("base64"),
    random:[73,1,0],history:[],sharedBed:[]}};
}
async function checkWaterFlowObservation(browser,base){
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
      await page.locator(".world-backup-file").setInputFiles({name:"water-flow.sandspiel.json",
        mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(n)))});
      await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==first);
      await ready();await pause();
      const read=()=>page.evaluate(()=>({tick:u.simulation_ticks(),rng:Array.from(u.simulation_random_state()),
        inventory:Array.from(u.ecology_stats()),phases:Array.from(u.ecology_water_ledger()),
        weather:Array.from(u.weather_checkpoint()),bank:Array.from(u.shared_bed_checkpoint()),
        undo:u.undo_depth(),redo:u.redo_depth(),counts:Array.from(u.water_flow_observation())}));
      const initial=await read();
      assert.equal(initial.tick,sample);
      assert.deepEqual(initial.counts,[]);
      assert.equal(initial.inventory[3],9);
      assert.deepEqual(initial.inventory.slice(25,27),[27,36]);
      if(!(await page.locator(".ecology-menu").isVisible()))await page.locator(".ecology-button").press("Enter");
      const menu=page.locator(".ecology-water-flow"),head=menu.locator("summary");
      assert.equal(await head.textContent(),language==="zh"?"水量流向":"Water movement");
      await head.press("Enter");
      const rows=menu.locator("[data-water-flow-route]");
      const start=menu.locator("[data-water-flow-start]");
      const readButton=menu.locator("[data-water-flow-read]");
      await readButton.press("Enter");
      assert.equal(await rows.count(),0);
      assert.deepEqual(await read(),initial);
      await start.press("Enter");
      await rows.first().waitFor();
      const started=await read();
      assert.deepEqual(started,{...initial,counts:[sample,sample,0,0,0,0,0,0,0]});
      assert.deepEqual(await rows.allTextContents(),keys.map(()=>"0"));
      await page.evaluate(()=>{for(let i=0;i<64;i++)u.tick();});
      const moved=await read();
      assert.equal(moved.tick,sample+64);
      assert.deepEqual(moved.inventory.slice(25,27),initial.inventory.slice(25,27));
      assert.ok(moved.counts[2]>0,"actual liquid into soil not observed in engine");
      assert.deepEqual(await rows.allTextContents(),keys.map(()=>"0"),"old reading silently changed without request");
      await readButton.press("Enter");
      await page.waitForFunction(t=>document.querySelector("[data-water-flow-sampled-tick]")?.textContent===String(t),sample+64);
      assert.deepEqual(await rows.evaluateAll(e=>e.map(v=>v.dataset.waterFlowRoute)),keys);
      assert.deepEqual(await rows.allTextContents(),moved.counts.slice(2).map(String));
      assert.equal(await menu.locator("[data-water-flow-start-tick]").textContent(),String(sample));
      assert.equal(await menu.locator("[data-water-flow-sampled-tick]").textContent(),String(sample+64));
      assert.deepEqual(await read(),moved);
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);
      if(layout==="desktop"){
        page.once("dialog",d=>d.accept());
        await page.locator(".clear-canvas").click();
        await rows.first().waitFor({state:"detached"});
        assert.deepEqual((await read()).counts,[]);
        await start.press("Enter");
        await rows.first().waitFor();
        assert.deepEqual((await read()).counts.slice(2),keys.map(()=>0));
      }
      await page.locator(".world-manager-button").click();
      await page.locator(`.world-open[data-world-id="${first}"]`).click();
      await page.waitForURL(u=>u.searchParams.get("world")===first);
      await ready();await pause();
      if(!(await page.locator(".ecology-menu").isVisible()))await page.locator(".ecology-button").press("Enter");
      if(!(await menu.evaluate(e=>e.open)))await head.press("Enter");
      assert.equal(await rows.count(),0);
      assert.deepEqual((await read()).counts,[]);
      assert.deepEqual(errors,[]);
      console.log("WATER_FLOW_BROWSER "+JSON.stringify({layout,language,n,observed:moved.counts,
        waterAndMineral:moved.inventory.slice(25,27),readOnly:true,checkedWorldSwitch:true,cleared:layout==="desktop"}));
    }finally{await ctx.close();}
  }
}

// The formal browser smoke already runs this resource-observation suite.
module.exports=async function checkResourceFlowObservation(browser,base){
  await checkWaterFlowObservation(browser,base);
  await require("./grass-mineral-flow-browser.cjs")(browser,base);
};
