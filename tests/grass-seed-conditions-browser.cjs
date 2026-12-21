const assert=require("node:assert/strict");
const ticks=120*9600, dayStart=960;
function fixture(n) {
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const y=6,k=(x,y)=>x*n+y;
  function set(x,y,s,a,b,stage=0){
    const i=k(x,y);cells.set([s,a,b,0],4*i);birth.writeUInt16LE(stage,2*i);
  }
  for(let j=0;j<8;j++)for(let slot=0;slot<=j;slot++){
    const x=2+3*(j*(j+1)/2+slot);
    set(x,y,19,30,0x11,j===7?1:dayStart+1);
    if(j===1)set(x,y+1,1,0,0);
    else set(x,y+1,22,j===3?0:4,j===2?0:4);
    if(j===4)heat.writeInt16LE(0,2*k(x,y));
    if(j===5)for(let d=1;d<=4;d++)set(x,y-d,22,4,4);
    if(j===6)set(x+1,y,6,110,0);
  }
  for(const x of [112,115]){set(x,y,11,55,0x11,dayStart+1);set(x,y+1,22,4,4);}
  return {kind:"sandspiel-world-backup",version:1,name:"Grass seed conditions proof",
    snapshot:{format:6,size:n,ticks,cells:cells.toString("base64"),heat:heat.toString("base64"),
    birth:birth.toString("base64"),random:[73,1,0],history:[],
    sharedBed:[k(112,y),19+(30<<8)+(0x11<<16),((dayStart+1)<<16)+20,k(115,y),23+(0x11<<8),20]}};
}
module.exports=async function checkSeedConditions(browser,base){
  for(const [tag,lang,n,viewport] of [
    ["desktop","en",300,{width:1320,height:850}],["portrait","zh",450,{width:320,height:568}],["landscape","en",300,{width:667,height:375}],
  ]){
    const c=await browser.newContext({viewport,hasTouch:tag!=="desktop",locale:lang==="zh"?"zh-CN":"en-US",serviceWorkers:"block"});
    try{
      await c.addInitScript(()=>{window.stopboot=true;});
      await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
      const p=await c.newPage(),errors=[];p.on("pageerror",e=>errors.push(e.message));
      const ready=()=>p.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
      const pause=()=>p.evaluate(()=>{if(!UI.state.paused)UI.pause();});
      await p.goto(base+"?size="+n+"&lang="+lang);await ready();await pause();
      const old=new URL(p.url()).searchParams.get("world");
      await p.locator(".world-manager-button").click();
      await p.locator(".world-backup-file").setInputFiles({name:"condition-proof.sandspiel.json",
        mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(n)))});
      await p.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==old);
      await ready();await pause();
      const state=()=>p.evaluate(()=>({clock:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),
        inventory:Array.from(u.ecology_stats()),records:Array.from(u.grass_germination_observation()),
        bank:Array.from(u.shared_bed_checkpoint()),weather:Array.from(u.weather_checkpoint()),
        rng:Array.from(u.simulation_random_state()),meta:UI.state.worldStorage.current}));
      const before=await state();
      assert.equal(before.clock,ticks);assert.equal(before.inventory[19],37);assert.equal(before.bank.length,6);
      if(!(await p.locator(".ecology-menu").isVisible()))await p.locator(".ecology-button").press("Enter");
      const details=p.locator(".ecology-seed-births summary");
      await details.press("Enter");
      const button=p.locator("[data-inspect-grass-seeds]");
      assert.equal(await button.textContent(),lang==="zh"?"检查现存草籽":"Check grass seed conditions");
      assert.equal(await p.locator("[data-grass-condition-visible]").count(),0);
      await button.press("Enter");
      const visible=p.locator("[data-grass-condition-visible]");
      await visible.waitFor({state:"visible"});
      assert.equal(await visible.textContent(),"36");
      const expected=Array.from({length:8},(_,i)=>String(i+1));
      assert.deepEqual(await p.locator("td[data-grass-condition]").allTextContents(),expected);
      assert.equal(await p.locator("[data-grass-conditioned-parked]").textContent(),"1");
      assert.equal(await p.locator("[data-grass-condition-tick]").textContent(),String(ticks));
      assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);
      await button.press("Enter");
      assert.deepEqual(await state(),before);
      if(tag==="desktop"){
        // Clear through the real app, which leaves the current simulation
        // tick fixed but invalidates the same-world edit generation.
        p.once("dialog",d=>d.accept());
        await p.locator(".clear-canvas").click();
        await p.waitForFunction(t=>u.simulation_ticks()===t&&u.ecology_stats()[19]===0,ticks);
        assert.equal(new URL(p.url()).searchParams.get("world"),before.meta.id);
        await visible.waitFor({state:"detached"});
        await button.press("Enter");
        await visible.waitFor({state:"visible"});
        assert.equal(await visible.textContent(),"0");
      }
      // Open a distinct saved world via the real world manager. Returning to
      // the inspector must never show the old world's reading on arrival.
      await p.locator(".world-manager-button").click();
      await p.locator(`.world-open[data-world-id="${old}"]`).click();
      await p.waitForURL(u=>u.searchParams.get("world")===old);
      await ready(); await pause();
      if(!(await p.locator(".ecology-menu").isVisible()))await p.locator(".ecology-button").press("Enter");
      await p.locator(".ecology-seed-births summary").press("Enter");
      assert.equal(await visible.count(),0);
      const newVisible=await p.evaluate(()=>Array.from(u.grass_seed_conditions()).slice(0,8).reduce((a,b)=>a+b,0));
      await button.press("Enter");
      await visible.waitFor({state:"visible"});
      assert.equal(await visible.textContent(),String(newVisible));
      assert.deepEqual(errors,[]);
      console.log("GRASS_SEED_CONDITIONS_BROWSER "+JSON.stringify({tag,lang,n,ticks,visible:36,parked:1,
        distinctByCondition:true,unchanged:true,onDemand:true,oldWorldReadingRemoved:true,sameTickEditRemoved:tag==="desktop"}));
    }finally{await c.close();}
  }
};
