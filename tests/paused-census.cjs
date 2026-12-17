'use strict';
const a=require('node:assert/strict'),path=require('node:path'),fs=require('node:fs'),{chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
const pathTo=process.env.DIST??'dist',sha=process.env.SHA??process.env.GITHUB_SHA;
a.ok(/^[0-9a-f]{40}$/.test(sha), 'Required exact source SHA');
const origin='https://sandspiel.yagu1.us.ci/', candidate=process.env.CANDIDATE==='1';
function artifact(dir, sha){
  const path=require("node:path");
  const root=path.resolve(dir);
  assert.equal(fs.readFileSync(path.join(root,"build-commit.txt"),"utf8").trim(),sha);
  const types={html:"text/html; charset=utf-8",js:"text/javascript",css:"text/css",wasm:"application/wasm",json:"application/json",png:"image/png",svg:"image/svg+xml",woff2:"font/woff2"};
  return {sha,serve:async route=>{
    const u=new URL(route.request().url());
    if(u.origin+"/"!==origin || route.request().method()!=="GET")return route.abort();
    const pathname=path.resolve(root,"."+u.pathname+(u.pathname.endsWith("/")?"index.html":""));
    if(!pathname.startsWith(root+path.sep)||!fs.existsSync(pathname)||!fs.statSync(pathname).isFile())return route.abort();
    await route.fulfill({path:pathname,contentType:types[path.extname(pathname).slice(1)]||"application/octet-stream"});
  }};
}
(async()=>{const b=await chromium.launch({executablePath:process.env.DOT_CHROMIUM,args:['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{for(const size of [300,450]){
 const c=await b.newContext({viewport:{width:1560,height:960},serviceWorkers:'block'});try{
 await c.addInitScript(()=>{window.stopboot=true;localStorage.setItem('sandspiel-language','en');});
 const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));await p.route('**/*',artifact(pathTo,sha).serve);
 await p.goto(origin+'?size='+size);await p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
 a.equal(await p.locator('#ui').getAttribute('data-build-commit'),sha);
 await p.evaluate(()=>{UI.pause();const actual=u.weather_from_census.bind(u),counts=u.ecology_stats.bind(u);window.dotCounts=[];u.ecology_stats=(...a)=>{const t=performance.now(),r=counts(...a);dotCounts.push({at:t,ms:performance.now()-t,tick:u.simulation_ticks()});return r;};window.dotCensus=[];u.weather_from_census=(...a)=>{const t=performance.now(),r=actual(...a);dotCensus.push({at:t,ms:performance.now()-t,tick:u.simulation_ticks()});return r;};});
 const panel=p.locator('.ecology-menu');
 if(!(await panel.count()))await p.locator('[data-species=Data]').click();
 await panel.locator('[data-ecology-stat=water]').waitFor();
 await p.waitForTimeout(950);
 const t0=await p.evaluate(()=>{dotCensus.length=0;dotCounts.length=0;return u.simulation_ticks();});
 await p.waitForTimeout(2600);
 const {idle,countCalls}=await p.evaluate(()=>({idle:dotCensus.slice(),countCalls:dotCounts.slice()}));
 if(candidate){a.equal(idle.length,0,JSON.stringify(idle));a.equal(countCalls.length,0,JSON.stringify(countCalls));}else{a.ok(idle.length>=3,JSON.stringify(idle));a.equal(countCalls.length,idle.length);}
 a.equal(await p.evaluate(()=>u.simulation_ticks()),t0);
 const water=panel.locator('[data-ecology-stat=water]'),before=Number(await water.textContent());
 if(!(await p.locator('[data-species=Water]').count()))await panel.locator('.ecology-back').click();
 await p.locator('[data-species=Water]').click();
 const board=p.locator('#sand-canvas'),r=await board.boundingBox();await p.mouse.click(r.x+r.width*.25,r.y+r.height*.28);
 if(!(await panel.count()))await p.locator('[data-species=Data]').click();
 await p.waitForFunction(n=>Number(document.querySelector('.ecology-menu [data-ecology-stat=water]')?.textContent)>n,before);
 a.equal(await p.evaluate(()=>u.simulation_ticks()),t0);
 const after=Number(await water.textContent());
 await p.locator('#ui button[aria-label="Undo"]').click();
 await p.waitForFunction(n=>Number(document.querySelector('.ecology-menu [data-ecology-stat=water]')?.textContent)===n,before);
 await panel.locator('.ecology-step').click();
 await p.waitForFunction(n=>u.simulation_ticks()===n+1&&Number(document.querySelector('[data-ecology-clock]')?.dataset.ecologyClock)===n+1,t0);
 const o=await p.evaluate(()=>dotCensus.slice());a.ok(o.length>idle.length);
 const graph=panel.locator('.ecology-chart polyline').first();
 const points=x=>x?.trim().split(/ +/).length??0;
 await p.evaluate(()=>{for(let j=0;j<130;j++)u.tick();});
 await p.waitForFunction(()=>[...document.querySelectorAll('.ecology-chart polyline')].every(e=>e.getAttribute('points').trim().split(/ +/).length>=2));
 p.once('dialog',d=>d.accept());
 await panel.getByRole('button',{name:'Clear graph',exact:true}).click();
 await p.waitForFunction(()=>document.querySelector('.ecology-chart polyline')?.getAttribute('points').trim().split(/ +/).length===1);
 a.equal(points(await graph.getAttribute('points')),1);
 const unchanged=await p.evaluate(()=>u.simulation_ticks());
 await p.locator('.language-toggle').click();
 await panel.getByRole('button',{name:'清除曲线',exact:true}).waitFor();
 a.equal(await p.evaluate(()=>u.simulation_ticks()),unchanged);
 a.equal(points(await graph.getAttribute('points')),1);
 a.deepEqual(errors,[]);
 console.log((candidate?'candidate':'baseline'),size,'idle panel scans=',idle.length,'idle ecology + weather WASM ms',countCalls.map((x,i)=>(x.ms+idle[i].ms).toFixed(2)).join(','),'same-step paint',before+'->'+after,'undo restores count; step and graph clear; locale stable');
 }finally{await c.close();}
}}finally{await b.close();}})().catch(e=>{console.error(e);process.exitCode=1;});
