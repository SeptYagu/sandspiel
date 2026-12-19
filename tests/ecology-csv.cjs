const a=require("node:assert/strict"),fs=require("node:fs");
module.exports=async function checkEcologyCsv(browser,base){
 for(const [tag,lang,size,viewport] of [
  ["desktop","en",300,{width:1320,height:850}],
  ["portrait","zh",450,{width:390,height:844}],
  ["landscape","en",450,{width:844,height:390}],
 ]){
  const c=await browser.newContext({viewport,hasTouch:tag!=="desktop",locale:lang==="zh"?"zh-CN":"en-US",acceptDownloads:true,serviceWorkers:"block"});
  try{
   await c.addInitScript(()=>window.stopboot=true);
   await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
   const p=await c.newPage(),errs=[];p.on("pageerror",e=>errs.push(e.message));
   await p.goto(base+"?size="+size+"&lang="+lang);
   await p.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
   if(!(await p.locator(".ecology-menu").isVisible()))await p.locator(".ecology-button").press("Enter");
   const button=p.locator(".ecology-history-export");
   await button.waitFor({state:"visible"});
   a.equal(await button.textContent(),lang==="zh"?"导出 CSV":"Export CSV");
   a.equal(await button.isEnabled(),true);
   await p.evaluate(()=>{if(!UI.state.paused)UI.pause();});
   p.once('dialog',d=>void d.accept());
   await p.getByRole('button',{name:lang==="zh"?"清除曲线":"Clear graph",exact:true}).click();
   await p.waitForFunction(()=>document.querySelectorAll('.ecology-chart circle').length===5);
   const one=await p.locator('.ecology-chart').evaluate(el=>({
     markers:[...el.querySelectorAll('circle')].map(n=>[Number(n.getAttribute('cx')),Number(n.getAttribute('cy')),Number(n.getAttribute('r'))]),
     axis:[...el.querySelectorAll('text[y="119"]')].map(n=>Number(n.textContent)),
     points:el.querySelectorAll('polyline').length,
     values:['plants','mites','predators','fungi','seeds'].map(k=>Number(document.querySelector('[data-ecology-stat="'+k+'"]').textContent)),
     tick:u.simulation_ticks()
   }));
   a.equal(one.points,0);
   a.deepEqual(one.axis,[one.tick]);
   const peak=Math.max(1,...one.values);
   a.deepEqual(one.markers,one.values.map(n=>[164,100-90*n/peak,2.5]));
   console.log("PASS first ecology observation",tag,lang,"five measured markers and one tick label");
   await p.evaluate(()=>u.restore_simulation_ticks(1200));
   await p.locator('[data-ecology-clock="1200"]').waitFor();
   const snapshot=()=>p.evaluate(()=>{
    const b=document.querySelector('#world-view').getBoundingClientRect();
    const c=document.querySelector('.ecology-menu').getBoundingClientRect();
    const row=['plants','mites','predators','fungi','seeds','water','minerals'].map(k=>Number(document.querySelector('[data-ecology-stat="'+k+'"]').textContent));
    const chart=[...document.querySelectorAll('.ecology-chart polyline')].map(e=>e.getAttribute('points'));
    return {tick:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),rng:Array.from(u.simulation_random_state()),paused:UI.state.paused,
      row,chart,board:[b.x,b.y,b.width,b.height],overflow:document.documentElement.scrollWidth>innerWidth+1,
      overlap:Math.min(b.right,c.right)-Math.max(b.left,c.left)>1&&Math.min(b.bottom,c.bottom)-Math.max(b.top,c.top)>1};
   });
   const prior=await snapshot();
   a.equal(prior.tick,1200);a.ok(prior.chart.length&&prior.paused&&!prior.overflow&&!prior.overlap);
   const [d]=await Promise.all([p.waitForEvent('download'),button.press('Enter')]);
   a.equal(d.suggestedFilename(),'sandspiel-observations-1200.csv');
   const txt=fs.readFileSync(await d.path(),'utf8');
   const lines=txt.split("\r\n");a.equal(lines.pop(),"");
   a.equal(lines.shift(),'tick,grass,mites,predators,fungi,grass_seeds,water_units,mineral_units');
   a.ok(lines.length>=2&&lines.length<=240);
   const rows=lines.map(l=>[...l.split(',').map(Number)]);
   a.ok(rows.every((row,i)=>row.length===8&&row.every(Number.isSafeInteger)&&(!i||row[0]>rows[i-1][0])));
   a.deepEqual(rows.at(-1),[prior.tick,...prior.row]);
   a.deepEqual(await snapshot(),prior);
   a.deepEqual(errs,[]);
   console.log("PASS ecology CSV",tag,lang,"actual download, retained data, unchanged clock/undo/RNG/canvas");
   const readBirths=()=>p.evaluate(()=>Array.from(u.animal_birth_observation()));
   const marks=p.locator(".ecology-births summary");
   a.equal(await marks.textContent(),lang==="zh"?"动物自然出生":"Natural animal births");
   a.deepEqual(await readBirths(),[1200,0,0,0]);
   const fixture=[77,0,7,2];
   a.equal(await p.evaluate(data=>u.restore_animal_birth_observation(Uint32Array.from(data)),fixture),true);
   const boxes=await snapshot();
   await marks.press("Enter");
   a.equal(await p.locator("[data-birth-mites]").textContent(),"7");
   a.equal(await p.locator("[data-birth-predators]").textContent(),"2");
   a.equal(await p.locator("[data-birth-day]").getAttribute("data-birth-day"),"1");
   a.deepEqual(await snapshot(),boxes);
   await marks.press("Enter");
   a.deepEqual(await readBirths(),fixture);
   a.deepEqual(await snapshot(),boxes);
   const deaths=()=>p.evaluate(()=>Array.from(u.animal_death_observation()));
   a.deepEqual(await deaths(),[1200,0,...Array(10).fill(0)]);
   const deathFixture=[77,0,1,3,4,5,6,0,7,0,0,0];
   a.equal(await p.evaluate(data=>u.restore_animal_death_observation(Uint32Array.from(data)),deathFixture),true);
   const germ=()=>p.evaluate(()=>Array.from(u.grass_germination_observation()));
   a.deepEqual(await germ(),[1200,0,0,0]);
   const grassFixture=[77,0,5,2];
   a.equal(await p.evaluate(values=>u.restore_grass_germination_observation(Uint32Array.from(values)),grassFixture),true);
   const gm=p.locator(".ecology-germinations summary");
   a.equal(await gm.textContent(),lang==="zh"?"草籽发芽记录":"Grass germination");
   await gm.press("Enter");
   a.equal(await p.locator("[data-germination-direct]").textContent(),"5");
   a.equal(await p.locator("[data-germination-shared]").textContent(),"2");
   a.deepEqual(await snapshot(),boxes);
   await gm.press("Enter");
   a.deepEqual(await germ(),grassFixture);
   const dm=p.locator(".ecology-deaths summary");
   a.equal(await dm.textContent(),lang==="zh"?"动物死因记录":"Recorded animal deaths");
   await dm.press("Enter");
   await p.locator(".ecology-deaths[open] [data-death-mites]").first().waitFor({state:"visible"});
   a.deepEqual(await p.locator("[data-death-mites]").allTextContents(),["1","3","4","5","6"]);
   a.deepEqual(await p.locator("[data-death-predators]").allTextContents(),["0","7","0","0","0"]);
   a.deepEqual(await snapshot(),boxes);
   await dm.press("Enter");
   if(tag==="desktop"){
     const revision=await p.evaluate(()=>UI.state.worldStorage.current.revision);
     await p.locator(".world-manager-button").click();
     await p.locator(".world-save").click();
     await p.waitForFunction(v=>UI.state.worldStorage.current.revision>v,revision);
     await p.reload();
     await p.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
     a.deepEqual(await germ(),grassFixture);
     a.deepEqual(await readBirths(),fixture);
     a.deepEqual(await deaths(),deathFixture);
     await p.locator(".world-manager-button").click();
     const [backup]=await Promise.all([p.waitForEvent("download"),p.locator(".world-backup-export").click()]);
     const file=await backup.path();
     const payload=fs.readFileSync(file);
     a.deepEqual(JSON.parse(payload).snapshot.animalBirths,fixture);
     a.deepEqual(JSON.parse(payload).snapshot.animalDeaths,deathFixture);
     a.deepEqual(JSON.parse(payload).snapshot.grassGerminations,grassFixture);
     const wid=await p.evaluate(()=>UI.state.worldStorage.current.id);
     await p.locator(".world-backup-file").setInputFiles({name:"birth-observation.sandspiel.json",mimeType:"application/json",buffer:payload});
     await p.waitForFunction(old=>{
       const storage=window.UI?.state?.worldStorage;
       return window.u&&storage?.ready&&storage.current?.id&&storage.current.id!==old;
     },wid);
     a.deepEqual(await readBirths(),fixture);
     a.deepEqual(await deaths(),deathFixture);
     a.deepEqual(await germ(),grassFixture);
     const old=JSON.parse(payload);
     delete old.snapshot.grassGerminations;
     if(!(await p.locator(".world-backup-file").count()))await p.locator(".world-manager-button").click();
     const oldWid=await p.evaluate(()=>UI.state.worldStorage.current.id);
     await p.locator(".world-backup-file").setInputFiles({name:"legacy-before-grass-germination.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(old))});
     await p.waitForFunction(id=>window.u&&UI.state.worldStorage.ready&&UI.state.worldStorage.current?.id!==id,oldWid);
     a.deepEqual(await germ(),[1200,0,0,0]);
     a.deepEqual(await readBirths(),fixture);
   }
   a.deepEqual(errs,[]);
   console.log("PASS birth observation",tag,lang,"actual panel, read-only interaction and retained checkpoint");
   console.log("PASS recorded death observation",tag,lang,"separate observed causes, read-only interaction and retained checkpoint");
  }finally{await c.close();}
 }
};
