'use strict';
const assert=require('node:assert/strict'), {chromium}=require('playwright');
const baseline=process.env.BASE==='1';
(async()=>{const browser=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});try{
for(const [size,width,height,lang] of [[300,1280,800,'en'],[300,390,844,'zh'],[450,932,430,'en']]){
 const ctx=await browser.newContext({viewport:{width,height},hasTouch:width<1000,serviceWorkers:'block'});try{
 const p=await ctx.newPage(),errs=[];p.on('pageerror',e=>errs.push(e.message));
 await ctx.route('**/*',r=>new URL(r.request().url()).origin==='http://127.0.0.1:8080'?r.continue():r.abort());
 await p.addInitScript(lang=>{window.stopboot=true;localStorage.setItem('sandspiel-language',lang);window.contourLabels=[];const draw=CanvasRenderingContext2D.prototype.fillText;CanvasRenderingContext2D.prototype.fillText=function(t,...a){if(this.canvas.id==='data-overlay')window.contourLabels.push(String(t));return draw.call(this,t,...a)}},lang);
 await p.goto('http://127.0.0.1:8080/?size='+size);await p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
 assert.equal(await p.locator('#ui').getAttribute('data-build-commit'),process.env.EXPECTED_SHA);
 await p.evaluate(()=>UI.pause());
 if(!(await p.locator('.ecology-menu').count()))await p.locator('[data-species=Data]').click();
 const state=()=>p.evaluate(async()=>{const n=u.width(),a=new Int16Array(n*n*2);for(let x=0;x<n;x++)for(let y=0;y<n;y++){const i=(x*n+y)*2;a[i]=u.temperature_at(x,y);a[i+1]=u.species_at(x,y)}return [u.simulation_ticks(),u.undo_depth(),u.redo_depth(),Array.from(new Uint8Array(await crypto.subtle.digest('SHA-256',a.buffer))).join(',')]});
 for(const delta of [0,3,40]){
 await p.evaluate(d=>{u.reset();u.initialize_temperatures();u.heat_brush(92,94,59,d);window.contourLabels=[]},delta);
 const before=await state();await p.locator('[data-layer="temperature"]').click();
 await p.waitForFunction(d=>UI.state.dataSummary?.id==='temperature'&&UI.state.dataSummary.max===20+d,delta);
 const r=await p.evaluate(()=>({s:UI.state.dataSummary,legend:document.querySelector('.data-layer-legend').textContent,labels:[...new Set(contourLabels)],center:u.temperature_at(92,94),background:u.temperature_at(1,1)}));
 assert.equal(r.s.min,r.background);assert.equal(r.s.max,r.center);assert.equal(r.s.count,size*size);assert.equal(r.s.step,delta===3&&!baseline?1:5);
 assert.ok(r.legend.includes(lang==='zh'?'温度':'Temperature'));assert.ok(r.legend.includes((lang==='zh'?'间隔':'Interval')+' '+r.s.step));
 if(delta===3&&!baseline){assert.ok(r.s.segments>0);assert.ok(r.labels.some(t=>Number(t)>20&&Number(t)<=23))}else if(delta===0||delta===3){assert.equal(r.s.segments,0)}else assert.ok(r.s.segments>0);
 assert.deepEqual(await state(),before);console.log(JSON.stringify({baseline,size,width,height,lang,delta,...r,unchanged:true}));
 await p.locator('[data-layer="soilWater"]').click();await p.waitForFunction(()=>UI.state.dataSummary?.id==='soilWater');assert.equal(await p.evaluate(()=>UI.state.dataSummary.count),0);
 await p.locator('[data-layer=""]').click();await p.locator('#data-overlay').waitFor({state:'hidden'});
 }
 assert.deepEqual(errs,[]);
 }finally{await ctx.close()}
}
}finally{await browser.close()}})().catch(e=>{console.error(e);process.exitCode=1});
