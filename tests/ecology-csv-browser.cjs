"use strict";
const assert=require("node:assert/strict");
const fs=require("node:fs");
const {chromium}=require("playwright");
const origin="http://127.0.0.1:8080";
const labels={en:"Download data (CSV)",zh:"下载数据（CSV）"};
(async()=>{
 const b=await chromium.launch({headless:true,args:["--no-sandbox","--disable-dev-shm-usage","--enable-unsafe-swiftshader","--use-gl=angle","--use-angle=swiftshader"]});
 try{
  for(const [lang,width,height,docked] of [["en",1280,800,true],["zh",390,844,false],["en",568,320,false]]){
   const c=await b.newContext({viewport:{width,height},acceptDownloads:true,serviceWorkers:"block",hasTouch:width<700});
   await c.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
   const p=await c.newPage();
   await p.goto(origin+"/?lang="+lang+"&size=300");
   await p.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u?.width()===300);
   await p.evaluate(()=>{if(!window.paused)UI.togglePause();});
   if(!docked)await p.locator('.ecology-button').click();
   const panel=p.locator(docked?'#ecology-dock .ecology-menu':'.game-panel .ecology-menu');
   await panel.waitFor();
   assert.equal(await panel.count(),1);
   const button=panel.getByRole("button",{name:labels[lang],exact:true});
   await button.waitFor();
   await p.evaluate(()=>{
    window.u.paint(70,70,3,window.species.Water);
    window.u.restore_simulation_ticks(120);
   });
   await panel.locator('[data-ecology-clock="120"]').waitFor();
   const screen=async()=>p.evaluate(()=>{
    const canvas=document.getElementById("sand-canvas").getBoundingClientRect();
    const control=document.querySelector(".game-panel").getBoundingClientRect();
    return [canvas.x,canvas.y,canvas.width,canvas.height,control.x,control.y,document.documentElement.scrollWidth,innerWidth];
   });
   const layout=await screen();
   assert.ok(Math.abs(layout[2]-layout[3])<2);
   assert.ok(layout[6]<=layout[7]+1);
   if(width<height)assert.ok(layout[1]+layout[3]<=layout[5]+3);
   else assert.ok(layout[0]+layout[2]<=layout[4]+3);
   const fields=["plants","mites","predators","fungi","seeds","water","minerals"];
   const counts=await Promise.all(fields.map(x=>panel.locator('[data-ecology-stat="'+x+'"]').textContent()));
   assert.ok(Number(counts[5])>0,"missing synthetic water");
   const state=()=>p.evaluate(()=>[window.u.simulation_ticks(),window.paused,window.UI.state.worldStorage.current.revision]);
   const before=await state();
   const file=p.waitForEvent("download");
   await button.scrollIntoViewIfNeeded();
   await button.click();
   const download=await file;
   assert.equal(download.suggestedFilename(),"sandspiel-ecology-t120.csv");
   const rows=fs.readFileSync(await download.path(),"utf8").trim().split(/\r?\n/);
   assert.equal(rows[0],"simulation_tick,grass_cells,mites,predators,fungus_cells,grass_seeds,water_units,modeled_mineral_units");
   assert.equal(rows.at(-1),["120",...counts].join(","));
   assert.ok(rows.some(s=>s.startsWith("0,")));
   assert.deepEqual(await state(),before,"download wrote or advanced the current world");
   assert.deepEqual(await screen(),layout,"download changed the layout");
   assert.equal(await panel.locator(".ecology-chart").count(),1);
   console.log(lang,width,height,"recorded census CSV, scrollable export, no mutation");
   await c.close();
  }
 }finally{await b.close()}
})().catch(e=>{console.error(e);process.exitCode=1});
