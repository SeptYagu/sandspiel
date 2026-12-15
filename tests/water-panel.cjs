"use strict";
const assert=require("node:assert/strict");
const {chromium}=require("playwright");
const origin="http://127.0.0.1:8080";
(async()=>{
  const browser=await chromium.launch({args:["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
  try{
    for(const [lang,width,height,size] of [["en",1280,800,300],["zh",390,844,450],["en",568,320,300]]){
      const ctx=await browser.newContext({viewport:{width,height},hasTouch:width<700,isMobile:width<700,serviceWorkers:"block"});
      await ctx.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      const p=await ctx.newPage();const errors=[];p.on("pageerror",e=>errors.push(e.message));
      await p.goto(origin+"/?lang="+lang+"&size="+size);
      await p.waitForFunction(s=>window.UI?.state.worldStorage.ready&&window.u?.width()===s,size);
      await p.evaluate(()=>{
        UI.pause();
        const original=u.ecology_water_ledger.bind(u);
        window.waterCalls=0;
        window.waterInvalid=false;
        u.ecology_water_ledger=()=>{window.waterCalls++;return window.waterInvalid?[]:original();};
      });
      const details=p.locator(".ecology-water-details");
      if(!await details.isVisible())await p.locator(".ecology-button").click();
      await details.locator("summary").click();
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>waterCalls),0);
      const unchanged=()=>p.evaluate(()=>[u.simulation_ticks(),UI.state.worldStorage.current.revision]);
      const first=await unchanged();
      await details.locator(".ecology-water-measure").click();
      await details.locator("[data-water-tick]").waitFor();
      assert.equal(Number(await details.locator("[data-water-tick]").getAttribute("data-water-tick")),first[0]);
      const values=(await details.locator("[data-water-part]").allTextContents()).map(Number);
      assert.equal(values.length,8);
      assert.equal(values.reduce((a,b)=>a+b,0),await p.evaluate(()=>u.ecology_stats()[25]));
      assert.deepEqual(await unchanged(),first);
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>waterCalls),1);
      await p.evaluate(()=>{window.waterInvalid=true});
      await details.locator(".ecology-water-measure").click();
      await details.getByText(lang==="zh"?"水量分项不可用。":"Water details unavailable.",{exact:true}).waitFor();
      assert.equal(await details.locator("[data-water-part]").count(),0);
      await details.locator("summary").click();
      assert.equal(await details.locator(".ecology-water-measure").isVisible(),false);
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>waterCalls),2);
      assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      assert.deepEqual(errors,[]);
      console.log("PASS",lang,width,height,size,"only explicit scans, total matches, no save or tick, absent data not zero");
      await ctx.close();
    }
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1});
