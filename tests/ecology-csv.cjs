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
   await p.evaluate(()=>{if(!UI.state.paused)UI.pause();u.restore_simulation_ticks(1200);});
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
  }finally{await c.close();}
 }
};
