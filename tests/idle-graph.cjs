'use strict';
const a=require('node:assert/strict'),path=require('node:path'),fs=require('node:fs'),{chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
const pathTo=process.env.DIST??'dist',sha=process.env.SHA??process.env.GITHUB_SHA;
a.ok(/^[0-9a-f]{40}$/.test(sha), 'Required exact source SHA');
const origin='https://sandspiel.yagu1.us.ci/', candidate=process.env.CANDIDATE==='1';
function artifact(dir, sha){
  const path=require("node:path");
  const root=path.resolve(dir);
  a.equal(fs.readFileSync(path.join(root,"build-commit.txt"),"utf8").trim(),sha);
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
try{for(const [size,w,h] of [[300,390,844],[450,932,430],[450,1280,800]]){
 const c=await b.newContext({viewport:{width:w,height:h},isMobile:w<1000,hasTouch:w<1000,serviceWorkers:'block'});try{
 await c.addInitScript(()=>{window.stopboot=true;localStorage.setItem('sandspiel-language','en');});
 const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));await p.route('**/*',artifact(pathTo,sha).serve);
 await p.goto(origin+'?size='+size);await p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
 a.equal(await p.locator('#ui').getAttribute('data-build-commit'),sha);
 const pos=await p.evaluate(()=>{const r=s=>document.querySelector(s).getBoundingClientRect();const canvas=r('#sand-canvas'),controls=r('#ui');return {square:Math.abs(canvas.width-canvas.height)<=2,vertical:canvas.bottom<=controls.top+2,horizontal:canvas.right<=controls.left+2 };});
 a.ok(pos.square && (h>w?pos.vertical:pos.horizontal),JSON.stringify(pos));
 await p.evaluate(()=>{UI.pause();const actual=u.weather_from_census.bind(u),counts=u.ecology_stats.bind(u);window.dotCounts=[];u.ecology_stats=(...a)=>{const t=performance.now(),r=counts(...a);dotCounts.push({at:t,ms:performance.now()-t,tick:u.simulation_ticks()});return r;};window.dotCensus=[];u.weather_from_census=(...a)=>{const t=performance.now(),r=actual(...a);dotCensus.push({at:t,ms:performance.now()-t,tick:u.simulation_ticks()});return r;};});
 const activate=el=>w<1000?el.tap():el.click();
 const paint=(x,y)=>w<1000?p.touchscreen.tap(x,y):p.mouse.click(x,y);
 const panel=p.locator('.ecology-menu');
 if(!(await panel.count()))await activate(p.locator('[data-species=Data]'));
 await panel.locator('[data-ecology-stat=water]').waitFor();
 await p.waitForTimeout(950);
 // One exact graph render per interval currently duplicates row work even
 // though no simulation step, edit or history replacement occurred.
 await p.evaluate(()=>{
  const original=Array.prototype.slice;
  window.graphPasses=0;
  Array.prototype.slice=function(start,end){
   if(start===1&&end===6&&this.length===8&&typeof this[0]==="number")
    window.graphPasses++;
   return original.apply(this,arguments);
  };
 });
 const t0=await p.evaluate(()=>u.simulation_ticks());
 await p.waitForTimeout(2600);
 const passes=await p.evaluate(()=>window.graphPasses);
 if(candidate)a.equal(passes,0,"paused UI should not rerender unchanged history");
 else a.ok(passes>=3,"v246 repeats graph work while paused: "+passes);
 const idle=[];
 a.equal(await p.evaluate(()=>u.simulation_ticks()),t0);
 const water=panel.locator('[data-ecology-stat=water]'),before=Number(await water.textContent());
 if(!(await p.locator('[data-species=Water]').count()))await activate(panel.locator('.ecology-back'));
 await activate(p.locator('[data-species=Water]'));
 const board=p.locator('#sand-canvas'),r=await board.boundingBox();await paint(r.x+r.width*.25,r.y+r.height*.28);
 if(!(await panel.count()))await activate(p.locator('[data-species=Data]'));
 await p.waitForFunction(n=>Number(document.querySelector('.ecology-menu [data-ecology-stat=water]')?.textContent)>n,before);
 a.equal(await p.evaluate(()=>u.simulation_ticks()),t0);
 const after=Number(await water.textContent());
 await activate(p.locator('#ui button[aria-label="Undo"]'));
 await p.waitForFunction(n=>Number(document.querySelector('.ecology-menu [data-ecology-stat=water]')?.textContent)===n,before);
 await activate(panel.locator('.ecology-step'));
 await p.waitForFunction(n=>u.simulation_ticks()===n+1&&Number(document.querySelector('[data-ecology-clock]')?.dataset.ecologyClock)===n+1,t0);
 const o=await p.evaluate(()=>dotCensus.slice());a.ok(o.length>idle.length);
 const chart=panel.locator('.ecology-chart');
 const graphMode=candidate?'markers':'legacy';
 const readGraph=el=>({
  markers:[...el.querySelectorAll('circle')].map(e=>[e.getAttribute('cx'), e.getAttribute('cy')]),
  lines:[...el.querySelectorAll('polyline')].map(e=>e.getAttribute('points').trim().split(/ +/).length),
  ticks:[...el.querySelectorAll('text[y="119"]')].map(e=>Number(e.textContent))
 });
 await p.evaluate(()=>{for(let j=0;j<130;j++)u.tick();});
 await p.waitForFunction(()=>{
  const lines=[...document.querySelectorAll('.ecology-chart polyline')];
  return lines.length===5 && lines.every(e=>e.getAttribute('points').trim().split(/ +/).length>=2);
 });
 p.once('dialog',d=>d.accept());
 await activate(panel.getByRole('button',{name:'Clear graph',exact:true}));
 await p.waitForFunction(mode=>{
  const chart=document.querySelector('.ecology-chart');
  if(!chart)return false;
  const lines=[...chart.querySelectorAll('polyline')];
  return mode==='markers'
   ? lines.length===0 && chart.querySelectorAll('circle').length===5
   : lines.length===5 && lines.every(e=>e.getAttribute('points').trim().split(/ +/).length===1);
 },graphMode);
 a.equal(await p.evaluate(n=>window.graphPasses>n,passes),true);
 const unchanged=await p.evaluate(()=>u.simulation_ticks());
 const one=await chart.evaluate(readGraph);
 if(candidate){
  a.deepEqual(one.lines,[]);
  a.deepEqual(one.ticks,[unchanged]);
  a.ok(one.markers.every(([x,y])=>x==='164'&&y!==null&&Number.isFinite(Number(y))));
 }else{
  a.deepEqual(one.lines,[1,1,1,1,1]);
  a.deepEqual(one.ticks,[unchanged,unchanged]);
 }
 await activate(p.locator('.language-toggle'));
 await panel.getByRole('button',{name:'清除曲线',exact:true}).waitFor();
 a.equal(await p.evaluate(()=>u.simulation_ticks()),unchanged);
 a.deepEqual(await chart.evaluate(readGraph),one);
 a.deepEqual(errors,[]);
 console.log((candidate?'candidate':'baseline'),size,w+'x'+h,'idle graph row passes=',passes,'same-step paint',before+'->'+after,'undo restores count; step and graph clear; locale stable');
 }finally{await c.close();}
}}finally{await b.close();}})().catch(e=>{console.error(e);process.exitCode=1;});
