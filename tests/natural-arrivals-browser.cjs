const assert=require("node:assert/strict");
const snapshotTick=19200;
const labels=["seed","fungus","tree","mite","predator"];
function fixture(n){
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const at=(x,y)=>x*n+y,put=(x,y,s,a,b)=>{
    const i=at(x,y);cells.set([s,a,b,0],4*i);
    if(s===19)birth.writeUInt16LE(17,2*i);
  };
  // These are initial resources and hand-placed grass seeds. They are not
  // reported as arrivals; native ecology must commit any later arrivals.
  for(let x=3;x<n-3;x++){
    put(x,79,23,0x53,0);
    put(x,80,22,5,5);
    put(x,81,1,0,0);
  }
  for(let x=12;x<=24;x+=4)put(x,54,19,24,0);
  return {kind:"sandspiel-world-backup",version:1,name:"Natural arrivals fixture",snapshot:{
    format:6,size:n,ticks:snapshotTick,cells:cells.toString("base64"),heat:heat.toString("base64"),birth:birth.toString("base64"),
    random:[73,1,0],history:[],sharedBed:[]}};
}
module.exports=async function checkArrivalObservation(browser,base){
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
      const original=new URL(page.url()).searchParams.get("world");
      await page.locator(".world-manager-button").click();
      await page.locator(".world-backup-file").setInputFiles({name:"colony-fixture.sandspiel.json",
        mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(n)))});
      await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==original);
      await ready();await pause();
      assert.deepEqual(await page.evaluate(()=>Array.from(u.natural_colony_arrivals())),[snapshotTick,snapshotTick,0,0,0,0,0]);
      assert.equal(await page.evaluate(()=>u.ecology_stats()[19]),4);
      let real=false;
      if(layout==="desktop"){
        real=await page.evaluate(()=>{
          for(let k=0;k<960;k++){
            u.tick();
            if(k%8===7&&Array.from(u.natural_colony_arrivals()).slice(2).some(x=>x>0))return true;
          }
          return false;
        });
        assert.equal(real,true,"native real natural arrival not observed in bounded browser fixture");
      }
      if(!(await page.locator(".ecology-menu").isVisible()))await page.locator(".ecology-button").press("Enter");
      const menu=page.locator(".ecology-natural-arrivals");
      const head=menu.locator("summary");
      const button=menu.locator("[data-inspect-natural-arrivals]");
      assert.equal(await head.textContent(),language==="zh"?"自然迁入":"Natural arrivals");
      await head.press("Enter");
      assert.equal(await button.textContent(),language==="zh"?"现在测量":"Measure now");
      const counts=menu.locator("[data-natural-arrival]");
      assert.equal(await counts.count(),0);
      const read=()=>page.evaluate(()=>({clock:u.simulation_ticks(),rng:Array.from(u.simulation_random_state()),
        inv:Array.from(u.ecology_stats()),grass:Array.from(u.grass_seed_birth_observation()),
        animal:Array.from(u.animal_birth_observation()),undo:u.undo_depth(),redo:u.redo_depth(),
        physical:Array.from(u.ecology_water_ledger()),receipt:Array.from(u.natural_colony_arrivals())}));
      const before=await read();
      await button.press("Enter");await counts.first().waitFor({state:"visible"});
      assert.deepEqual(await counts.allTextContents(),before.receipt.slice(2).map(String));
      assert.deepEqual(await counts.evaluateAll(es=>es.map(e=>e.dataset.naturalArrival)),labels);
      assert.equal(await menu.locator("[data-natural-arrival-start]").textContent(),String(snapshotTick));
      assert.equal(await menu.locator("[data-natural-arrival-end]").textContent(),String(before.clock));
      assert.deepEqual(await read(),before);
      assert.equal(await page.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);

      if(layout==="desktop"){
        page.once("dialog",d=>d.accept());
        await page.locator(".clear-canvas").click();
        await page.waitForFunction(t=>u.simulation_ticks()===t&&u.ecology_stats()[19]===0,before.clock);
        await counts.first().waitFor({state:"detached"});
        await button.press("Enter");await counts.first().waitFor({state:"visible"});
        assert.equal(await menu.locator("[data-natural-arrival-start]").textContent(),String(before.clock));
        assert.deepEqual(await counts.allTextContents(),labels.map(()=>"0"));
      }
      await page.locator(".world-manager-button").click();
      await page.locator(`.world-open[data-world-id="${original}"]`).click();
      await page.waitForURL(u=>u.searchParams.get("world")===original);
      await ready();await pause();
      if(!(await page.locator(".ecology-menu").isVisible()))await page.locator(".ecology-button").press("Enter");
      if(!(await menu.evaluate(e=>e.open)))await head.press("Enter");
      assert.equal(await counts.count(),0);
      assert.deepEqual(errors,[]);
      console.log("NATURAL_ARRIVALS_BROWSER "+JSON.stringify({layout,language,n,real,readOnly:true,
        sampledNativeCounts:before.receipt.slice(2),newWorldOldReadingHidden:true,clearSameTick:layout==="desktop"}));
    }finally{await ctx.close();}
  }
};
