const assert=require("node:assert/strict");

module.exports=async(browser,url)=>{
  const page=await browser.newPage({hasTouch:true,locale:"en-US",viewport:{width:1280,height:800}});
  const kind=page.getByRole("combobox",{name:"Stroke shape"});
  const undo=page.getByRole("button",{name:"Undo",exact:true});
  const redo=page.getByRole("button",{name:"Redo",exact:true});
  const canvas=page.locator("#sand-canvas");
  const cells=points=>page.evaluate(p=>p.map(([x,y])=>u.species_at(x,y)),points);
  const depth=()=>page.evaluate(()=>u.undo_depth());
  const screen=async(x,y)=>{
    const b=await canvas.boundingBox();
    return [b.x+(x+.5)/300*b.width,b.y+(y+.5)/300*b.height];
  };
  const drag=async(a,b)=>{
    await page.mouse.move(...await screen(...a));
    await page.mouse.down();
    await page.mouse.move(...await screen(...b),{steps:4});
  };
  try{
    await page.addInitScript(()=>localStorage.setItem("sandspiel-language","en"));
    await page.goto(url+"?size=300");
    await page.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u?.width()===300);
    await page.evaluate(()=>{UI.pause();window.stopboot=true;u.reset();u.flush_undos();});
    await page.locator('[data-species="Wall"]').click();
    await kind.selectOption("line");
    const points=[[40,70],[70,70],[99,70],[70,71]];
    assert.deepEqual(await cells(points),[0,0,0,0]);
    await drag([40,70],[99,70]);
    assert(await page.locator(".stroke-preview path[d]").count());
    assert.deepEqual(await cells(points),[0,0,0,0],"preview edited the world");
    assert.equal(await depth(),0);
    await page.mouse.up();
    const wall=(await cells(points))[0];
    assert.notEqual(wall,0);
    assert.deepEqual(await cells(points),[wall,wall,wall,0]);
    assert.equal(await depth(),1);
    await undo.click();
    assert.deepEqual(await cells(points),[0,0,0,0]);
    await redo.click();
    assert.deepEqual(await cells(points),[wall,wall,wall,0]);
    await drag([99,70],[40,70]);
    await page.mouse.up();
    assert.equal(await depth(),1,"drawing over existing material created history");

    await kind.selectOption("rectangle");
    const box=[[118,144],[163,144],[163,167],[118,167],[119,145],[140,150],[164,167]];
    await drag([163,167],[118,144]);
    await page.mouse.up();
    assert.deepEqual(await cells(box),[wall,wall,wall,wall,0,0,0]);
    assert.equal(await depth(),2);
    await undo.click();
    assert.equal(await depth(),1);
    await canvas.evaluate(e=>e.addEventListener("pointerdown",ev=>{e.lastShapePointer=ev.pointerId;},{once:true}));
    await drag([110,180],[153,205]);
    await canvas.evaluate(e=>e.dispatchEvent(new PointerEvent("pointercancel",{pointerId:e.lastShapePointer,pointerType:"mouse"})));
    await page.mouse.up();
    assert.equal(await depth(),1,"canceled gesture created history");
    assert(await redo.isEnabled(),"canceled gesture cleared redo");
    await redo.click();
    assert.deepEqual(await cells(box),[wall,wall,wall,wall,0,0,0]);
    await page.setViewportSize({width:390,height:844});
    await kind.selectOption("line");
    await canvas.scrollIntoViewIfNeeded();
    const cdp=await page.context().newCDPSession(page);
    const touch=async(type,...entries)=>{
      const touchPoints=[];
      for(const [id,gx,gy] of entries){
        const [x,y]=await screen(gx,gy);
        touchPoints.push({id,x,y});
      }
      await cdp.send("Input.dispatchTouchEvent",{type,touchPoints});
    };
    const preview=page.locator(".stroke-preview path[d]");
    await touch("touchStart",[1,95,115]);
    await touch("touchMove",[1,130,115]);
    await preview.waitFor({state:"attached"});
    assert.deepEqual(await cells([[95,115],[130,115]]),[0,0]);
    await touch("touchStart",[1,130,115],[2,180,159]);
    await preview.waitFor({state:"detached"});
    await touch("touchEnd");
    assert.equal(await depth(),2,"second finger did not cancel the edit transaction");
    assert.deepEqual(await cells([[95,115],[130,115]]),[0,0]);

    await page.evaluate(()=>UI.camera.zoom(2,{x:.5,y:.5}));
    await touch("touchStart",[3,115,120]);
    await touch("touchMove",[3,150,120]);
    await preview.waitFor({state:"attached"});
    assert.deepEqual(await cells([[115,120],[130,120],[150,120],[130,121]]),[0,0,0,0]);
    await touch("touchEnd");
    await preview.waitFor({state:"detached"});
    assert.equal(await depth(),3,"zoomed touch should make one edit transaction");
    assert.deepEqual(await cells([[115,120],[130,120],[150,120],[130,121]]),[wall,wall,wall,0]);
    await cdp.detach();
    await page.locator(".language-toggle").click();
    assert(await page.getByRole("combobox",{name:"笔画形状"}).isVisible());
    console.log("Shape preview, one-step commit, bounded cells, no-op, canceled pinch and zoomed touch passed");
  }finally{await page.close();}
};
