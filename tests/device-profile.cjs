const assert=require("node:assert/strict");
const fs=require("node:fs");

module.exports=async(browser,url)=>{
  const page=await browser.newPage({viewport:{width:1280,height:800},hasTouch:true,locale:"en-US"});
  const errors=[];
  page.on("pageerror",error=>errors.push(error.message));
  const button=page.locator("#device-profile");
  const wait=phase=>page.waitForSelector('#device-profile[data-phase="'+phase+'"]',{timeout:120000});
  try{
    await page.addInitScript(()=>localStorage.setItem("sandspiel-simulation-speed","5"));
    await page.goto(url+"?size=300");
    await page.waitForFunction(()=>window.UI?.state.worldStorage.ready);
    assert.equal(await button.count(),0);
    await page.goto(url+"?size=300&profile=60");
    await page.waitForFunction(()=>window.UI?.state.worldStorage.ready && window.u.width()===300);
    await wait("idle");
    await page.evaluate(()=>{window.stopboot=true;UI.play();});
    for(const [width,height] of [[390,844],[844,390],[1280,800]]){
      await page.setViewportSize({width,height});
      for(const language of ["zh","en"]){
        await page.evaluate(lang=>{if(UI.state.language!==lang)UI.toggleLanguage();},language);
        await page.waitForFunction(lang=>{
          const rect=s=>document.querySelector(s).getBoundingClientRect();
          const b=rect("#device-profile"),v=rect("#build-version");
          const stage=rect("#world-stage"),panel=rect(".game-panel");
          return document.querySelector("#device-profile").textContent.includes(lang==="zh"?"采样":"Measure") &&
            b.width>0 && b.left>=panel.left-1 && b.right<=v.left+1 && v.right<=panel.right+1 &&
            document.documentElement.scrollWidth<=innerWidth+1 &&
            (innerHeight>innerWidth?stage.bottom<=panel.top+1:stage.right<=panel.left+1);
        },language);
      }
    }
    await button.click();
    await wait("warmup");
    await page.evaluate(()=>UI.pause());
    await wait("cancelled");
    assert(await button.isDisabled());
    await page.evaluate(()=>UI.play());
    await button.click();
    await wait("sampling");
    await page.locator("#sand-canvas").tap();
    await wait("ready");
    const download=page.waitForEvent("download");
    await button.click();
    const report=JSON.parse(fs.readFileSync(await (await download).path(),"utf8"));
    assert.equal(report.seconds,60);
    assert.equal(report.speed,5);
    assert.equal(report.size,300);
    assert.equal(report.buildCommit,await page.locator("#ui").getAttribute("data-build-commit"));
    assert.equal(report.minutes.length,1);
    assert.deepEqual(report.scenes.map(s=>s.phase),["warmup","start","middle","end"]);
    assert.equal(report.ticks,report.scenes[3].ticks-report.scenes[1].ticks);
    assert(report.elapsedMs>=60000 && report.tps>0 && report.submittedFps>0);
    assert(report.submissionGaps.count>0 && report.callbacks.count>=report.submissionGaps.count);
    assert(report.peak.wasmBytes>0 && report.peak.undoBytes>0);
    assert.equal(report.paintToSubmission.count,1);
    assert.deepEqual(errors,[]);
    console.log("DEVICE_PROFILE",JSON.stringify({wind:report.wind,ticks:report.ticks,tps:report.tps,
      fps:report.submittedFps,gaps:report.submissionGaps,paint:report.paintToSubmission,peak:report.peak}));
  } finally {await page.close();}
};
