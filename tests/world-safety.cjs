// Additional browser checks against the production bundle, in an isolated profile.
const assert = require("node:assert/strict");

module.exports = async function checkWorldSafety(browser, url) {
  await import("./recovery-format.mjs");
  await require("./classic-draft-guard.cjs")(browser,url);
  const page = await browser.newPage({locale:"en-US", viewport:{width:1280,height:800}});
  const ready = () => page.waitForFunction(() => window.UI?.state.worldStorage.ready && window.u?.width() === 300);
  const revision = () => page.evaluate(() => window.UI.state.worldStorage.current.revision);
  const close = () => page.locator(".world-menu-heading button").click();
  const open = () => page.locator(".world-manager-button").click();
  const id = "legacy-300";
  const key = "sandspiel-cloud-link:" + id;
  const svg = '<svg xmlns="http://www.w3.org/2000/svg"><rect width="300" height="300" fill="black"/></svg>';
  try {
    await page.addInitScript(() => {
      const legacy = "yagu-sand-canvas-v1";
      if (!sessionStorage.getItem("test-seeded")) {
        const draft = (n, ticks, energy) => JSON.stringify({
          format:5, cols:n, rows:n, ticks,
          cells:btoa(String.fromCharCode(11,energy,38,0) + "\0".repeat(n*n*4-4))
        });
        sessionStorage.setItem(legacy+"-300x300",draft(300,2300,81));
        sessionStorage.setItem(legacy,draft(300,5000,72));
        sessionStorage.setItem(legacy+"-450x450",draft(450,100,255));
        sessionStorage.setItem("test-seeded","yes");
      }
      window.sandUploads = 0;
      for (const method of ["texImage2D","texSubImage2D"]) {
        const gl = WebGLRenderingContext.prototype, original = gl[method];
        gl[method] = function(...args) {
          if (this.canvas.id === "sand-canvas") window.sandUploads++;
          return original.apply(this,args);
        };
      }
      window.pasteSVG = (text, target=document) => {
        const data = new DataTransfer();
        data.setData("text/plain",text);
        const event = new ClipboardEvent("paste",{clipboardData:data,bubbles:true,cancelable:true});
        target.dispatchEvent(event);
        return event.defaultPrevented;
      };
    });
    await page.goto(url);
    await ready();
    assert.deepEqual(await page.evaluate(() => {
      const k="yagu-sand-canvas-v1";
      return [window.UI.state.worldStorage.list.length,window.u.simulation_ticks(),
        window.u.plant_energy_at(0,0),window.u.plant_water_at(0,0),window.u.plant_nutrients_at(0,0),
        sessionStorage.getItem(k),sessionStorage.getItem(k+"-300x300"),!!sessionStorage.getItem(k+"-450x450")];
    }),[2,2300,81,6,2,null,null,true]);
    const initial = await revision();
    const uploads = await page.evaluate(() => window.sandUploads);
    assert(uploads > 0, "missing initial texture");
    await page.locator(".language-toggle").click();
    await page.locator(".language-toggle").click();
    await page.waitForTimeout(10500);
    assert.equal(await revision(),initial,"view-only interaction wrote the world");
    assert.equal(await page.evaluate(() => window.sandUploads),uploads,"paused sand uploaded again");

    // A second mutation arrives after snapshot capture, before IDB commit.
    // pagehide must persist the latest state and reload must not lose it.
    await page.evaluate(() => {
      const proto=IDBObjectStore.prototype, put=proto.put;
      proto.put=function(...args) {
        const result=put.apply(this,args);
        if (this.name==="snapshots") {
          proto.put=put;
          document.querySelector("#ecology-dock .ecology-step").click();
          dispatchEvent(new Event("pagehide"));
        }
        return result;
      };
      document.querySelector("#ecology-dock .ecology-step").click();
    });
    await page.waitForFunction(n => window.UI.state.worldStorage.current.revision > n,initial);
    assert.equal(await page.evaluate(() => window.u.simulation_ticks()),2302);
    await page.reload();
    await ready();
    assert.equal(await page.evaluate(() => window.u.simulation_ticks()),2302,"lost in-flight edit");
    assert.equal(await page.evaluate(() => window.UI.state.worldStorage.list.length),2);

    // Unknown journal versions must not be guessed as legacy or replace
    // the last committed world. Keep the original payload for recovery.
    const unknown=await page.evaluate(()=>{
      const meta=UI.state.worldStorage.current,n=300;
      const raw=JSON.stringify({format:99,revision:meta.revision,at:meta.updatedAt+1,
        cells:btoa("\0".repeat(n*n*4)),heat:btoa("\0".repeat(n*n*2)),ticks:9999});
      localStorage.setItem("sandspiel-recovery:"+meta.id,raw);
      return {raw,revision:meta.revision};
    });
    await page.reload();
    await ready();
    const afterUnknown=await page.evaluate(()=>{
      const meta=UI.state.worldStorage.current;
      return {raw:localStorage.getItem("sandspiel-recovery:"+meta.id),revision:meta.revision,
        ticks:u.simulation_ticks()};
    });
    assert.deepEqual(afterUnknown,{...unknown,ticks:2302},
      "an unsupported journal replaced or deleted the last valid checkpoint");
    assert.equal(await page.evaluate(()=>{
      const key="sandspiel-recovery:"+UI.state.worldStorage.current.id;
      const paused=window.paused;
      window.paused=false;
      try { dispatchEvent(new Event("pagehide")); }
      finally { window.paused=paused; }
      return localStorage.getItem(key);
    }),unknown.raw,"pagehide overwrote the retained future journal");

    const stale=await page.evaluate(()=>{
      const meta=UI.state.worldStorage.current,key="sandspiel-recovery:"+meta.id;
      const entry=JSON.parse(localStorage.getItem(key));
      entry.at=meta.updatedAt-1;
      const raw=JSON.stringify(entry);
      localStorage.setItem(key,raw);
      return raw;
    });
    await page.reload();
    await ready();
    assert.deepEqual(await page.evaluate(()=>{
      const meta=UI.state.worldStorage.current,key="sandspiel-recovery:"+meta.id;
      const raw=localStorage.getItem(key);
      localStorage.removeItem(key);
      return {raw,revision:meta.revision,ticks:u.simulation_ticks()};
    }),{raw:stale,revision:unknown.revision,ticks:2302},
      "this build discarded a stale-looking future recovery journal");

    // A newer-looking old journal can carry valid cells and heat, but it
    // cannot represent a newer committed world or its simulation clock.
    const recoveryState=()=>page.evaluate(()=>{
      const meta=UI.state.worldStorage.current;
      return {format:meta.format,revision:meta.revision,ticks:u.simulation_ticks(),
        raw:localStorage.getItem("sandspiel-recovery:"+meta.id)};
    });
    for(const format of [4,null]){
      const raw=await page.evaluate(format=>{
        const meta=UI.state.worldStorage.current, n=300;
        const prior={at:meta.updatedAt+1,revision:meta.revision,writer:"old-format-test-tab",
          cells:btoa(String.fromCharCode(11,66,22,0)+"\0".repeat(n*n*4-4)),
          heat:btoa("\0".repeat(n*n*2))};
        if(format!==null)prior.format=format;
        const encoded=JSON.stringify(prior);
        localStorage.setItem("sandspiel-recovery:"+meta.id,encoded);
        return encoded;
      },format);
      await page.reload();
      await ready();
      const expected={format:5,revision:unknown.revision,ticks:2302,raw};
      assert.deepEqual(await recoveryState(),expected,"an older journal downgraded a saved world");
      await page.evaluate(()=>{
        const paused=window.paused;
        window.paused=false;
        try {dispatchEvent(new Event("pagehide"));}
        finally {window.paused=paused;}
      });
      assert.deepEqual(await recoveryState(),expected,"pagehide erased the retained old journal");
    }
    await page.evaluate(()=>localStorage.removeItem("sandspiel-recovery:"+UI.state.worldStorage.current.id));
    console.log("Preserved committed format and clock with explicit and unversioned older recovery journals");

    for (const mode of ["newer-truncated", "older-bad-clock", "valid-older"]) {
      const raw = await page.evaluate(mode => {
        const meta=UI.state.worldStorage.current,n=300;
        const record={format:5,revision:meta.revision,writer:"known-format-test-tab",
          at:meta.updatedAt+(mode==="newer-truncated"?1:-1),
          cells:btoa("\0".repeat(mode==="newer-truncated"?4:n*n*4)),
          heat:btoa("\0".repeat(n*n*2)),ticks:mode==="older-bad-clock"?-1:2301};
        const raw=JSON.stringify(record);
        localStorage.setItem("sandspiel-recovery:"+meta.id,raw);
        return raw;
      }, mode);
      await page.reload();
      await ready();
      const expected={format:5,revision:unknown.revision,ticks:2302,
        raw:mode==="valid-older"?null:raw};
      const check = async message => {
        const {raw,...committed}=await recoveryState();
        assert.deepEqual(committed,{format:expected.format,revision:expected.revision,ticks:expected.ticks},message);
        assert.ok(raw===expected.raw,message);
      };
      await check(mode+" altered the committed world or recovery record");
      if(mode!=="valid-older"){
        await page.evaluate(()=>{
          const paused=window.paused;
          window.paused=false;
          try {dispatchEvent(new Event("pagehide"));}
          finally {window.paused=paused;}
        });
        await check(mode+" was overwritten by pagehide");
        await page.evaluate(()=>localStorage.removeItem("sandspiel-recovery:"+UI.state.worldStorage.current.id));
      }
    }
    console.log("Preserved rejected known-format journals while removing a valid superseded journal");

    // Pasting into a text field or cancelling an import cannot reset the canvas.
    assert.equal(await page.evaluate(text => {
      const input=document.createElement("input");
      document.body.append(input);
      const intercepted=window.pasteSVG(text,input);
      input.remove();
      return intercepted;
    },svg),false);
    page.once("dialog",d=>d.dismiss());
    await page.evaluate(text=>window.pasteSVG(text),svg);
    await page.waitForFunction(()=>!window.UI.loadingSVG);
    assert.equal(await page.evaluate(()=>window.UI.state.worldStorage.list.length),2);
    page.once("dialog",d=>d.accept());
    await page.evaluate(text=>window.pasteSVG(text),svg);
    await page.locator(".world-menu").waitFor();
    assert.equal(await page.locator(".world-row").count(),3);
    assert.equal(await page.evaluate(()=>window.u.simulation_ticks()),2302);
    assert.equal(new URL(page.url()).searchParams.get("world"),id);
    await close();
    console.log("Draft recovery, invalid reserves, pause, dock edits, in-flight save and isolated SVG import passed");

    // Mock only the network. Exercise the real game adapter and IndexedDB.
    const linked = await revision();
    await page.evaluate(({key,linked})=>localStorage.setItem(key,JSON.stringify({cloudRevision:1,localRevision:linked})),{key,linked});
    const bytes = Buffer.alloc(300*300*4);
    bytes[0]=1;
    const snapshot = {format:5,size:300,cells:bytes.toString("base64"),heat:Buffer.alloc(300*300*2).toString("base64"),ticks:4321,history:[]};
    let remoteRevision = 2;
    await page.route("**/save-api/**", route => {
      const path=new URL(route.request().url()).pathname;
      const meta={id,name:"Remote",size:300,revision:remoteRevision};
      return route.fulfill({json:path.endsWith("/session")?{authenticated:true,checkpoint:2}:
        path.endsWith("/worlds")?{worlds:[meta]}:{...meta,snapshot}});
    });
    await open();
    const pull = page.locator(".world-cloud li button").first();
    await Promise.all([page.waitForEvent("domcontentloaded"),pull.click()]);
    await ready();
    assert.equal(await page.evaluate(()=>window.u.simulation_ticks()),4321);
    assert.deepEqual(await page.evaluate(k=>JSON.parse(localStorage.getItem(k)),key),
      {cloudRevision:2,localRevision:linked+1});
    remoteRevision=3;
    snapshot.ticks=9876;
    await open();
    await pull.waitFor();
    await page.evaluate(()=>{
      const proto=IDBObjectStore.prototype, all=proto.getAll;
      proto.getAll=function(...args){
        if(this.name==="worlds"){
          proto.getAll=all;
          throw Error("injected list refresh failure after cloud commit");
        }
        return all.apply(this,args);
      };
    });
    await pull.click();
    await page.locator(".world-error").waitFor({timeout:15000});
    await page.locator(".world-save").click();
    await page.reload();
    await ready();
    assert.equal(await page.evaluate(()=>window.u.simulation_ticks()),9876,"stale memory overwrote imported world");
    console.log("Cloud revision, durable import and failed post-import refresh passed");
  } finally { await page.close(); }
  await require("./recovery-peer.cjs")(browser,url);
  await require("./shared-bed-save.cjs")(browser,url);
  await require("./svg-red-import-browser.cjs")(browser,url);
  await require("./svg-fit-import-browser.cjs")(browser,url);
};
