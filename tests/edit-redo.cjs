const assert=require("node:assert/strict");

module.exports=async(browser,url)=>{
  const page=await browser.newPage({locale:"en-US",viewport:{width:1280,height:800}});
  const undo=page.getByRole("button",{name:"Undo",exact:true});
  const redo=page.getByRole("button",{name:"Redo",exact:true});
  const clickCell=async(x,y)=>{
    const box=await page.locator("#sand-canvas").boundingBox();
    await page.mouse.click(box.x+(x+.5)/300*box.width,box.y+(y+.5)/300*box.height);
  };
  const state=()=>page.evaluate(()=>[u.simulation_ticks(),u.species_at(120,80),u.species_at(200,200),
    ...u.simulation_random_state(),...u.weather_checkpoint()]);
  try{
    await page.addInitScript(()=>localStorage.setItem("sandspiel-language","en"));
    await page.goto(url+"?size=300");
    await page.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u?.width()===300);
    await page.evaluate(()=>{UI.pause();window.stopboot=true;u.reset();u.flush_undos();u.restore_simulation_ticks(9599);});
    assert(await redo.isDisabled());
    const before=await state();
    await clickCell(120,80);
    const painted=await state();
    assert.equal(painted[0],9599);
    assert.notEqual(painted[1],before[1],"painting did not hit the expected cell");
    await page.locator("#ecology-dock .ecology-step").click();
    await page.waitForFunction(()=>u.simulation_ticks()===9600);
    const later=await state();
    page.once("dialog",d=>d.accept());
    await page.locator(".clear-canvas").click();
    const cleared=await state();
    assert.notEqual(cleared[1],later[1]);
    assert.equal(cleared[0],9600);
    await undo.click();
    assert.deepEqual(await state(),later);
    await undo.click();
    assert.deepEqual(await state(),before);
    await page.keyboard.press("Control+Shift+z");
    assert.deepEqual(await state(),later);
    await redo.click();
    assert.deepEqual(await state(),cleared);
    assert(await redo.isDisabled());
    await undo.click();
    await page.evaluate(()=>{
      const input=document.createElement("input");
      input.id="edit-redo-input";
      document.body.append(input);
      input.focus();
    });
    await page.keyboard.press("Control+y");
    assert.deepEqual(await state(),later);
    await page.locator("#edit-redo-input").evaluate(e=>e.remove());
    await clickCell(200,200);
    assert(await redo.isDisabled(),"new edit did not invalidate future");
    const forked=await state();
    await page.keyboard.press("Control+y");
    assert.deepEqual(await state(),forked);
    await undo.click();
    await redo.click();
    assert.deepEqual(await state(),forked);
    const revision=await page.evaluate(()=>UI.state.worldStorage.current.revision);
    await page.locator(".world-manager-button").click();
    await page.locator(".world-save").click();
    await page.waitForFunction(old=>UI.state.worldStorage.current.revision>old,revision);
    await page.reload();
    await page.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u?.width()===300);
    assert.deepEqual(await state(),forked,"saved world did not keep the redone edit");
    assert(await redo.isDisabled(),"a fresh page must not inherit transient edit history");
    await page.locator(".language-toggle").click();
    assert(await page.getByRole("button",{name:"重做",exact:true}).isDisabled());
    for(const [width,height] of [[320,700],[390,844],[844,390]]){
      await page.setViewportSize({width,height});
      const noOverflow=await page.locator(".brush-controls").evaluate(e=>e.scrollWidth<=e.clientWidth+1);
      assert(noOverflow,`redo button overflowed the ${width}×${height} toolbar`);
    }
    console.log("Undo/redo through midnight, clear, keyboard/toolbar, branching, language and compact layout passed");
  }finally{await page.close();}
};
