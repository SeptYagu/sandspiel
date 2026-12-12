const assert = require("node:assert/strict");

module.exports = async (browser,url)=>{
  for (const size of [300,450]) {
    const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
    try {
      await page.addInitScript(()=>{
        window.work={draws:0,uploads:0,reads:0};
        for(const type of [window.WebGLRenderingContext,window.WebGL2RenderingContext]) {
          if(!type) continue;
          for(const [method,key] of [["drawElements","draws"],["texSubImage2D","uploads"],["readPixels","reads"]]) {
            const fn=type.prototype[method];
            type.prototype[method]=function(...args){
              if(this.canvas.id==="fluid-canvas") work[key]++;
              return fn.apply(this,args);
            };
          }
        }
      });
      await page.goto(url+"?size="+size);
      await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
      const speed=page.locator(".ecology-speed");
      await page.evaluate(()=>{
        UI.pause();
        const tick=u.tick.bind(u);
        u.tick=()=>{
          tick();
          if(u.simulation_ticks()===window.stopAt) UI.pause();
        };
      });
      async function run(n){
        return page.evaluate(async n=>{
          const start=performance.now();
          window.stopAt=u.simulation_ticks()+n;
          UI.play();
          while(!window.paused) {
            if(performance.now()-start>30000) throw Error("simulation stalled");
            await new Promise(requestAnimationFrame);
          }
          if(u.simulation_ticks()!==stopAt)throw Error("batch overshot pause");
          return Math.round(performance.now()-start);
        },n);
      }
      await run(8);
      const warm=await page.evaluate(()=>({...work}));
      assert(warm.draws>0 && warm.uploads>0 && warm.reads>0);
      let reference;
      for(const rate of [1,5,10]){
        await speed.selectOption(String(rate));
        await page.evaluate(()=>{
          u.reset();
          u.restore_simulation_ticks(0);
          u.restore_simulation_random_state(16,0,0);
          for(let x=10;x<100;x+=5) u.paint(x,90,6,species.Water);
          u.paint(140,80,3,species.Seed);
          u.paint(150,120,4,species.Sand);
        });
        const ms=await run(128);
        const result=await page.evaluate(()=>{
          const cells=[];
          for(let x=0;x<u.width();x++)for(let y=0;y<u.height();y++){
            if(u.species_at(x,y))cells.push(x,y,...u.spot_report(x,y));
          }
          const stats=[...u.ecology_stats()];
          const summary=u.weather_from_census(stats[species.Steam]);
          if (String(summary)!==String(u.weather_summary())) throw Error("weather census mismatch");
          return {cells,stats,rng:[...u.simulation_random_state()],
            weather:[...u.weather_checkpoint()],ticks:u.simulation_ticks()};
        });
        assert(result.stats[25]>0);
        if(reference) assert.deepEqual(result,reference);
        else reference=result;
        assert.deepEqual(await page.evaluate(()=>window.work),warm,"calm solver did GPU work");
        console.log("FAST_FORWARD",size,rate,ms,"ms for 128 ticks; matching world, no idle GPU calls");
      }
      await page.locator(".ecology-step").click();
      assert.equal(await page.evaluate(()=>u.simulation_ticks()),129);
      await page.evaluate(()=>{u.push_undo();u.paint(55,35,6,species.Fire);});
      await run(3);
      const fire=await page.evaluate(()=>({...work}));
      assert(fire.reads>warm.reads && fire.uploads>warm.uploads && fire.draws>warm.draws);
      await page.locator('[aria-label="Undo"]').click();
      await run(8);
      const calm=await page.evaluate(()=>({...work}));
      await run(10);
      assert.deepEqual(await page.evaluate(()=>window.work),calm);
      await page.locator('[data-species="Wind"]').click();
      const box=await page.locator("#sand-canvas").boundingBox();
      await page.evaluate(()=>{ window.stopAt=Infinity; UI.play(); });
      await page.mouse.move(box.x+65,box.y+65);
      await page.mouse.down();
      await page.mouse.move(box.x+170,box.y+150,{steps:8});
      await page.waitForFunction(n=>work.reads>n,calm.reads,{timeout:5000});
      await page.mouse.up();
      await page.evaluate(()=>UI.pause());
    } finally {await page.close();}
  }
};
