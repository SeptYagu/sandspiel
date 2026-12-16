'use strict';
const assert=require("node:assert/strict");
module.exports=async function checkWorldDialogShortcuts(browser,base,{baseline=false}={}){
 for(const [size,lang,viewport] of [[300,"en",{width:1280,height:800}],[450,"zh",{width:390,height:844}]]){
  const c=await browser.newContext({locale:lang==="zh"?"zh-CN":"en-US",viewport,serviceWorkers:"block"});
  try{
   await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
   await c.addInitScript(()=>{window.stopboot=true;});
   const p=await c.newPage(),errors=[];p.on("pageerror",e=>errors.push(e.message));
   await p.goto(base+"?size="+size+"&lang="+lang);
   await p.waitForFunction(size=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===size,size);
   assert.equal(await p.locator("html").getAttribute("lang"),lang==="zh"?"zh-CN":"en");
   const cell=()=>p.evaluate(()=>u.species_at(120,80));
   const snapshot=()=>p.evaluate(()=>[u.species_at(120,80),u.simulation_ticks(),u.undo_depth(),u.redo_depth()]);
   const show=()=>p.locator(".world-manager-button").click();
   const close=()=>p.locator(".world-menu-heading button").click();
   const button=p.locator(".world-menu-heading button");
   await p.locator('[data-species="Wall"]').click();
   const box=await p.locator("#sand-canvas").boundingBox();
   assert.equal(await cell(),0);
   await p.mouse.click(box.x+120.5*box.width/size,box.y+80.5*box.height/size);
   const marked=await snapshot();
   assert.notEqual(marked[0],0);
   await show();await button.focus();await p.keyboard.press("Control+z");
   const afterModalUndo=await snapshot();
   if(baseline){
    assert.equal(afterModalUndo[0],0,"release unexpectedly isolated modal undo");
    await p.keyboard.press("Control+Shift+z");assert.deepEqual(await snapshot(),marked);
    console.log("REPRO",size,lang,"Ctrl+Z and Ctrl+Shift+Z change world behind dialog");
    continue;
   }
   assert.deepEqual(afterModalUndo,marked,"modal undo changed background");
   const name=p.locator(".world-name");
   await name.focus();
   await p.keyboard.type("Temporary name");
   assert.equal(await name.inputValue(),"Temporary name");
   await p.keyboard.press("Control+z");
   assert.equal(await name.inputValue(),"","native input undo was consumed");
   assert.deepEqual(await snapshot(),marked);
   await close();
   await p.keyboard.press("Control+z");
   const undone=await snapshot();assert.equal(undone[0],0);
   await show();await button.focus();
   for(const key of ["Control+Shift+z","Control+y","Meta+Shift+z","Meta+y"]){
    await p.keyboard.press(key);assert.deepEqual(await snapshot(),undone,"modal redo leaked: "+key);
   }
   await close();await p.keyboard.press("Control+Shift+z");assert.deepEqual(await snapshot(),marked);
   await show();
   const revision=await p.evaluate(()=>UI.state.worldStorage.current.revision);
   await p.locator(".world-save").click();
   await p.waitForFunction(rev=>UI.state.worldStorage.current.revision>rev,revision);
   await p.reload();
   await p.waitForFunction(size=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===size,size);
   assert.equal(await cell(),marked[0]);assert.deepEqual(errors,[]);
   console.log("PASS",size,lang,"dialog input undo, background isolation, normal edit undo/redo, save/reload");
  }finally{await c.close();}
 }
};
