const assert=require("node:assert/strict");

module.exports=async function cloudAndProbe(browser,url) {
  const page=await browser.newPage({locale:"en-US",hasTouch:true,viewport:{width:1280,height:800}});
  const uploads=[];
  let signedIn=false;
  const open=async()=>{
    await page.locator(".world-manager-button").click();
    await page.locator(signedIn?".world-cloud li":".world-cloud form").waitFor();
  };
  const close=()=>page.locator(".world-menu-heading button").click();
  const current=()=>page.evaluate(()=>window.UI.state.worldStorage.current);
  try {
    await page.route("**/save-api/**",route=>{
      const request=route.request(),path=new URL(request.url()).pathname;
      if(request.method()==="PUT") {
        const {name,expectedRevision,snapshot}=request.postDataJSON();
        uploads.push({name,expectedRevision,ticks:snapshot.ticks,path});
        return route.fulfill({json:{revision:expectedRevision+1}});
      }
      if(path.endsWith("/session"))return route.fulfill({json:{authenticated:signedIn,checkpoint:2}});
      return route.fulfill({json:{worlds:[{id:"other",name:"A".repeat(60),size:300,revision:1}]}});
    });
    await page.goto(url+"?size=300");
    await page.waitForFunction(()=>window.UI?.state.worldStorage.ready && window.UI.state.ecologyDocked);
    await page.evaluate(()=>window.UI.pause());
    await page.locator("[data-species=Plant]").click();
    const canvas=await page.locator("#sand-canvas").boundingBox();
    await page.mouse.move(canvas.x+canvas.width/2,canvas.y+canvas.height/2);
    const probe=page.locator(".element-diagnosis");
    await probe.waitFor();
    const tick=Number(await probe.getAttribute("data-tick"));
    const pos=await page.evaluate(()=>window.UI.spotPoint);
    await page.evaluate(()=>document.querySelector("#ecology-dock .ecology-step").click());
    await page.waitForFunction(t=>Number(document.querySelector(".element-diagnosis")?.dataset.tick)===t+1,tick);
    assert.deepEqual(await page.evaluate(()=>window.UI.spotPoint),pos);
    assert((await probe.innerText()).includes("Tick "+(tick+1)));
    await open();
    assert.equal(await page.locator(".world-cloud h3").innerText(),"Cloud saves");
    assert.equal(await page.locator(".world-cloud form button").innerText(),"Sign in");
    const before=await current();
    await page.locator(".world-save").click();
    await page.waitForFunction(r=>window.UI.state.worldStorage.current.revision>r,before.revision);
    await close();
    signedIn=true;
    for(const [width,height,zh] of [[390,844,true],[844,390,false],[1280,800,true]]) {
      await page.setViewportSize({width,height});
      await page.locator(".language-toggle").tap();
      await open();
      assert.equal(await page.locator(".world-cloud h3").innerText(),zh?"云存档":"Cloud saves");
      assert.equal(await page.locator(".world-cloud li button").last().innerText(),zh?"另存副本":"Save a copy");
      assert(await page.locator(".world-menu").evaluate(menu=>{
        const row=menu.querySelector(".world-cloud li");
        const boxes=[...row.children].map(node=>node.getBoundingClientRect());
        return menu.scrollWidth<=menu.clientWidth+1 && row.scrollWidth<=row.clientWidth+1 &&
          boxes.every((b,i)=>b.width>0 && boxes.slice(i+1).every(c=>b.right<=c.left||b.bottom<=c.top));
      }),"cloud panel layout "+width);
      await close();
    }
    assert.deepEqual(uploads,[]);
    const meta=await current();
    const key="sandspiel-cloud-link:"+meta.id;
    // Isolated storage, mock cloud only. Capture the 30-second timer so the
    // assertion controls the disconnect without speeding up game time.
    await page.evaluate(({key,meta})=>{
      localStorage.setItem(key,JSON.stringify({cloudRevision:8,localRevision:meta.revision}));
      const timeout=window.setTimeout.bind(window);
      window.setTimeout=(fn,ms,...args)=>{
        if(ms===30000){window.syncTimer=fn;return -10;}
        return timeout(fn,ms,...args);
      };
    },{key,meta});
    await open();
    const rename=async name=>{
      page.once("dialog",dialog=>dialog.accept(name));
      await page.locator(".world-row").filter({has:page.locator("[aria-current=true]")}).locator(".world-rename").click();
      await page.waitForFunction(n=>window.UI.state.worldStorage.current.name===n,name);
    };
    await rename("Renamed");
    assert.equal((await current()).revision,meta.revision+1);
    await close();
    assert.deepEqual(uploads,[]);
    await page.evaluate(()=>window.syncTimer());
    await page.waitForFunction(k=>JSON.parse(localStorage.getItem(k)).cloudRevision===9,key);
    assert.deepEqual(uploads,[{name:"Renamed",expectedRevision:8,ticks:tick+1,path:"/save-api/worlds/"+meta.id}]);
    await page.reload();
    await page.waitForFunction(()=>window.UI?.state.worldStorage.current?.name==="Renamed");
    assert.equal((await current()).revision,meta.revision+1);
    assert.equal(uploads.length,1);
    console.log("Stationary probe, cloud localization, menu layouts and linked background rename passed");
  } finally {await page.close();}
};
