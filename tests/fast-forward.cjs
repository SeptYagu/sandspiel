const assert = require("node:assert/strict");
const {instrumentWorker,summarize}=require("./wind-timing.cjs");

module.exports = async (browser,url)=>{
  await require("./exact-day-playback.cjs")(browser,url);
  for (const threaded of [false,true]) for (const size of [300,450]) {
    const page=await browser.newPage({viewport:{width:1280,height:800},locale:"en-US"});
    try {
      await page.addInitScript(()=>{
        window.work={draws:0,uploads:0,reads:0};
        // The packet now contains species only. Retain the source WASM
        // buffer in the test to keep hashing all four bytes per cell.
        // Never request the wind pointer: that invalidates the calm flag.
        let worldBuffer;
        const copy=Uint8Array.prototype.set;
        Uint8Array.prototype.set=function(src,...args){
          if(window.profile?.long && this.byteOffset===0 && this.buffer.byteLength===2*this.length &&
              src?.length===this.length/4 && src.buffer.byteLength>this.buffer.byteLength)
            worldBuffer=src.buffer;
          return copy.call(this,src,...args);
        };
        const checkpoints=new Set([16,64,120,128,256,384,512,600]);
        function hash(buffer,start,length){
          let h=2166136261;
          const bytes=new Uint8Array(buffer,start,length);
          for(let i=0;i<bytes.length;i++)h=Math.imul(h^bytes[i],16777619);
          return h>>>0;
        }
        if(window.Worker)window.Worker=class extends Worker{
          constructor(...args){
            super(...args);
            this.addEventListener("message",({data})=>{
              if(data.type!=="result" || data.generation!==work.epoch)return;
              work.reads++;
              const p=window.profile;
              if(!p?.long)return;
              if(data.step!==++p.received)p.badOrder=true;
              const now=performance.now();
              p.delays.push(now-p.issued[data.step]);
              p.events.push([data.generation,performance.timeOrigin+p.issued[data.step],performance.timeOrigin+now]);
              if(data.step===120)p.warmEnd=now;
              if(data.step===p.steps)p.lastReply=now;
              if(checkpoints.has(data.step)){
                // Full rows keep their grid offset. Narrow rectangles are
                // compact at zero. Unused bytes still contain cell data.
                const {x=0,y=0,cols=u.width(),rows=u.height()}=data;
                const offset=data.cols===undefined ? 4*y*u.width() : 0;
                p.wind.push([data.step,x,y,cols,rows,hash(data.buffer,offset,4*cols*rows)]);
              }
            });
          }
          postMessage(msg,...others){
            if(msg.type==="step"){
              work.epoch=msg.generation;
              const p=window.profile;
              if(p?.long){
                if(msg.step!==++p.sent)p.badOrder=true;
                if(checkpoints.has(msg.step)){
                  const bytes=4*u.width()*u.height();
                  const world=new Uint8Array(worldBuffer,u.cells(),bytes);
                  const ids=new Uint8Array(msg.buffer,0,bytes/4);
                  for(let i=0;i<ids.length;i++){
                    if(ids[i]!==world[4*i])throw Error("wind species snapshot mismatch "+i);
                  }
                  p.world.push([msg.step,u.simulation_ticks(),hash(worldBuffer,world.byteOffset,bytes),
                    hash(msg.buffer,bytes,bytes),...u.simulation_random_state(),
                    ...u.weather_checkpoint()]);
                }
                p.issued[msg.step]=performance.now();
              }
            }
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
      if(threaded)await worker.evaluate(instrumentWorker);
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
          const m=window.profile={cpu:[],draws:[],frames:[],long:active && n>=128,steps:n,events:[],
            sent:0,received:0,world:[],wind:[],delays:[],issued:[]};
          const start=performance.now();
          window.stopAt=u.simulation_ticks()+n;
          UI.play();
          while(!window.paused || (active && work.reads-initial<n)) {
            if(performance.now()-start>(m.long?180000:30000)) throw Error("simulation stalled at "+u.simulation_ticks());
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
          if(m.long && (m.badOrder || m.sent!==n || m.received!==n || !m.warmEnd || !m.lastReply))
            throw Error("missing or reordered wind step "+[m.sent,m.received,n]);
          return {
            ms:Math.round(elapsed),tps:Math.round(1000*n/elapsed),
            draws:m.draws.length,submittedFps:Math.round(1000*m.draws.length/elapsed),
            cpuMs:summary(m.cpu),frameMs:summary(frames),displayMs:summary(gaps(m.draws)),
            over50ms:frames.filter(v=>v>50).length,intervals:frames.length,
            events:m.events,
            trace:m.long?{world:m.world,wind:m.wind}:null,
            steadyTps:m.long?Math.round((n-120)*1000/(m.lastReply-m.warmEnd)):null,
            replyMs:summary(m.delays),
            reads:work.reads-initial,
            counter:document.getElementById("fps").textContent
          };
        },[n,Boolean(label && label.startsWith("active-"))]);
        const {trace,events,...timing}=report;
        if(trace){
          const records=await worker.evaluate(()=>self.timeline);
          summarize(size,label,events,records,n===256);
        }
        if(label){
          assert(report.draws>0 && report.draws<=n+1,"missing or duplicate sand uploads");
          if(label==="calm-1")assert.match(report.counter,/^FPS:\d+$/);
          console.log("FRAME_TIMING",size,label,threaded?"worker":"main",JSON.stringify(timing));
        }
        return trace || report.ms;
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
      const undoFixture=()=>page.evaluate(()=>{
        // The seeded checkpoints bypass the toolbar state. Use the normal
        // keyboard command to restore the engine and reset the wind epoch.
        const before=u.undo_depth();
        const key=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
        document.dispatchEvent(key);
        if(!key.defaultPrevented || u.undo_depth()!==before-1)throw Error("Seeded undo checkpoint was not restored");
      });
      await page.evaluate(()=>u.push_undo());
      let driven;
      for (const rate of [1,5,10]) {
        await undoFixture();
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
      if(threaded){
        async function prepareActive(rate){
          await undoFixture();
          await speed.selectOption(String(rate));
          await page.evaluate(()=>{
            u.push_undo();
            u.paint(55,35,6,species.Fire);
            u.paint(55,41,4,species.Gas);
          });
        }
        let baseline;
        for(const rate of [1,5,10]){
          await prepareActive(rate);
          const trace=await run(600,"active-long-"+rate);
          const state=await capture();
          assert.equal(state.ticks,729);
          const points=[16,64,120,128,256,384,512,600];
          assert.deepEqual(trace.world.map(([step,tick])=>[step,tick]),points.map(i=>[i,129+i]));
          assert.deepEqual(trace.wind.map(row=>row[0]),points);
          if(baseline)assert.deepEqual({trace,state},baseline,"long replay "+size+" at "+rate+"x");
          else baseline={trace,state};
          console.log("LONG_ACTIVE",size,rate,"600 ordered worker results, 8 checkpoints, tick",state.ticks);
        }
        // Extra barriers alter pipelining. Run separately from the six
        // throughput trials and verify the same world and wind prefix.
        await prepareActive(10);
        await worker.evaluate(()=>{self.measurePressure=true;});
        const probe=await run(256,"active-pressure-10");
        await worker.evaluate(()=>{self.measurePressure=false;});
        for(const key of ["world","wind"]){
          assert.deepEqual(probe[key],baseline.trace[key].slice(0,5),"pressure timing changed "+key);
        }
      }
      const fire=await counts();
      assert(fire.reads>warm.reads && fire.uploads>warm.uploads && fire.draws>warm.draws);
      await undoFixture();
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
        await undoFixture();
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
