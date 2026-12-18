"use strict";
const assert=require("node:assert/strict");
const {chromium}=require(process.env.DOT_PLAYWRIGHT||"playwright");
const origin=process.env.SAND_TEST_URL||"http://127.0.0.1:8080";
(async()=>{
  const browser=await chromium.launch({executablePath:process.env.DOT_CHROMIUM,args:["--no-sandbox","--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
  try{
    for(const [lang,width,height,size] of [["en",1280,800,300],["zh",390,844,450],["en",568,320,300]]){
      const ctx=await browser.newContext({viewport:{width,height},hasTouch:width<700,isMobile:width<700,serviceWorkers:"block"});
      await ctx.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      const p=await ctx.newPage();const errors=[];p.on("pageerror",e=>errors.push(e.message));
      await ctx.addInitScript(()=>window.stopboot=true);
      await p.goto(origin+"/?lang="+lang+"&size="+size);
      await p.waitForFunction(s=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===s,size);
      const act=locator=>width<700?locator.tap():locator.click();
      await p.evaluate(()=>{
        UI.pause();
        u.paint(25,25,4,species.Plant);
        u.paint(25,45,4,species.TreeLeaf);
        u.paint(45,65,3,species.TreeLeaf);
        u.paint(70,65,3,species.TreeRoot);
        const plants=new Set(),leaves=new Set();
        for(let x=16;x<80;x++)for(let y=16;y<75;y++){
          const item=u.species_at(x,y);
          if(item===species.Plant)plants.add(x);
          if(item===species.TreeLeaf)leaves.add(x);
        }
        window.expectedCover=[plants.size,leaves.size,new Set([...plants,...leaves]).size];
        if(!plants.size||!leaves.size||expectedCover[2]>=plants.size+leaves.size)throw Error("missing expected overlap");
        const original=u.ecology_vegetation_cover.bind(u);
        window.coverCalls=0;
        window.coverInvalid=false;
        u.ecology_vegetation_cover=()=>{window.coverCalls++;return window.coverInvalid?[]:original();};
      });
      const details=p.locator(".ecology-cover-details");
      if(!await details.isVisible())await act(p.locator(".ecology-button"));
      await act(details.locator("summary"));
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>coverCalls),0);
      const unchanged=()=>p.evaluate(()=>[u.simulation_ticks(),UI.state.worldStorage.current.revision]);
      const first=await unchanged();
      await act(details.locator(".ecology-cover-measure"));
      await details.locator("[data-cover-tick]").waitFor();
      assert.equal(Number(await details.locator("[data-cover-tick]").getAttribute("data-cover-tick")),first[0]);
      const labels=details.locator("[data-cover-part]");
      const values=await labels.evaluateAll(rows=>rows.map(n=>+n.dataset.coveredColumns));
      assert.deepEqual(values,await p.evaluate(()=>expectedCover));
      assert.deepEqual(await labels.allTextContents(),values.map(n=>(100*n/size).toFixed(1)+"%"));
      assert.deepEqual(await unchanged(),first);
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>coverCalls),1);
      await p.evaluate(()=>{window.coverInvalid=true});
      await act(details.locator(".ecology-cover-measure"));
      await details.getByText(lang==="zh"?"植被覆盖不可用。":"Vegetation coverage unavailable.",{exact:true}).waitFor();
      assert.equal(await details.locator("[data-cover-part]").count(),0);
      await act(details.locator("summary"));
      assert.equal(await details.locator(".ecology-cover-measure").isVisible(),false);
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>coverCalls),2);
      assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      if(width===1280){
      await p.evaluate(()=>{window.coverInvalid=false;});
      await act(details.locator("summary"));
      await act(details.locator(".ecology-cover-measure"));
      await details.locator("[data-cover-tick]").waitFor();
      assert.equal(await p.evaluate(()=>coverCalls),3);
      p.once('dialog',d=>void d.accept());
      await p.locator(".clear-canvas").click();
      await details.locator("[data-cover-tick]").waitFor({state:"detached"});
      assert.equal(await p.evaluate(()=>coverCalls),3);
      await act(details.locator(".ecology-cover-measure"));
      await details.locator("[data-cover-tick]").waitFor();
      assert.deepEqual(await details.locator("[data-cover-part]").allTextContents(),Array(3).fill("0.0%"));
      await p.keyboard.press('Control+z');
      await details.locator("[data-cover-tick]").waitFor({state:"detached"});
      assert.equal(await p.evaluate(()=>coverCalls),4);
      const oldId=await p.evaluate(()=>UI.state.worldStorage.current.id);
      await p.locator(".world-manager-button").click();
      await p.locator(".world-name").fill("Fresh vegetation fixture");
      await p.locator(".world-create-button").click();
      await p.waitForFunction(old=>window.UI?.state?.worldStorage?.ready&&UI.state.worldStorage.current?.id!==old,oldId);
      const fresh=p.locator(".ecology-cover-details");
      if(!await fresh.isVisible())await p.locator(".ecology-button").click();
      if(await fresh.getAttribute("open")===null)await fresh.locator("summary").click();
      assert.equal(await fresh.locator("[data-cover-part]").count(),0);
      assert.equal(await fresh.getByText("Vegetation coverage unavailable.",{exact:true}).count(),0);
      await fresh.locator(".ecology-cover-measure").click();
      await fresh.locator("[data-cover-tick]").waitFor();
      assert.deepEqual(await fresh.locator("[data-cover-part]").allTextContents(),Array(3).fill("0.0%"));
      console.log("PASS separate world does not inherit valid or unavailable vegetation snapshot");
      }
      assert.deepEqual(errors,[]);
      console.log("PASS",lang,width,height,size,"only explicit scans, overlap counted once, no save or tick, absent data not zero");
      await ctx.close();
    }
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1});
