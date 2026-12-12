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
      window.gpuCanvases=new Set();
      HTMLCanvasElement.prototype.getContext=function(name,...args){
        if(name.includes("webgl")){
          gpuCanvases.add(this);
          if(mode==="off" || (mode && name==="webgl2"))return null;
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
    await page.goto(url+"?size=300");
    await ready();
    assert.deepEqual(await page.evaluate(()=>[!!window.firebase,!!window.__SENTRY__,gpuCanvases.size]),[false,false,2]);
    await page.locator(".ecology-button").click();
    await page.locator(".ecology-step").click();
    await page.evaluate(()=>{
      const gl=document.querySelector("#fluid-canvas").getContext("webgl2");
      gl.getExtension("WEBGL_lose_context").loseContext();
    });
    const saved=await backup();
    assert.equal(saved.ticks,1);
    for (const value of ["off","extensions"]){
      await mode(value);
      assert.deepEqual(await backup(),saved);
      assert(await page.evaluate(()=>!window.u && document.body.scrollWidth<=innerWidth));
    }
    await mode("webgl1");
    await ready();
    assert.equal(await page.evaluate(()=>u.simulation_ticks()),1);
    await page.locator(".ecology-button").click();
    await page.locator(".ecology-step").click();
    assert.equal(await page.evaluate(()=>u.simulation_ticks()),2);
    assert.deepEqual(external,[]);
    console.log("STARTUP isolated hosting, two canvases, context loss, read-only exports and WebGL1 passed");
  } finally {await page.close();}
};
