"use strict";
const A=require("node:assert/strict");
module.exports=async function checkPaletteSearch(browser,base){
 for(const [tag,lang,size,viewport] of [
   ['desktop','en',300,{width:1320,height:850}],
   ['portrait','zh',450,{width:390,height:844}],
   ['landscape','en',450,{width:844,height:390}],
 ]){
  const c=await browser.newContext({viewport,hasTouch:tag!=='desktop',locale:lang==='zh'?'zh-CN':'en-US',serviceWorkers:'block'});
  try{
   await c.addInitScript(()=>window.stopboot=true);
   await c.route('**/*',r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
   const pg=await c.newPage(),errors=[];
   pg.on('pageerror',e=>errors.push(e.message));
   await pg.goto(base+'?size='+size+'&lang='+lang);
   await pg.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
   A.ok((await pg.locator('html').getAttribute('lang')).startsWith(lang));
   const toggle=pg.locator('.palette-search-toggle'),input=pg.locator('#palette-search');
   const visible=()=>pg.locator('.element-palette .element-button:not([data-species="Data"])').evaluateAll(els=>els.map(x=>x.dataset.species));
   const state=()=>pg.evaluate(()=>[UI.state.selectedElement,u.species_at(95,95),u.simulation_ticks(),u.undo_depth(),u.redo_depth()]);
   const boxes=()=>pg.evaluate(()=>{
     const c=document.querySelector('#world-view').getBoundingClientRect();
     const p=document.querySelector('.game-panel').getBoundingClientRect();
     return {canvas:[c.x,c.y,c.width,c.height],panel:[p.x,p.y,p.width,p.height],width:innerWidth,overflow:document.documentElement.scrollWidth>innerWidth+1};
   });
   await pg.locator('[data-species="Wall"]').click();
   await pg.evaluate(()=>{if(!UI.state.paused)UI.pause();});
   const board=await pg.locator('#sand-canvas').boundingBox();
   await pg.mouse.click(board.x+95.5*board.width/size,board.y+95.5*board.height/size);
   const original=await state(), all=await visible(),box0=await boxes();
   A.equal(original[1],await pg.evaluate(()=>species.Wall));A.ok(original[3]>0);
   A.ok(all.length>=25);A.ok(!box0.overflow);
   const frame=pg.locator(".palette-frame"), initialFrame=await frame.boundingBox();
   A.equal(await toggle.getAttribute('aria-expanded'),'false');
   await toggle.press('Enter');A.equal(await input.evaluate(e=>document.activeElement===e),true);
   A.equal(await toggle.getAttribute('aria-expanded'),'true');
   await input.fill(lang==='zh'?'树种':'TREE SEED');
   A.deepEqual(await visible(),['TreeSeed']);
   A.deepEqual(await state(),original);
   const current=await boxes(); A.deepEqual(current.canvas,box0.canvas);A.ok(!current.overflow);
   A.equal((await frame.boundingBox()).height,initialFrame.height);
   A.equal(await pg.locator(".palette-reserve button").count(),0);
   const overlap=(a,b)=>Math.min(a[0]+a[2],b[0]+b[2])-Math.max(a[0],b[0])>1&&Math.min(a[1]+a[3],b[1]+b[3])-Math.max(a[1],b[1])>1;
   A.equal(overlap(current.canvas,current.panel),false);
   for(const edge of [{isComposing:true,keyCode:13},{isComposing:false,keyCode:229}]){
     await input.dispatchEvent('keydown',{key:'Enter',code:'Enter',...edge});
     A.equal(await input.evaluate(e=>document.activeElement===e),true);A.deepEqual(await state(),original);
   }
   await input.press('Enter');
   A.equal(await input.count(),0);A.equal(await toggle.evaluate(e=>document.activeElement===e),true);
   const seed=await state();A.equal(seed[0],await pg.evaluate(()=>species.TreeSeed));A.deepEqual(seed.slice(1),original.slice(1));
   A.deepEqual(await visible(),all);
   A.equal(await pg.locator('[data-species="TreeSeed"]').getAttribute('aria-pressed'),'true');
   const seedLayout=await boxes();
   await toggle.press('Enter');await input.fill('no_match_xyz');A.deepEqual(await visible(),[]);
   A.match(await pg.locator('#palette-search-status').textContent(),lang==='zh'?/没有匹配/:/No matching/);
   A.deepEqual((await boxes()).canvas,seedLayout.canvas);
   await input.press('Escape');A.equal(await toggle.evaluate(e=>document.activeElement===e),true);
   await toggle.press('Enter');
   await input.fill(lang==='zh'?'ＦＵＮＧＵＳ':'真菌');A.deepEqual(await visible(),['Fungus']);
   await input.press('Escape');A.deepEqual(await state(),seed);A.deepEqual(await visible(),all);
   await toggle.press('Enter');
   await pg.keyboard.type('abc');await pg.keyboard.press('Control+z');
   A.deepEqual(await state(),seed);
   await input.press('Escape');await pg.keyboard.press('Control+z');
   const undone=await state();A.notEqual(undone[1],seed[1]);A.equal(undone[3],seed[3]-1);
   await pg.keyboard.press('Control+Shift+z');A.deepEqual(await state(),seed);
   A.deepEqual(errors,[]);
   console.log('PASS palette',tag,lang,'localized search, IME, keyboard, no canvas change, and old palette order');
  }finally{await c.close();}
 }
};
