"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs/promises");
const START=7205, DAY=9600, GOAL=START+DAY, NEAR=GOAL-32;
function core(snapshot) {
  // Exclude graph sample timing. Require exact portable physical fields and clock.
  assert.equal(snapshot.ticks,GOAL);
  assert.equal(snapshot.size,300);
  for(const k of ["cells","heat","birth"])assert(typeof snapshot[k]==="string"&&snapshot[k].length>300,k);
  for(const k of ["random","weather","grassGerminations","grassSeedBirths","animalBirths","animalDeaths"])
    assert(Array.isArray(snapshot[k])&&snapshot[k].length>0,k);
  const {history,...physicalAndCounters}=snapshot;
  return physicalAndCounters;
}

module.exports=async function(browser,url){
  const origin=new URL(url).origin;
  async function ready(page){await page.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u?.width()===300);}
  async function openData(page){
    if(!await page.locator(".ecology-step").isVisible()) await page.locator('[data-species="Data"]').click();
    await page.locator(".ecology-step").waitFor();
  }
  async function seedWorld(page){
    await page.evaluate(start=>{
      UI.pause();
      u.restore_simulation_ticks(0);
      u.reset();
      u.seed_initial_simulation(970519);
      const [lo,hi]=u.simulation_random_state();
      u.restore_simulation_random_state(lo,hi,0);
      u.restore_simulation_ticks(start);
      for(let x=84;x<=110;x+=4)u.paint(x,171,6,species.Soil);
      u.paint(94,162,1,species.Seed);
    },START);
  }
  async function snapshot(page){
    await page.locator(".world-manager-button").click();
    const p=page.waitForEvent("download");
    await page.locator(".world-backup-export").click();
    const dump=JSON.parse(await fs.readFile(await (await p).path(),"utf8"));
    assert.equal(dump.kind,"sandspiel-world-backup");
    await page.waitForFunction(()=>!document.querySelector(".world-backup-export")?.disabled);
    await page.locator(".world-menu-heading button").click();
    return dump.snapshot;
  }
  async function run(isFeature){
    const context=await browser.newContext({locale:isFeature?"zh":"en",viewport:{width:1280,height:800},
         serviceWorkers:"block",acceptDownloads:true});
    const errors=[];
    try {
      await context.route("**/*",r=>new URL(r.request().url()).origin===origin ? r.continue() : r.abort());
      await context.addInitScript(()=>{
        window.stopboot=true;
        localStorage.setItem("sandspiel-simulation-speed","10");
        window.oneDayProbe={ticks:0,active:false,submitted:[],replied:[],epoch:null};
        if(window.Worker)window.Worker=class extends Worker {
          constructor(...args){
            super(...args);
            this.addEventListener("message",({data})=>{
              const s=window.oneDayProbe;
              if(s.active&&data?.type==="result"&&data.generation===s.epoch)s.replied.push(data.step);
            });
          }
          postMessage(msg,...args){
            const s=window.oneDayProbe;
            if(s.active&&msg?.type==="step"){
              s.epoch=msg.generation;s.submitted.push([msg.step,u.simulation_ticks()]);
            }
            super.postMessage(msg,...args);
          }
        };
      });
      const page=await context.newPage();page.on("pageerror",x=>errors.push(x.message));
      const entry=new URL(url);entry.searchParams.set("size","300");entry.searchParams.set("lang",isFeature?"zh":"en");
      await page.goto(entry.href);await ready(page);
      assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
      await seedWorld(page);await openData(page);
      assert.equal(await page.locator(".ecology-speed").inputValue(),"10");
      await page.evaluate(({near,goal,feature})=>{
        const step=u.tick.bind(u);
        u.tick=()=>{
          step(); window.oneDayProbe.ticks++;
          const t=u.simulation_ticks();
          // Both arms get the same ordinary pause shortly before the end.
          // Only the reference has a manually instrumented old exact stop.
          if(t===near || (!feature&&t===goal)) UI.pause();
        };
      },{near:NEAR,goal:GOAL,feature:isFeature});
      if(isFeature){
        await page.locator(".ecology-run-day").click();
        await page.locator("[data-one-day-target]").waitFor();
        assert.equal(await page.locator("[data-one-day-target]").getAttribute("data-one-day-target"),String(GOAL));
      } else await page.evaluate(()=>UI.play());
      await page.waitForFunction(n=>window.paused&&u.simulation_ticks()===n,NEAR,{timeout:210000});
      if(isFeature)assert.equal(await page.locator("[data-one-day-target]").getAttribute("data-one-day-target"),String(GOAL));
      // Setting the existing speed must not change the target or its epoch.
      await page.locator(".ecology-speed").selectOption("5");
      if(isFeature)assert.equal(await page.locator("[data-one-day-target]").getAttribute("data-one-day-target"),String(GOAL));
      // Same real wind-generating WASM materials as the existing fast-forward
      // fixture, introduced at the same actual step while each world is paused.
      await page.evaluate(()=>{
        u.paint(55,35,6,species.Fire);
        u.paint(55,41,4,species.Gas);
        window.oneDayProbe.active=true;UI.play();
      });
      await page.waitForFunction(t=>window.paused&&u.simulation_ticks()===t,GOAL,{timeout:30000});
      if(isFeature)await page.locator("[data-one-day-result=reached]").waitFor();
      await page.waitForFunction(goal=>{
        const p=window.oneDayProbe;
        return p.submitted.length>0&&p.submitted.at(-1)[1]===goal&&
          p.replied.length===p.submitted.length&&p.replied.at(-1)===p.submitted.at(-1)[0];
      },GOAL,{timeout:15000});
      const probe=await page.evaluate(()=>window.oneDayProbe);
      assert.equal(probe.ticks,DAY);
      assert.deepEqual(probe.replied,probe.submitted.map(x=>x[0]));
      assert(probe.submitted.every(([_,tick],i)=>tick>NEAR&&tick<=GOAL&&(!i||tick>probe.submitted[i-1][1])));
      const final=core(await snapshot(page));
      assert.equal(await page.evaluate(()=>u.simulation_ticks()),GOAL);
      if(isFeature){
        await openData(page);
        // Real engine checkpoint and the ordinary shortcut: an old target
        // cannot start counting in the restored engine state.
        await page.evaluate(()=>u.push_undo());
        await page.locator(".ecology-run-day").click();
        await page.locator("[data-one-day-target]").waitFor();
        await page.evaluate(()=>{
          UI.pause();
          const depth=u.undo_depth();
          const key=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
          document.dispatchEvent(key);
          if(!key.defaultPrevented||u.undo_depth()!==depth-1)throw Error("undo not restored");
        });
        await page.locator("[data-one-day-result=cancelled]").waitFor();
        assert.equal(await page.locator("[data-one-day-target]").count(),0);
        assert.equal(await page.evaluate(()=>u.simulation_ticks()),GOAL);
        // The separate explicit cancel path stays paused even after RAF.
        await page.locator(".ecology-run-day").click();
        await page.locator(".ecology-cancel-day").click();
        await page.locator("[data-one-day-result=cancelled]").waitFor();
        const stop=await page.evaluate(()=>u.simulation_ticks());
        assert(stop>=GOAL&&stop<GOAL+DAY);assert(await page.evaluate(()=>window.paused));
        await page.evaluate(()=>new Promise(resolve=>requestAnimationFrame(()=>requestAnimationFrame(resolve))));
        assert.equal(await page.evaluate(()=>u.simulation_ticks()),stop);
        // Clock overflow is rejected before unpausing or setting a target.
        await page.evaluate(()=>u.restore_simulation_ticks(0xffffffff-10));
        await page.locator(".ecology-run-day").click();
        await page.locator("[data-one-day-result=range]").waitFor();
        assert.equal(await page.locator("[data-one-day-target]").count(),0);
        assert.deepEqual(await page.evaluate(()=>[window.paused,u.simulation_ticks()]),[true,0xffffffff-10]);
      }
      assert.deepEqual(errors,[]);
      return {final,probe};
    }finally{await context.close();}
  }
  const reference=await run(false), candidate=await run(true);
  assert.deepEqual(candidate.final,reference.final);
  assert.deepEqual(candidate.probe.submitted.map(x=>x[1]),reference.probe.submitted.map(x=>x[1]));
  console.log("EXACT_ONE_DAY_BROWSER",JSON.stringify({start:START,stop:GOAL,actualSteps:DAY,
    activeWindSteps:candidate.probe.submitted.length,originalPhysicalParity:true,resumeRestoresLimit:true,rateChangeKeepsLimit:true,undoCancelsLimit:true,explicitCancel:true,clockLimitRejected:true}));
};
