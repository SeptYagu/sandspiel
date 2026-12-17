const assert=require("node:assert/strict");
const fs=require("node:fs/promises");

module.exports=async function checkStartup(browser,url){
  const page=await browser.newPage({locale:"en-US",viewport:{width:390,height:844}});
  const external=[];
  const origin=new URL(url).origin;
  const ready=()=>page.waitForFunction(()=>window.UI?.state.worldStorage.ready && window.u);
  const mode=async value=>{
    await page.evaluate(value=>sessionStorage.setItem("graphics",value),value);
    await page.reload();
  };
  const keyboardRecovery=async (lang,reloadLabel)=>{
    const panel=page.locator("#graphics-recovery");
    const heading=panel.locator("h2");
    await heading.waitFor();
    await panel.locator("h3").waitFor();
    assert.equal(await page.locator("html").getAttribute("lang"),lang);
    assert.equal(await panel.getAttribute("aria-labelledby"),await heading.getAttribute("id"));
    assert.equal(await heading.evaluate(el=>document.activeElement===el),true);
    await page.keyboard.press("Tab");
    assert.equal(await panel.getByRole("button",{name:reloadLabel,exact:true}).evaluate(el=>document.activeElement===el),true);
  };
  const backup=async()=>{
    const button=page.locator("#graphics-recovery div button").first();
    const [file]=await Promise.all([page.waitForEvent("download"),button.click()]);
    const data=JSON.parse(await fs.readFile(await file.path(),"utf8"));
    assert.equal(data.kind,"sandspiel-world-backup");
    assert.equal(data.snapshot.size,300);
    return data.snapshot;
  };
  try {
    await page.route(/^https?:/,route=>{
      const address=new URL(route.request().url());
      if(address.origin===origin)return route.continue();
      external.push(address.hostname);
      return route.abort();
    });
    await page.addInitScript(()=>{
      const get=HTMLCanvasElement.prototype.getContext;
      const mode=sessionStorage.getItem("graphics");
      if(mode!=="worker")window.Worker=class {
        constructor(){throw Error("Test: workers unavailable");}
      };
      window.gpuCanvases=new Set();
      HTMLCanvasElement.prototype.getContext=function(name,...args){
        if(name.includes("webgl")){
          gpuCanvases.add(this);
          if(mode==="off" || (mode && mode!=="worker" && name==="webgl2"))return null;
        }
        return get.call(this,name,...args);
      };
      if(mode==="extensions"){
        const ext=WebGLRenderingContext.prototype.getExtension;
        WebGLRenderingContext.prototype.getExtension=function(name){
          return name==="OES_texture_half_float"?null:ext.call(this,name);
        };
      }
    });
    await page.goto(url+"?size=300&lang=en");
    await ready();
    assert.deepEqual(await page.evaluate(()=>[!!window.firebase,!!window.__SENTRY__,gpuCanvases.size]),[false,false,2]);
    await page.locator(".ecology-button").click();
    await page.locator(".ecology-step").click();
    await page.evaluate(()=>{
      const gl=document.querySelector("#fluid-canvas").getContext("webgl2");
      gl.getExtension("WEBGL_lose_context").loseContext();
    });
    await keyboardRecovery("en","Reload");
    const saved=await backup();
    assert.equal(saved.ticks,1);
    await page.evaluate(()=>{const u=new URL(location.href);u.searchParams.set("lang","zh");history.replaceState(history.state,"",u);});
    for (const value of ["off","extensions"]){
      await mode(value);
      await keyboardRecovery("zh-CN","重新加载");
      assert.deepEqual(await backup(),saved);
      assert(await page.evaluate(()=>!window.u && document.body.scrollWidth<=innerWidth));
    }
    await page.evaluate(()=>{const u=new URL(location.href);u.searchParams.set("lang","en");history.replaceState(history.state,"",u);});
    await mode("webgl1");
    await ready();
    assert.equal(await page.evaluate(()=>u.simulation_ticks()),1);
    await page.locator(".ecology-button").click();
    await page.locator(".ecology-step").click();
    assert.equal(await page.evaluate(()=>u.simulation_ticks()),2);
    await mode("worker");
    await ready();
    assert.equal(await page.locator("#fluid-canvas").getAttribute("data-wind"),"worker");
    await page.locator(".ecology-button").click();
    await page.locator(".ecology-step").click();
    const ticks=await page.evaluate(()=>u.simulation_ticks());
    // Trigger actual WebGL loss inside the dedicated worker.
    await page.workers()[0].evaluate(()=>{
      const original=WebGL2RenderingContext.prototype.drawElements;
      WebGL2RenderingContext.prototype.drawElements=function(...args) {
        WebGL2RenderingContext.prototype.drawElements=original;
        this.getExtension("WEBGL_lose_context").loseContext();
      };
    });
    await page.evaluate(()=>{
      u.push_undo();
      // The fixture pushes an engine checkpoint without a toolbar edit.
      const beforeUndo=u.undo_depth();
      const undoKey=new KeyboardEvent("keydown",{key:"z",ctrlKey:true,bubbles:true,cancelable:true});
      document.dispatchEvent(undoKey);
      if(!undoKey.defaultPrevented || u.undo_depth()!==beforeUndo-1)throw Error("Seeded undo checkpoint was not restored");
    });
    await keyboardRecovery("en","Reload");
    assert.equal((await backup()).ticks,ticks);
    assert.deepEqual(external,[]);
    console.log("STARTUP isolated hosting, two canvases, context loss, read-only exports and WebGL1 passed");
  } finally {await page.close();}
};
