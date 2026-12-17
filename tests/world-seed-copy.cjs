'use strict';
const assert=require('node:assert/strict');
module.exports=async(browser,base)=>{
  const seed='路径 Ab-水_0123456789'.repeat(4);
  for(const [lang,size,width,height] of [['en',300,1170,760],['zh',450,390,844],['en',450,640,270]]){
    const context=await browser.newContext({viewport:{width,height},permissions:['clipboard-read','clipboard-write']});
    try{
      await context.route('**/*',r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
      const p=await context.newPage();
      const ready=()=>p.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u);
      await p.goto(base+'?lang='+lang+'&size='+size);await ready();
      const old=new URL(p.url()).searchParams.get('world');
      const open=()=>p.locator('.world-manager-button').press('Enter');
      await open();assert.equal(await p.locator('.world-seed-copy').count(),0);
      await p.locator('.world-name').fill('Seed fixture');
      await p.locator('.world-new-size').selectOption(String(size));
      await p.locator('.world-terrain-options summary').click();
      await p.locator('.world-environment').selectOption('grassland');
      await p.locator('.world-terrain-seed').fill(seed);
      await Promise.all([p.waitForURL(url=>url.searchParams.get('world')!==old),p.locator('.world-create-button').click()]);
      await ready();const world=new URL(p.url()).searchParams.get('world');
      await open();
      const read=()=>p.locator('.world-terrain-info code').textContent();
      const status=()=>p.locator('.world-seed-status').textContent();
      assert.equal(await read(),seed);
      const copy=p.locator('.world-seed-copy');
      assert.equal(await copy.textContent(),lang==='zh'?'复制种子':'Copy seed');
      await copy.press('Enter');
      await p.waitForFunction(s=>document.querySelector('.world-seed-status')?.textContent===s,lang==='zh'?'已复制地图种子。':'Seed copied.');
      assert.equal(await p.evaluate(()=>navigator.clipboard.readText()),seed);
      assert.ok(await copy.evaluate(el=>el===document.activeElement));
      await p.evaluate(()=>Object.defineProperty(navigator.clipboard,'writeText',{configurable:true,value:()=>Promise.reject(new Error('denied'))}));
      await copy.click();
      await p.waitForFunction(s=>document.querySelector('.world-seed-status')?.textContent===s,lang==='zh'?'已选中地图种子，请手动复制。':'Seed selected. Copy it manually.');
      assert.equal(await p.evaluate(()=>window.getSelection().toString()),seed);
      assert.equal(new URL(p.url()).searchParams.get('world'),world);
      await p.reload();await ready();await open();assert.equal(await read(),seed);assert.equal(await status(),'');
      assert.equal(await p.locator('[data-world-id="'+old+'"]').count(),1);
      console.log('PASS exact generated seed clipboard and denial fallback',lang,size,width,height);
    }finally{await context.close();}
  }
};
