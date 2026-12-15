const assert = require("node:assert/strict");

async function checkEntryLanguage(browser, url) {
  const open = async (page, lang, query, world) => {
    const entry = new URL(url);
    entry.searchParams.set("size", "300");
    entry.searchParams.set("lang", query);
    if (world) entry.searchParams.set("world", world);
    await page.goto(entry.href, { waitUntil: "domcontentloaded" });
    await page.waitForFunction(expected =>
      window.UI?.state.worldStorage.ready && window.UI.state.language === expected &&
      window.u?.width() === 300, lang);
    assert.equal(await page.locator("html").getAttribute("lang"), lang === "zh" ? "zh-CN" : "en");
    assert.equal((await page.locator('[data-species="Sand"]').innerText()).trim(), lang === "zh" ? "沙" : "Sand");
  };
  const current = page => page.evaluate(() => window.UI.state.worldStorage.current);
  const snapshot = (page, id) => page.evaluate(async worldId => {
    const db = await new Promise((ok, no) => {
      const request = indexedDB.open("sandspiel-worlds", 1);
      request.onsuccess = () => ok(request.result);
      request.onerror = () => no(request.error);
    });
    try {
      const record = await new Promise((ok, no) => {
        const request = db.transaction("snapshots").objectStore("snapshots").get(worldId);
        request.onsuccess = () => ok(request.result);
        request.onerror = () => no(request.error);
      });
      const bytes = [...new Uint8Array(await crypto.subtle.digest("SHA-256", record.bytes))];
      return { bytes, format: record.format, ticks: record.ticks };
    } finally { db.close(); }
  }, id);
  for (const [lang, saved, name] of [["en", "zh", "World 1"], ["zh", "en", "世界 1"]]) {
    // Use independent browser storage so the linked locale must win even before
    // the first world is named, not just after the toolbar mounts.
    const page = await browser.newPage({
      locale: "en-US", ...(lang === "zh" && { hasTouch: true, deviceScaleFactor: 2 }),
      viewport: lang === "zh" ? { width: 390, height: 844 } : { width: 1280, height: 800 }
    });
    try {
      await page.addInitScript(previous => {
        if (!sessionStorage.getItem("locale-test-initialized")) {
          localStorage.setItem("sandspiel-language", previous);
          sessionStorage.setItem("locale-test-initialized", "yes");
        }
      }, saved);
      await open(page, lang, lang);
      assert.equal((await current(page)).name, name);
      assert.equal(await page.evaluate(() => localStorage.getItem("sandspiel-language")), lang);
      if (lang === "zh") continue;
      // Edit a disposable world using the real UI, then carry the other
      // language into it without changing the custom name or committed save.
      const customName = "语言边界 / Keep my world";
      await page.locator('[data-species="Wall"]').click();
      const box = await page.locator("#sand-canvas").boundingBox();
      await page.mouse.click(box.x+(120.5/300)*box.width, box.y+(80.5/300)*box.height);
      await page.waitForFunction(() => u.species_at(120,80) === species.Wall);
      await page.locator(".world-manager-button").click();
      page.once("dialog", d => d.accept(customName));
      await page.locator(".world-rename").click();
      await page.waitForFunction(name => window.UI.state.worldStorage.current.name === name, customName);
      const renamed = await current(page);
      await page.locator(".world-save").click();
      await page.waitForFunction(r => window.UI.state.worldStorage.current.revision > r &&
        window.UI.state.worldStorage.status === "saved", renamed.revision);
      const before = await current(page);
      const stored = await snapshot(page, before.id);
      await open(page, "zh", "zh", before.id);
      await page.waitForFunction(() => u.species_at(120,80) === species.Wall);
      assert.deepEqual(await current(page), before);
      assert.deepEqual(await snapshot(page, before.id), stored);
      await open(page, "en", "en", before.id);
      await page.locator(".language-toggle").click();
      await page.waitForFunction(() => window.UI?.state.language === "zh");
      const after = new URL(page.url());
      assert.equal(after.searchParams.get("size"), "300");
      assert.equal(after.searchParams.get("world"), before.id);
      assert.equal(after.searchParams.get("lang"), "zh");
      await page.reload({ waitUntil: "domcontentloaded" });
      await page.waitForFunction(() => window.UI?.state.language === "zh");
      await open(page, "zh", "invalid", before.id);
      await page.getByRole("button", { name: "说明", exact: true }).click();
      await page.locator(".Info").getByRole("heading", { name: "元素说明", exact: true }).waitFor();
      assert.match(await page.locator(".Info").innerText(), /自由创造的落沙沙盒游戏/);
    } finally { await page.close(); }
  }
  console.log("Language entry: first-world names and UI match link in both directions; custom name, IDB bytes and world/size preserved; local toggle, reload, invalid query and Info passed");
}

module.exports = async function checkNavigation(browser, url) {
  await checkEntryLanguage(browser, url);
  await require("./world-navigation-locale.cjs")(browser, url);
  const page=await browser.newPage({hasTouch:true,deviceScaleFactor:2,locale:"en-US",viewport:{width:1280,height:800}});
  try {
    await page.goto(url+"?size=300");
    await page.waitForFunction(()=>window.UI?.camera && window.UI.state.worldStorage.ready);
    const sequence=await page.locator(".element-button[data-category]").evaluateAll(buttons=>buttons.map(b=>b.dataset.species));
    assert.deepEqual(sequence,[
      "Sand","Stone","Soil","Organic","Wood","Wall","Water","Ice","Steam","Cloud","Gas",
      "Seed","Plant","TreeSeed","Fungus","Mite","Predator","Fire","Lava","Oil","Acid",
      "Wind","Heat","Cool","Empty","Cloner","Dust","Rocket"
    ]);
    await page.evaluate(()=>{
      const u=window.u;
      u.flush_undos();
      for(const method of ["paint","push_undo","heat_brush"]) {
        const orig=u[method].bind(u);
        window[method+"Calls"]=[];
        u[method]=(...args)=>{ window[method+"Calls"].push(args);return orig(...args); };
      }
    });
    const state=()=>page.evaluate(()=>[window.u.simulation_ticks(),window.paintCalls.length,
      window.push_undoCalls.length,window.heat_brushCalls.length,window.UI.state.worldStorage.current.revision]);
    // Commit the new world's format upgrade before checking for view-only writes.
    await page.locator(".world-manager-button").click();
    const beforeSave=await state();
    await page.locator(".world-save").click();
    await page.waitForFunction(r=>window.UI.state.worldStorage.current.revision>r,beforeSave[4]);
    await page.locator(".world-menu-heading button").click();
    const initial=await state();
    const pan=page.locator(".pan-button");
    const view=page.locator("#world-view");
    const home=page.locator(".home-view");
    const canvas=page.locator("#sand-canvas");
    await pan.click();
    await page.locator('[aria-label="Zoom in"]').click();
    let b=await view.boundingBox();
    const cx=b.x+b.width/2,cy=b.y+b.height/2;
    await page.mouse.move(cx,cy);
    await page.mouse.down();
    await page.mouse.move(cx+b.width*.2,cy,{steps:4});
    await page.mouse.up();
    let r=await canvas.boundingBox();
    assert(Math.abs(r.width-2*b.width)<1 && Math.abs(r.x-(b.x-.3*b.width))<2,JSON.stringify({b,r}));
    await page.mouse.move(cx,cy);
    await page.mouse.wheel(0,-200);
    await page.waitForFunction(()=>window.UI.state.zoom>2);
    await page.locator('[data-layer="temperature"]').click();
    await page.waitForFunction(()=>window.UI.state.dataSummary?.id==="temperature");
    r=await canvas.boundingBox();
    for (const selector of ["#fluid-canvas","#data-overlay"]) {
      const other=await page.locator(selector).boundingBox();
      for (const k of ["width","height","x","y"]) assert(Math.abs(r[k]-other[k])<1,"layer drift "+k);
    }
    await home.click();
    assert(Math.abs((await canvas.boundingBox()).width-b.width)<1);
    await pan.click();
    await page.locator('[data-species="Water"]').click();
    await page.setViewportSize({width:390,height:844});
    await page.waitForFunction(()=>!window.UI.state.ecologyDocked);
    const cdp=await page.context().newCDPSession(page);
    const touch=(type,touchPoints)=>cdp.send("Input.dispatchTouchEvent",{type,touchPoints});
    b=await view.boundingBox();
    const pt=(id,x,y)=>({id,x:b.x+x*b.width,y:b.y+y*b.height});
    // Both fingers down in one gesture before the delayed brush is committed.
    await touch("touchStart",[pt(1,.35,.5),pt(2,.65,.5)]);
    await touch("touchMove",[pt(1,.15,.5),pt(2,.85,.5)]);
    await touch("touchEnd",[]);
    await page.waitForFunction(()=>window.UI.state.zoom>2);
    await pan.tap();
    b=await view.boundingBox();
    await touch("touchStart",[pt(1,.5,.5)]);
    await touch("touchMove",[pt(1,.6,.45)]);
    await touch("touchCancel",[]);
    await page.setViewportSize({width:883,height:387});
    await page.waitForFunction(()=>window.UI.state.ecologyDocked);
    await page.locator(".language-toggle").click();
    assert.equal((await pan.innerText()).trim(),"空");
    await page.waitForTimeout(5500);
    assert.deepEqual(await state(),initial,"navigation or language change modified the save");
    await page.locator('[data-species="Wall"]').click();
    b=await view.boundingBox();
    r=await canvas.boundingBox();
    const x=b.x+b.width*.52, y=b.y+b.height*.49;
    await page.touchscreen.tap(x,y);
    const [actualX,actualY]=await page.evaluate(()=>window.paintCalls.at(-1));
    assert(Math.abs(actualX-(x-r.x)*300/r.width)<=1 && Math.abs(actualY-(y-r.y)*300/r.height)<=1);
    assert.equal((await state())[2],1,"tap is one undo");
    await pan.click();
    await home.click();
    assert(Math.abs((await canvas.boundingBox()).width-(await view.boundingBox()).width)<1);
    console.log("Navigation: categories, wheel, pinch, cancelled touch, rotation, read-only pan, same-cell drawing and layer alignment passed");
  } finally { await page.close(); }
};
