const assert=require("node:assert/strict");
const ticks=120*9600, dayStart=960, seedY=32;
const seedX=(kind,slot=0)=>2+3*(kind*(kind+1)/2+slot);
const spotCodes=[0,5,1,2,4,7,8,9];
const spotText={
  en:["Can attempt germination here","no seed bed below","seed bed lacks water",
      "seed bed lacks nutrients","unsuitable temperature","buried too deep","fire or lava nearby","seed lifespan expired"],
  zh:["此处可尝试发芽","下方没有发芽基质","发芽基质缺水","发芽基质缺养分","温度不宜","埋得过深","附近有火或熔岩","草籽已到寿命"],
};
function fixture(n) {
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  const y=seedY,k=(x,y)=>x*n+y;
  function set(x,y,s,a,b,stage=0){
    const i=k(x,y);cells.set([s,a,b,0],4*i);birth.writeUInt16LE(stage,2*i);
  }
  for(let j=0;j<8;j++)for(let slot=0;slot<=j;slot++){
    const x=seedX(j,slot);
    set(x,y,19,30,0x11,j===7||(j===6&&slot===0)?1:dayStart+1);
    if(j===1)set(x,y+1,1,0,0);
    else if(j===2&&slot===0)set(x,y+1,23,0x40,0); // N=4 and W=0 in litter
    else if(j===3&&slot===0)set(x,y+1,23,0x04,0); // N=0 and W=4 in litter
    else set(x,y+1,22,j===3?0:4,j===2?0:4);
    if(j===4||(j===7&&slot===0))heat.writeInt16LE(0,2*k(x,y));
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
      const rawSpots=await p.evaluate(y=>{
        const out=[];
        for(let kind=0;kind<8;kind++)for(let slot=0;slot<=kind;slot++){
          const x=2+3*(kind*(kind+1)/2+slot);
          const row=Array.from(u.spot_report(x,y));
          out.push([kind,x,row[0],row[8],row.length]);
        }
        return {out,host:u.spot_report(112,y)[0],species:window.species.Seed,plant:window.species.Plant,
          count:u.width()};
      },seedY);
      assert.equal(rawSpots.count,n);
      assert.equal(rawSpots.host,rawSpots.plant);
      assert.equal(rawSpots.out.length,36);
      for(const [kind,x,s,reason,len] of rawSpots.out){
        assert.deepEqual([s,reason,len],[rawSpots.species,spotCodes[kind],12],"physical seed "+x);
      }
      const pointer=tag==="desktop"?"click":"tap";
      await p.locator("[data-species=Seed]")[pointer]();
      await p.locator(".element-inspect")[pointer]();
      assert.equal(await p.locator(".element-inspect").getAttribute("aria-pressed"),"true");
      const canvas=p.locator("#sand-canvas");
      const box=await canvas.boundingBox();
      // Find an interior physical CSS coordinate for each of these cases.
      // Small DPR-1 viewports can omit a cell centre after integer input rounding.
      const at=(cell,origin,width)=>Math.floor(origin+width*(cell+.5)/n+.5);
      const hits=(pixel,cell,origin,width)=>Math.floor((pixel-origin)*n/width)===cell;
      const y=at(seedY,box.y,box.height);
      assert(hits(y,seedY,box.y,box.height),JSON.stringify({y,box,n}));
      const probe=p.locator(".element-diagnosis b");
      for(const kind of (tag==="desktop"?[0,1,2,3,4,5,6,7]:[6,7])){
        const candidates=Array.from({length:kind+1},(_,slot)=>seedX(kind,slot));
        const cellX=candidates.find(cx=>hits(at(cx,box.x,box.width),cx,box.x,box.width));
        assert(Number.isInteger(cellX),JSON.stringify({kind,box,n,candidates}));
        const x=at(cellX,box.x,box.width);
        if(tag==="desktop")await p.mouse.click(x,y);
        else await p.touchscreen.tap(x,y);
        await p.waitForFunction(({x,y})=>UI.state.spot?.x===x&&UI.state.spot?.y===y,{x:cellX,y:seedY});
        assert.equal(await probe.innerText(),spotText[lang][kind]);
        if(kind===7)assert(!(await p.locator(".element-diagnosis").innerText()).includes(lang==="zh"?"休眠期":"seed bank"));
      }
      await p.locator(".element-inspect")[pointer]();
      assert.deepEqual(await state(),before);
      console.log("GRASS_SEED_SPOT_EXACT_BROWSER "+JSON.stringify({tag,lang,n,ticks,
        wasmAll36:true,uiCases:tag==="desktop"?8:2,format6Imported:true,hiddenSeparate:true,readOnly:true}));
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
      // Exercise exactly the production layer and its existing canvas.
      await p.evaluate(()=>{
        const real=u.grass_seed_condition_map.bind(u);
        window.nativeSeedLocationScans=0;
        u.grass_seed_condition_map=()=>{window.nativeSeedLocationScans++;return real();};
      });
      const seedLayer=p.locator('[data-layer="grassSeedLocations"]');
      const emptyLayer=p.locator('[data-layer=""]');
      const overlay=p.locator('#data-overlay');
      await seedLayer.press("Enter");
      await p.locator('[data-seed-location-visible="36"]').waitFor({state:"visible"});
      assert.equal(await p.locator('[data-seed-location-tick]').getAttribute("data-seed-location-tick"),String(ticks));
      assert.equal(await p.locator('[data-seed-location-kind]').count(),8);
      assert.equal(await overlay.getAttribute('data-valid'),"36");
      const rgba=[[73,220,114],[216,221,229],[255,210,67],[237,157,82],[88,198,255],[200,164,251],[247,72,89],[118,133,169]];
      const screen=await p.evaluate(y=>{
        const ctx=document.getElementById("data-overlay").getContext("2d"), out=[];
        for(let kind=0;kind<8;kind++)for(let slot=0;slot<=kind;slot++){
          const x=2+3*(kind*(kind+1)/2+slot);
          out.push([kind,Array.from(ctx.getImageData(2*x,2*y,1,1).data)]);
        }
        return {out,absent:[1,112,115].map(x=>ctx.getImageData(2*x,2*y,1,1).data[3])};
      },seedY);
      assert.equal(screen.out.length,36);
      for(const [kind,pixel] of screen.out)assert.deepEqual(pixel,[...rgba[kind],255]);
      assert.deepEqual(screen.absent,[0,0,0]);
      await p.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      assert.equal(await p.evaluate(()=>window.nativeSeedLocationScans),1);
      assert.deepEqual(await state(),before);
      assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);
      console.log("GRASS_SEED_LOCATIONS_BROWSER "+JSON.stringify({tag,lang,n,ticks,mapMarks:36,allEight:true,hiddenUnmarked:true,
        wasMeasuredOnce:true,runtimeCountersAndSaveMetadataUnchanged:true}));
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
        await p.locator('[data-seed-location-visible="0"]').waitFor({state:"visible"});
        assert.equal(await overlay.getAttribute("data-valid"),"0");
        assert.equal(await p.evaluate(()=>document.getElementById("data-overlay").getContext("2d").getImageData(4,64,1,1).data[3]),0);
        const scans=await p.evaluate(()=>window.nativeSeedLocationScans);
        await p.evaluate(()=>UI.play());
        await overlay.waitFor({state:"hidden"});
        await p.waitForFunction(t=>u.simulation_ticks()>t,ticks);
        assert.equal(await p.evaluate(()=>window.nativeSeedLocationScans),scans);
        await pause();
        await p.locator('[data-seed-location-tick]').waitFor({state:"visible"});
        assert.equal(await p.evaluate(()=>window.nativeSeedLocationScans),scans+1);
        console.log("GRASS_SEED_LOCATION_PAUSE_GUARD exact_same_tick_clear_no_scan_during_true_steps_resume");
      }
      await emptyLayer.press("Enter");
      await overlay.waitFor({state:"hidden"});
      const disabledScans=await p.evaluate(()=>window.nativeSeedLocationScans);
      await p.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
      assert.equal(await p.evaluate(()=>window.nativeSeedLocationScans),disabledScans);
      await seedLayer.press("Enter");
      await p.locator('[data-seed-location-tick]').waitFor({state:"visible"});
      // Open a distinct saved world via the real world manager. Returning to
      // the inspector must never show the old world's reading on arrival.
      await p.locator(".world-manager-button").click();
      await p.locator(`.world-open[data-world-id="${old}"]`).click();
      await p.waitForURL(u=>u.searchParams.get("world")===old);
      await ready(); await pause();
      if(!(await p.locator(".ecology-menu").isVisible()))await p.locator(".ecology-button").press("Enter");
      assert.equal(await p.evaluate(()=>UI.state.dataLayer),"");
      assert.equal(await p.locator('[data-seed-location-tick]').count(),0);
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
