const assert=require("node:assert/strict"),fs=require("node:fs/promises");
module.exports=async function(browser,url) {
  for(const [size,lang,width,height] of [[300,"en",1280,800],[450,"zh",390,844],[300,"en",844,390]]){
    const c=await browser.newContext({viewport:{width,height},locale:lang,serviceWorkers:"block"});
    try{
      await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(url).origin?r.continue():r.abort());
      await c.addInitScript(()=>{window.stopboot=true;});
      const p=await c.newPage(),entry=new URL(url);entry.searchParams.set("lang",lang);entry.searchParams.set("size",size);
      const ready=()=>p.waitForFunction(size=>window.UI?.state.worldStorage.ready && window.u?.width()===size,size);
      const open=()=>p.locator(".world-manager-button").click();
      const id=()=>new URL(p.url()).searchParams.get("world");
      const exp=async()=>{const q=p.waitForEvent("download");await p.locator(".world-backup-export").click();return JSON.parse(await fs.readFile(await (await q).path(),"utf8"));};
      await p.goto(entry.href);await ready();await open();
      const initial=id(),seed="wet-bank / 湖岸 01",label=lang==="zh"?"湿岸草甸":"Wet-bank meadow";
      await p.locator(".world-name").fill("MAP01");
      await p.locator(".world-new-size").selectOption(String(size));
      await p.locator(".world-terrain-options summary").click();
      assert.equal(await p.locator('.world-environment option[value="wet-bank-meadow"]').textContent(),label);
      await p.locator(".world-environment").selectOption("wet-bank-meadow");
      await p.locator(".world-terrain-seed").fill(seed);
      assert.equal(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth),true);
      await p.locator(".world-create-button").click();await p.waitForURL(u=>u.searchParams.get("world")!==initial);await ready();
      await p.evaluate(()=>{UI.pause();u.paint(19,16,1,species.Stone);u.restore_simulation_ticks(457);});
      await open();const a=await exp();assert.equal(a.terrain.version,2);assert.equal(a.terrain.variant,"wet-bank-meadow");
      assert.equal(a.terrain.seed,seed);assert.equal(a.terrain.environment,"grassland");assert.equal(a.snapshot.ticks,457);
      assert.ok((await p.locator(".world-terrain-info").textContent()).includes(label));
      const old=id();await p.locator(".world-backup-file").setInputFiles({name:"wet.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(a))});
      await p.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==old);await ready();
      await p.reload();await ready();assert.deepEqual(await p.evaluate(()=>[u.simulation_ticks(),u.species_at(19,16)]),[457,13]);
      await open();const b=await exp();assert.deepEqual(b.terrain,a.terrain);
      assert.equal(b.snapshot.cells,a.snapshot.cells);assert.equal(b.snapshot.heat,a.snapshot.heat);
      console.log("MAP01_BROWSER",lang,size,width+"x"+height,"wet-bank keyword, optional create/import/refresh, metadata, hand-painted cells, heat, tick preserved");
    }finally{await c.close();}
  }
}
