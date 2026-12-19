'use strict';
const assert=require('node:assert/strict'),{chromium}=require('playwright'),fs=require('node:fs');
const baseline=process.env.BASE==='1';
(async()=>{const browser=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});try{
for(const [size,width,height,lang] of [[300,1280,800,'en'],[450,390,844,'zh'],[300,932,430,'en']]){
const ctx=await browser.newContext({viewport:{width,height},hasTouch:width<1000,serviceWorkers:'block'});try{const p=await ctx.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));p.on('dialog',d=>d.accept());
await ctx.route('**/*',r=>new URL(r.request().url()).origin==='http://127.0.0.1:8080'?r.continue():r.abort());
await p.addInitScript(lang=>{window.stopboot=true;localStorage.setItem('sandspiel-language',lang)},lang);
await p.goto('http://127.0.0.1:8080/?size='+size);await p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);assert.equal(await p.locator('#ui').getAttribute('data-build-commit'),process.env.EXPECTED_SHA);
await p.evaluate(()=>UI.pause());if(!await p.locator('.ecology-menu').isVisible())await p.locator('[data-species=Data]').click();
for(const n of [0,1,2,4,6,13]){const tick=1200+n;await p.evaluate(({n,tick})=>{u.reset();u.restore_simulation_ticks(tick);for(let i=0;i<n;i++)u.paint(20+2*i,20,1,species.Plant);}, {n,tick});
await p.getByRole('button',{name:lang==='zh'?'清除曲线':'Clear graph',exact:true}).click();const g=p.locator('svg.ecology-chart');await p.waitForFunction(t=>document.querySelector('.ecology-chart > text:last-child')?.textContent===String(t),tick);
const grid=await g.locator('g').evaluateAll(gs=>gs.map(v=>[Number(v.querySelector('text').textContent),+v.querySelector('line').getAttribute('y1')]));
const peak=Math.max(1,n);const expected=[...new Set([0,1,2,3].map(k=>Math.round(peak*(3-k)/3)))];assert.deepEqual(grid.map(v=>v[0]),baseline?[0,1,2,3].map(k=>Math.round(peak*(3-k)/3)):expected);
const mismatch=grid.filter(([v,y])=>Math.abs(v-peak*(100-y)/90)>1e-6).length;
assert.equal(mismatch,baseline&&peak%3!==0?2:0);assert.equal(await g.locator('circle').count(),5);assert.equal(Number(await g.locator('circle').first().getAttribute('cy')),n?10:100);
const dl=p.waitForEvent('download');await p.locator('.ecology-history-export').click();const csv=fs.readFileSync(await (await dl).path(),'utf8').trim().split(/\r?\n/);assert.equal(csv.length,2);assert.deepEqual(csv[1].split(',').slice(0,2).map(Number),[tick,n]);
assert.equal(await p.evaluate(()=>u.simulation_ticks()),tick);assert.equal(await p.evaluate(()=>u.ecology_stats()[species.Plant]),n);console.log(JSON.stringify({baseline,size,width,height,lang,tick,n,grid,mismatch,csv:csv[1]}));
}assert.deepEqual(errors,[]);}finally{await ctx.close()}}}finally{await browser.close()}})().catch(e=>{console.error(e);process.exitCode=1;});