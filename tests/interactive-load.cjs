const assert=require("node:assert/strict");

// Playwright input and WebGL submission timestamps, not display latency.
// Use a new context with no saves or cloud account, even against production.
module.exports=async function interactiveLoad(browser,url){
  for(const touch of [false,true]){
    const n=touch?300:450;
    const viewport=touch?{width:390,height:844}:{width:1280,height:800};
    const page=await browser.newPage({locale:"en-US",viewport,hasTouch:touch});
    try{
      const errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      await page.route("**/save-api/**",route=>route.fulfill({json:{authenticated:false}}));
      await page.addInitScript(()=>{
        localStorage.setItem("sandspiel-language","en");
        localStorage.setItem("sandspiel-simulation-speed","10");
        for(const type of [window.WebGLRenderingContext,window.WebGL2RenderingContext]){
          if(!type)continue;
          const upload=type.prototype.texSubImage2D;
          type.prototype.texSubImage2D=function(...args){
            const m=window.inputProbe, s=m?.current;
            if(m && this.canvas.id==="sand-canvas"){
              const pixels=args[8];
              if(pixels?.buffer){
                m.capacity=Math.max(m.capacity,pixels.buffer.byteLength);
                if(s?.painted && pixels[4*(s.x*m.size+s.y)]===species.Wall)s.uploaded=true;
              }
            }
            return upload.apply(this,args);
          };
          const draw=type.prototype.drawArrays;
          type.prototype.drawArrays=function(...args){
            const result=draw.apply(this,args);
            const m=window.inputProbe, s=m?.current;
            if(s?.uploaded && this.canvas.id==="sand-canvas"){
              m.samples.push({...s,submitted:performance.now()});
              m.current=null;
            }
            return result;
          };
        }
      });
      await page.goto(url+"?size="+n);
      await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u?.width()===n,n);
      await page.locator('[data-species="Wall"]').click();
      await page.evaluate(()=>{
        window.stopboot=true;
        UI.pause();
        u.reset();
        u.restore_simulation_ticks(0);
        u.restore_simulation_random_state(16,0,0);
        u.push_undo();
        // The fixture pushes an engine checkpoint without a toolbar edit.
        const beforeUndo=u.undo_depth();
        const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
        document.dispatchEvent(undoKey);
        if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
        u.flush_undos();
        for(let x=10;x<100;x+=5)u.paint(x,90,6,species.Water);
        u.paint(55,35,6,species.Fire);
        u.paint(55,41,4,species.Gas);
        const m=window.inputProbe={samples:[],size:u.width(),capacity:0};
        document.querySelector("#sand-canvas").addEventListener("pointerdown",e=>{
          if(m.current)throw Error("previous edit was not displayed");
          m.current={stamp:e.timeStamp,received:performance.now(),type:e.pointerType};
        },true);
        const paint=u.paint.bind(u);
        u.paint=(x,y,size,kind)=>{
          paint(x,y,size,kind);
          if(m.current && !m.current.painted){
            if(kind!==species.Wall || u.species_at(x,y)!==kind)throw Error("missed wall edit");
            Object.assign(m.current,{x,y,painted:performance.now()});
          }
        };
        UI.play();
      });
      await page.waitForFunction(()=>u.simulation_ticks()>=4);
      const b=await page.locator("#sand-canvas").boundingBox();
      const count=50;
      for(let i=0;i<count;i++){
        const x=b.x+b.width*(.4+.06*(i%10)), y=b.y+b.height*(.15+.15*Math.floor(i/10));
        if(touch)await page.touchscreen.tap(x,y);
        else await page.mouse.click(x,y);
        await page.waitForFunction(k=>inputProbe.samples.length>=k,i+1,{timeout:6000});
      }
      const report=await page.evaluate(()=>{
        UI.pause();
        const {samples,capacity}=inputProbe;
        function quantile(key){
          const v=samples.map(s=>s[key]-s.stamp).sort((a,b)=>a-b);
          return [0.5,0.95,0.99].map(q=>+v[Math.ceil(v.length*q)-1].toFixed(2));
        }
        return {
          version:document.querySelector("#build-version").innerText,
          events:samples.length,distinct:new Set(samples.map(s=>s.x+","+s.y)).size,
          types:[...new Set(samples.map(s=>s.type))],dpr:devicePixelRatio,
          steps:u.simulation_ticks(),depth:u.undo_depth(),undoBytes:u.undo_history_bytes(),
          wasmCapacityBytes:capacity,dispatchMs:quantile("received"),paintMs:quantile("painted"),
          submitMs:quantile("submitted")
        };
      });
      await page.locator(".world-manager-button").click();
      await page.locator(".world-save").waitFor();
      await page.waitForFunction(()=>UI.state.worldStorage.status!=="saving" &&
        !document.querySelector(".world-save")?.disabled);
      report.saveMs=await page.evaluate(async ()=>{
        const before=UI.state.worldStorage.current.revision;
        const start=performance.now();
        document.querySelector(".world-save").click();
        while(UI.state.worldStorage.current.revision<=before){
          if(performance.now()-start>10000)throw Error("save did not advance the revision");
          await new Promise(requestAnimationFrame);
        }
        if(inputProbe.samples.some(s=>u.species_at(s.x,s.y)!==species.Wall))throw Error("lost edit");
        return Math.round(performance.now()-start);
      });
      const saved=await page.evaluate(()=>({
        id:UI.state.worldStorage.current.id,
        edits:inputProbe.samples.map(s=>[s.x,s.y])
      }));
      await page.reload();
      await page.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u?.width()===n,n);
      report.restored=await page.evaluate(({id,edits})=>{
        UI.pause();
        if(UI.state.worldStorage.current.id!==id)throw Error("restored a different world");
        return edits.filter(([x,y])=>u.species_at(x,y)===species.Wall).length;
      },saved);
      console.log("INPUT_LOAD",n,JSON.stringify(report));
      assert.deepEqual(errors,[]);
      assert.equal(report.events,count);
      assert.equal(report.distinct,count);
      assert.equal(report.restored,count);
      assert.deepEqual(report.types,[touch?"touch":"mouse"]);
      assert(report.steps>4 && report.depth>0 && report.undoBytes>0 && report.wasmCapacityBytes>0);
      assert(report.submitMs[1]>=report.paintMs[1]);
    }finally{await page.close();}
  }
};
