"use strict";
const assert=require("node:assert/strict");
const {fixture,expected,ticks}=require("./mineral-ledger.cjs");
module.exports=async function checkMineralLedger(browser,base){
  const origin=new URL(base).origin;
  for(const [tag,lang,size,viewport] of [
    ["desktop","en",300,{width:1320,height:850}],
    ["portrait","zh",450,{width:390,height:844}],
    ["landscape","en",300,{width:667,height:375}],
  ]){
    const ctx=await browser.newContext({viewport,locale:lang==="zh"?"zh-CN":"en-US",
      hasTouch:tag!=="desktop",serviceWorkers:"block"});
    try{
      await ctx.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await ctx.addInitScript(()=>{window.stopboot=true;});
      const page=await ctx.newPage(),errors=[];
      page.on("pageerror",error=>errors.push(error.message));
      const ready=()=>page.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
      const pause=()=>page.evaluate(()=>{if(!UI.state.paused)UI.pause();});
      await page.goto(base+"?size="+size+"&lang="+lang);await ready();await pause();
      const original=new URL(page.url()).searchParams.get("world"),f=fixture(size);
      assert.ok(original);
      await page.locator(".world-manager-button").click();
      await page.locator(".world-backup-file").setInputFiles({name:"minerals-proof.sandspiel.json",
        mimeType:"application/json",buffer:Buffer.from(JSON.stringify(f.backup))});
      await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==original);
      await ready();await pause();
      await page.evaluate(()=>{const real=u.ecology_mineral_ledger.bind(u);
        window.mineralCalls=0;window.invalidMineral=false;
        u.ecology_mineral_ledger=()=>{window.mineralCalls++;return window.invalidMineral?[]:real();};
      });
      const state=()=>page.evaluate(()=>({ticks:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),
        census:Array.from(u.ecology_stats()),bank:Array.from(u.shared_bed_checkpoint()),
        rng:Array.from(u.simulation_random_state()),weather:Array.from(u.weather_checkpoint()),
        germ:Array.from(u.grass_germination_observation()),current:UI.state.worldStorage.current}));
      const count=()=>page.evaluate(()=>window.mineralCalls);
      const details=page.locator(".ecology-mineral-details"),parts=details.locator("[data-mineral-part]");
      const tick=details.locator("[data-mineral-tick]");
      const action=async()=>{if(!(await details.isVisible()))await page.locator(".ecology-button").press("Enter");
        if(await details.getAttribute("open")===null)await details.locator("summary").press("Enter");};
      await action();
      assert.equal(await details.locator("summary").textContent(),lang==="zh"?"养分库存分项":"Mineral storage");
      const take=details.locator("[data-measure-minerals]");
      assert.equal(await take.textContent(),lang==="zh"?"现在测量":"Measure now");
      await page.waitForTimeout(450);
      assert.equal(await count(),0);
      assert.equal(await parts.count(),0);
      const before=await state();
      assert.equal(before.census[26],102);assert.deepEqual(before.bank,f.words);
      assert.equal(before.ticks,ticks);
      await take.press("Enter");await tick.waitFor();
      assert.equal(await tick.getAttribute("data-mineral-tick"),String(ticks));
      assert.deepEqual((await parts.allTextContents()).map(Number),expected);
      assert.equal(await count(),1);
      assert.deepEqual(await state(),before);
      await page.waitForTimeout(450);
      assert.equal(await count(),1);
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      await page.evaluate(()=>{window.invalidMineral=true;});
      await take.press("Enter");
      await details.getByText(lang==="zh"?"养分库存分项不可用。":"Mineral details unavailable.",{exact:true}).waitFor();
      assert.equal(await parts.count(),0);
      assert.equal(await count(),2);assert.deepEqual(await state(),before);
      await page.evaluate(()=>{window.invalidMineral=false;});
      await take.press("Enter");await tick.waitFor();
      if(tag==="desktop"){
        page.once("dialog",d=>d.accept());await page.locator(".clear-canvas").click();
        await tick.waitFor({state:"detached"});
        assert.equal(await count(),3);
        await take.press("Enter");await tick.waitFor();
        assert.deepEqual((await parts.allTextContents()).map(Number),Array(9).fill(0));
        await page.keyboard.press("Control+z");await tick.waitFor({state:"detached"});
        await take.press("Enter");await tick.waitFor();
        assert.deepEqual((await parts.allTextContents()).map(Number),expected);
        assert.equal(await count(),5);
      }
      await page.locator(".world-manager-button").click();
      await page.locator('.world-open[data-world-id="'+original+'"]').click();
      await page.waitForURL(u=>u.searchParams.get("world")===original);
      await ready();await pause();await action();
      assert.equal(await parts.count(),0);
      assert.equal(await tick.count(),0);
      assert.deepEqual(errors,[]);
      console.log("MINERAL_LEDGER_BROWSER "+JSON.stringify({tag,lang,size,realSharedBed:f.words.length,
        exact:expected,total:102,onlyManual:true,noWrite:true,switchInvalidates:true,
        clearUndoInvalidates:tag==="desktop",unavailableNotZero:true}));
    }finally{await ctx.close();}
  }
};
