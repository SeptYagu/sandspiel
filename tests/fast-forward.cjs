const assert = require("node:assert/strict");

module.exports = async (browser,url)=>{
  for (const threaded of [false,true]) for (const size of [300,450]) {
    const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
    try {
      await page.addInitScript(()=>{
        window.work={draws:0,uploads:0,reads:0};
        if(window.Worker)window.Worker=class extends Worker{
          constructor(...args){
            super(...args);
            this.addEventListener("message",({data})=>{
              if(data.type==="result" && data.generation===work.epoch)work.reads++;
            });
          }
          postMessage(msg,...others){
            if(msg.type==="step")work.epoch=msg.generation;
            super.postMessage(msg,...others);
          }
        };
        for(const type of [window.WebGLRenderingContext,window.WebGL2RenderingContext]) {
          if(!type) continue;
          for(const [method,key] of [["drawElements","draws"],["texSubImage2D","uploads"],["readPixels","reads"]]) {
            const fn=type.prototype[method];
            type.prototype[method]=function(...args){
              if(this.canvas.id==="fluid-canvas") work[key]++;
              if(window.profile && this.canvas.id==="sand-canvas" && key==="uploads"){
                window.profile.draws.push(performance.now());
              }
              return fn.apply(this,args);
            };
          }
        }
      });
      await page.goto(url+"?size="+size+(threaded?"":"&wind=main"));
      await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u.width()===n,size);
      const worker=threaded && page.workers()[0];
      assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),threaded?"worker":null);
      if(threaded)await worker.evaluate(()=>{
        self.stats={draws:0,uploads:0};
        const proto=WebGL2RenderingContext.prototype;
        for(const [name,key] of [["drawElements","draws"],["texSubImage2D","uploads"]]){
          const original=proto[name];
          proto[name]=function(...args){
            stats[key]++;
            return original.apply(this,args);
          };
        }
      });
      async function counts(){
        const main=await page.evaluate(()=>({...work}));
        if(threaded)Object.assign(main,await worker.evaluate(()=>self.stats));
        return main;
      }
      const speed=page.locator(".ecology-speed");
      await page.evaluate(()=>{
        UI.pause();
        const tick=u.tick.bind(u);
        u.tick=()=>{
          const at=performance.now();
          tick();
          if(window.profile)window.profile.cpu.push(performance.now()-at);
          if(u.simulation_ticks()===window.stopAt) UI.pause();
        };
      });
      async function run(n,label){
        const report=await page.evaluate(async ([n,active])=>{
          const initial=work.reads;
          const m=window.profile={cpu:[],draws:[],frames:[]};
          const start=performance.now();
          window.stopAt=u.simulation_ticks()+n;
          UI.play();
          while(!window.paused || (active && work.reads-initial<n)) {
            if(performance.now()-start>30000) throw Error("simulation stalled");
            await new Promise(requestAnimationFrame);
            m.frames.push(performance.now());
          }
          const elapsed=performance.now()-start;
          window.profile=null;
          if(u.simulation_ticks()!==stopAt || m.cpu.length!==n)throw Error("batch overshot pause");
          const gaps=times=>times.slice(1).map((t,i)=>t-times[i]);
          function summary(samples){
            if(!samples.length)return null;
            samples.sort((a,b)=>a-b);
            return [0.5,0.95,0.99].map(p=>+samples[Math.ceil(p*samples.length)-1].toFixed(2));
          }
          const frames=gaps(m.frames);
          return {
            ms:Math.round(elapsed),tps:Math.round(1000*n/elapsed),
            draws:m.draws.length,submittedFps:Math.round(1000*m.draws.length/elapsed),
            cpuMs:summary(m.cpu),frameMs:summary(frames),displayMs:summary(gaps(m.draws)),
            over50ms:frames.filter(v=>v>50).length,intervals:frames.length,
            counter:document.getElementById("fps").textContent
          };
        },[n,Boolean(label && label.startsWith("active-"))]);
        if(label){
          assert(report.draws>0 && report.draws<=n+1,"missing or duplicate sand uploads");
          if(label==="calm-1")assert.match(report.counter,/^FPS:\d+$/);
          console.log("FRAME_TIMING",size,label,threaded?"worker":"main",JSON.stringify(report));
        }
        return report.ms;
      }
      const capture=()=>page.evaluate(()=>{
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
      await run(8);
      const warm=await counts();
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
        const ms=await run(128,"calm-"+rate);
        const result=await capture();
        assert(result.stats[25]>0);
        if(reference) assert.deepEqual(result,reference);
        else reference=result;
        assert.deepEqual(await counts(),warm,"calm solver did GPU work");
        console.log("FAST_FORWARD",size,rate,ms,"ms for 128 ticks; matching world, no idle GPU calls");
      }
      await page.locator(".ecology-step").click();
      assert.equal(await page.evaluate(()=>u.simulation_ticks()),129);
      // All trials begin from the same undo checkpoint with GPU history cleared.
      const undo=page.locator('[aria-label="Undo"]');
      await page.evaluate(()=>u.push_undo());
      let driven;
      for (const rate of [1,5,10]) {
        await undo.click();
        await speed.selectOption(String(rate));
        await page.evaluate(()=>{
          u.push_undo();
          u.paint(55,35,6,species.Fire);
          u.paint(55,41,4,species.Gas);
        });
        const ms=await run(16,"active-"+rate);
        const state=await capture();
        assert.equal(state.ticks,145);
        if(driven)assert.deepEqual(state,driven);
        else driven=state;
        console.log("FAST_ACTIVE",size,rate,ms,"ms for 16 ticks; matching world");
      }
      const fire=await counts();
      assert(fire.reads>warm.reads && fire.uploads>warm.uploads && fire.draws>warm.draws);
      await page.locator('[aria-label="Undo"]').click();
      await run(8);
      const calm=await counts();
      await run(10);
      assert.deepEqual(await counts(),calm);
      await page.locator('[data-species="Wind"]').click();
      const box=await page.locator("#sand-canvas").boundingBox();
      await page.evaluate(()=>{ window.stopAt=Infinity; UI.play(); });
      await page.mouse.move(box.x+65,box.y+65);
      await page.mouse.down();
      await page.mouse.move(box.x+170,box.y+150,{steps:8});
      await page.waitForFunction(n=>work.reads>n,calm.reads,{timeout:5000});
      await page.mouse.up();
      await page.evaluate(()=>UI.pause());
      if(size===300) {
        await speed.selectOption("1");
        await page.evaluate(()=>{u.push_undo();});
        await undo.click();
        await page.evaluate(()=>UI.play());
        for(const [width,height] of [[1280,800],[320,568],[883,387]]){
          await page.setViewportSize({width,height});
          await page.waitForFunction(d=>UI.state.ecologyDocked===d,width>height && width-height>=376);
          if(!await speed.isVisible())await page.locator(".ecology-button").click();
          await page.locator(".ecology-rate").waitFor();
          const info=await page.locator(".ecology-speed-row").evaluate(el=>{
            const rate=el.querySelector(".ecology-rate"), select=el.querySelector("select");
            return [rate.innerText,el.scrollWidth-el.clientWidth,
              rate.getBoundingClientRect().right<=select.getBoundingClientRect().left];
          });
          assert.match(info[0],/Actual \d+\/s/);
          assert(info[1]<=1 && info[2],"speed control overflow "+info);
        }
        await page.evaluate(()=>UI.pause());
        await page.locator(".ecology-rate").waitFor({state:"hidden"});
      }
    } finally {await page.close();}
  }
};
