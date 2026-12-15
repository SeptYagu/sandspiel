const a=require("node:assert/strict");
const {chromium}=require("playwright");
(async()=>{
 const b=await chromium.launch({args:["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
 try{
  for(const [width,height,mobile,zh] of [[1280,800,false,false],[390,844,true,true],[568,320,true,false]]){
   const c=await b.newContext({viewport:{width,height},isMobile:mobile,hasTouch:mobile,locale:zh?"zh-CN":"en-US"});
   const p=await c.newPage();const errors=[];p.on("pageerror",e=>errors.push(e.message));
   await c.route("**/*",r=>new URL(r.request().url()).hostname==="127.0.0.1"?r.continue():r.abort());
   await p.goto("http://127.0.0.1:8080/",{waitUntil:"domcontentloaded"});
   await p.locator(".palette-search-button").waitFor({timeout:45000});
   const hasChinese=()=>p.evaluate(()=>document.documentElement.lang.startsWith("zh"));
   if(await hasChinese()!==zh)await p.locator(".language-toggle").click();
   a.equal(await hasChinese(),zh);
   await p.evaluate(()=>window.UI.pause());
   const before=await p.evaluate(()=>[window.UI.state.selectedElement,window.u.simulation_ticks()]);
   const trigger=p.locator(".palette-search-button"), arrows=p.locator("#element-palette [data-species]");
   const all=await arrows.count();a.ok(all>=28);
   await trigger.click();
   const input=p.locator("#palette-search input");
   a.equal(await input.evaluate(el=>document.activeElement===el),true);
   await input.fill(zh?"真菌":"FUNGUS");
   await p.locator('#element-palette [data-species="Fungus"]').waitFor();
   a.equal(await p.locator('#element-palette [data-species="Sand"]').count(),0);
   a.deepEqual(await p.evaluate(()=>[window.UI.state.selectedElement,window.u.simulation_ticks()]),before);
   await input.fill(zh?"没有这个元素":"__no match__");
   await p.locator(".palette-empty").waitFor();
   await input.press("Enter");a.equal(await input.isVisible(),true);
   await input.press("Escape");a.equal(await input.count(),0);
   a.equal(await arrows.count(),all);
   a.equal(await trigger.evaluate(el=>document.activeElement===el),true);
   await trigger.click();await input.fill(zh?"真菌":"fungus");await input.press("Enter");
   await p.locator('#element-palette [data-species="Fungus"][aria-pressed="true"]').waitFor();
   a.equal(await input.count(),0);
   a.equal(await p.evaluate(()=>window.u.simulation_ticks()),before[1]);
   a.equal(await arrows.count(),all);
   a.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
   a.deepEqual(errors,[]);
   console.log("PASSES",width,height,zh?"zh":"en","synthetic viewport, not a physical device");
   await c.close();
  }
 }finally{await b.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
