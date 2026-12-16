'use strict';
const a=require('node:assert/strict'),path=require('node:path'),fs=require('node:fs');
const {chromium}=require(process.env.PLAYWRIGHT_MODULE||'playwright');
const root=path.resolve(process.argv[2]),origin='https://sandspiel.yagu1.us.ci/';
const sha=process.env.SAND_EXPECTED_SHA || '46af4acbc57b4aa86c6b70a82e15fb527edc22e5';
a.equal(fs.readFileSync(path.join(root,'build-commit.txt'),'utf8').trim(),sha);
const types={'.html':'text/html; charset=utf-8','.js':'text/javascript','.css':'text/css','.wasm':'application/wasm','.svg':'image/svg+xml','.png':'image/png'};
async function routeExact(r){const u=new URL(r.request().url());if(u.origin+'/'!==origin||r.request().method()!=='GET')return r.abort();
 const f=path.resolve(root,'.'+u.pathname+(u.pathname.endsWith('/')?'index.html':''));
 if(!f.startsWith(root+path.sep)||!fs.existsSync(f)||!fs.statSync(f).isFile())return r.abort();
 return r.fulfill({path:f,contentType:types[path.extname(f)]||'application/octet-stream'});
}
async function run(b,n){
 const c=await b.newContext({locale:'en-US',viewport:{width:1280,height:800},serviceWorkers:'block'});
 const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(String(e)));
 try{
  await c.route('**/*',routeExact);
  await c.addInitScript(()=>{localStorage.setItem('sandspiel-language','en');window.stopboot=true;});
  const ready=()=>p.waitForFunction(n=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===n,n);
  await p.goto(origin+'?size='+n);await ready();
  await p.evaluate(()=>{UI.pause();u.reset();u.flush_undos();u.restore_simulation_ticks(9560);});
  const cells=Array.from({length:53},(_,i)=>[25+(i%11)*22,33+Math.floor(i/11)*27]);
  const box=await p.locator('#sand-canvas').boundingBox();
  const paint=async([x,y])=>p.mouse.click(box.x+(x+.5)/n*box.width,box.y+(y+.5)/n*box.height);
  await p.locator('[data-species="Wall"]').click();
  const snap=()=>p.evaluate(c=>[u.simulation_ticks(),c.map(([x,y])=>u.species_at(x,y)),u.simulation_random_state(),u.weather_checkpoint()],cells);
  const undo=p.getByRole('button',{name:'Undo',exact:true}),redo=p.getByRole('button',{name:'Redo',exact:true});
  const step=p.locator('#ecology-dock .ecology-step');
  const states=[await snap()];
  let maxBytes=0;
  for(let i=0;i<52;i++){
   await paint(cells[i]);
   const prior=9560+i;
   await step.click();await p.waitForFunction(x=>u.simulation_ticks()===x+1,prior,{polling:20});
   const s=await snap();a.notEqual(s[1][i],0);a.equal(s[1][i+1],0);
   states.push(s);
   maxBytes=Math.max(maxBytes,await p.evaluate(()=>u.undo_history_bytes()));
  }
  a.equal(await p.evaluate(()=>u.undo_depth()),50);a(maxBytes<=16*1024*1024);
  for(let i=51;i>=2;i--){await undo.click();a.deepEqual(await snap(),states[i],`${n} undo ${i}`);}
  a.equal(await p.evaluate(()=>u.undo_depth()),0);
  if(process.env.SAND_BASELINE==='1'){await undo.click();}
  else{await p.waitForFunction(()=>document.querySelector('button[aria-label="Undo"]').disabled);await p.keyboard.press('Control+z');}
  a.deepEqual(await snap(),states[2],'empty undo did not no-op');
  for(let i=3;i<=52;i++){await redo.click();a.deepEqual(await snap(),states[i],`${n} redo ${i}`);}
  a(await redo.isDisabled());
  await undo.click();a.deepEqual(await snap(),states[51]);
  await paint(cells[52]);
  const fork=await snap();a.equal(fork[1][51],0);a.notEqual(fork[1][52],0);a(await redo.isDisabled());
  const before=await p.evaluate(()=>UI.state.worldStorage.current.revision);
  await p.locator('.world-manager-button').click();await p.locator('.world-save').click();
  await p.waitForFunction(before=>UI.state.worldStorage.current.revision>before,before);
  await p.reload();await ready();
  a.deepEqual(await snap(),fork);a(await redo.isDisabled());
  const freshDepth=await p.evaluate(()=>u.undo_depth());
  await step.click();await p.waitForFunction(t=>u.simulation_ticks()===t+1,fork[0],{polling:25});
  if(process.env.SAND_BASELINE==='1')await undo.click();
  else{a(await undo.isDisabled());await p.keyboard.press('Control+z');}
  const afterUndo=await snap();const phantom=afterUndo[0]===fork[0];
  if(process.env.SAND_BASELINE==='1'){a.equal(freshDepth,1);a(phantom);a(!(await redo.isDisabled()));}
  else{a.equal(freshDepth,0);a.equal(afterUndo[0],fork[0]+1);a(await redo.isDisabled());}
  a.deepEqual(errors,[]);
  return {n,sha,edits:52,undo:50,redo:50,crossedMidnight:true,forkAndReload:true,maxUndoBytes:maxBytes,freshDepth,phantomAfterReopenedStep:phantom};
 }finally{await c.close();}
}
(async()=>{const b=await chromium.launch({executablePath:process.env.CHROMIUM_PATH,args:['--no-sandbox','--disable-dev-shm-usage','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{for(const n of [300,450])console.log(JSON.stringify(await run(b,n)));}finally{await b.close();}})().catch(e=>{console.error(e);process.exitCode=1;});
