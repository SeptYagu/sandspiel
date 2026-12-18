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
      await ctx.addInitScript(()=>window.stopboot=true);
      await p.goto(origin+"/?lang="+lang+"&size="+size);
      await p.waitForFunction(s=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===s,size);
      const act=locator=>width<700?locator.tap():locator.click();
      await p.evaluate(()=>{
        UI.pause();
        u.paint(25,25,4,species.Water);
        u.paint(45,65,3,species.Ice);
        const original=u.ecology_water_ledger.bind(u);
        window.waterCalls=0;
        window.waterInvalid=false;
        u.ecology_water_ledger=()=>{window.waterCalls++;return window.waterInvalid?[]:original();};
      });
      const details=p.locator(".ecology-water-details");
      if(!await details.isVisible())await act(p.locator(".ecology-button"));
      await act(details.locator("summary"));
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>waterCalls),0);
      const unchanged=()=>p.evaluate(()=>[u.simulation_ticks(),UI.state.worldStorage.current.revision]);
      const first=await unchanged();
      await act(details.locator(".ecology-water-measure"));
      await details.locator("[data-water-tick]").waitFor();
      assert.equal(Number(await details.locator("[data-water-tick]").getAttribute("data-water-tick")),first[0]);
      const values=(await details.locator("[data-water-part]").allTextContents()).map(Number);
      assert.equal(values.length,8);
      assert.ok(values[0]>0&&values[1]>0,"positive liquid and ice");
      assert.equal(values.reduce((a,b)=>a+b,0),await p.evaluate(()=>u.ecology_stats()[25]));
      assert.deepEqual(await unchanged(),first);
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>waterCalls),1);
      await p.evaluate(()=>{window.waterInvalid=true});
      await act(details.locator(".ecology-water-measure"));
      await details.getByText(lang==="zh"?"水量分项不可用。":"Water details unavailable.",{exact:true}).waitFor();
      assert.equal(await details.locator("[data-water-part]").count(),0);
      await act(details.locator("summary"));
      assert.equal(await details.locator(".ecology-water-measure").isVisible(),false);
      await p.waitForTimeout(850);
      assert.equal(await p.evaluate(()=>waterCalls),2);
      assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      if(width===1280){
      await p.evaluate(()=>{window.waterInvalid=false;});
      await act(details.locator("summary"));
      await act(details.locator(".ecology-water-measure"));
      await details.locator("[data-water-tick]").waitFor();
      assert.equal(await p.evaluate(()=>waterCalls),3);
      p.once('dialog',d=>void d.accept());
      await p.locator(".clear-canvas").click();
      await details.locator("[data-water-tick]").waitFor({state:"detached"});
      assert.equal(await p.evaluate(()=>waterCalls),3);
      await act(details.locator(".ecology-water-measure"));
      await details.locator("[data-water-tick]").waitFor();
      assert.deepEqual((await details.locator("[data-water-part]").allTextContents()).map(Number),Array(8).fill(0));
      await p.keyboard.press('Control+z');
      await details.locator("[data-water-tick]").waitFor({state:"detached"});
      assert.equal(await p.evaluate(()=>waterCalls),4);
      const oldId=await p.evaluate(()=>UI.state.worldStorage.current.id);
      await p.locator(".world-manager-button").click();
      await p.locator(".world-name").fill("Fresh ledger fixture");
      await p.locator(".world-create-button").click();
      await p.waitForFunction(old=>window.UI?.state?.worldStorage?.ready&&UI.state.worldStorage.current?.id!==old,oldId);
      const fresh=p.locator(".ecology-water-details");
      if(!await fresh.isVisible())await p.locator(".ecology-button").click();
      if(await fresh.getAttribute("open")===null)await fresh.locator("summary").click();
      assert.equal(await fresh.locator("[data-water-part]").count(),0);
      assert.equal(await fresh.getByText("Water details unavailable.",{exact:true}).count(),0);
      await fresh.locator(".ecology-water-measure").click();
      await fresh.locator("[data-water-tick]").waitFor();
      assert.deepEqual((await fresh.locator("[data-water-part]").allTextContents()).map(Number),Array(8).fill(0));
      console.log("PASS separate world does not inherit valid or unavailable water snapshot");
      }
      assert.deepEqual(errors,[]);
      console.log("PASS",lang,width,height,size,"only explicit scans, total matches, no save or tick, absent data not zero");
      await ctx.close();
    }
  }finally{await browser.close();}
})().catch(e=>{console.error(e);process.exitCode=1});
