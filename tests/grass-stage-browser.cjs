"use strict";
const assert=require("node:assert/strict");
const {fixture,expected,ticks}=require("./grass-stage-census.cjs");
module.exports=async function checkGrassStages(browser,base){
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
      const original=new URL(page.url()).searchParams.get("world");
      assert.ok(original);
      await page.locator(".world-manager-button").click();
      await page.locator(".world-backup-file").setInputFiles({name:"grass-stage-proof.sandspiel.json",
        mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(size).backup))});
      await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==original);
      await ready();await pause();
      await page.evaluate(()=>{const real=u.ecology_grass_stages.bind(u);
        window.grassStagesCalls=0;window.invalidGrassStages=false;
        u.ecology_grass_stages=()=>{window.grassStagesCalls++;return window.invalidGrassStages?[1,2,3,4]:real();};
      });
      const state=()=>page.evaluate(()=>({ticks:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),
        census:Array.from(u.ecology_stats()),bank:Array.from(u.shared_bed_checkpoint()),
        rng:Array.from(u.simulation_random_state()),weather:Array.from(u.weather_checkpoint()),
        germ:Array.from(u.grass_germination_observation()),birth:Array.from(u.grass_seed_birth_observation()),
        stages:[[2,12],[4,12],[6,12],[7,12]].map(([x,y])=>Array.from(u.life_stage_at(x,y))),
        current:UI.state.worldStorage.current}));
      const count=()=>page.evaluate(()=>window.grassStagesCalls);
      const details=page.locator(".ecology-grass-stages-details"),parts=details.locator("[data-grass-stage-part]");
      const tick=details.locator("[data-grass-stage-tick]");
      const action=async()=>{if(!(await details.isVisible()))await page.locator(".ecology-button").press("Enter");
        if(await details.getAttribute("open")===null)await details.locator("summary").press("Enter");};
      await action();
      assert.equal(await details.locator("summary").textContent(),lang==="zh"?"草本年龄分布":"Grass age stages");
      const take=details.locator("[data-measure-grass-stages]");
      assert.equal(await take.textContent(),lang==="zh"?"现在测量":"Measure now");
      await page.waitForTimeout(450);
      assert.equal(await count(),0);
      assert.equal(await parts.count(),0);
      const before=await state();
      assert.equal(before.census[11],7);
      assert.deepEqual(before.stages,[[0,0],[4,1],[230,2],[300,3]]);
      assert.equal(before.ticks,ticks);
      await take.press("Enter");await tick.waitFor();
      assert.equal(await tick.getAttribute("data-grass-stage-tick"),String(ticks));
      assert.match(await tick.textContent(),lang==="zh"?/草本组织格合计：7/:/Total grass cells: 7/);
      assert.deepEqual((await parts.allTextContents()).map(Number),expected);
      assert.equal(await count(),1);
      assert.deepEqual(await state(),before);
      await page.waitForTimeout(450);
      assert.equal(await count(),1);
      assert.ok(await page.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      await page.evaluate(()=>{window.invalidGrassStages=true;});
      await take.press("Enter");
      await details.getByText(lang==="zh"?"草本年龄分布不可用。":"Grass age details unavailable.",{exact:true}).waitFor();
      assert.equal(await parts.count(),0);
      assert.equal(await count(),2);assert.deepEqual(await state(),before);
      await page.evaluate(()=>{window.invalidGrassStages=false;});
      await take.press("Enter");await tick.waitFor();
      if(tag==="desktop"){
        page.once("dialog",d=>d.accept());await page.locator(".clear-canvas").click();
        await tick.waitFor({state:"detached"});
        assert.equal(await count(),3);
        await take.press("Enter");await tick.waitFor();
        assert.deepEqual((await parts.allTextContents()).map(Number),Array(5).fill(0));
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
      console.log("GRASS_STAGE_BROWSER "+JSON.stringify({tag,lang,size,exact:expected,total:7,
        onlyManual:true,noWrite:true,switchInvalidates:true,
        clearUndoInvalidates:tag==="desktop",unavailableNotZero:true}));
    }finally{await ctx.close();}
  }
};
