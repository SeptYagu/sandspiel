"use strict";
const assert=require("node:assert/strict");
module.exports=async function checkStraightMaterial(browser,base){
  const origin=new URL(base).origin;
  for(const [tag,lang,size,viewport] of [
    ["desktop","en",300,{width:1320,height:800}],
    ["portrait","zh",450,{width:320,height:580}],
    ["landscape","en",300,{width:667,height:375}],
  ]){
    const touch=tag!=="desktop";
    const ctx=await browser.newContext({viewport,hasTouch:touch,isMobile:touch,deviceScaleFactor:touch?2:1,
      locale:lang==="zh"?"zh-CN":"en-US",serviceWorkers:"block"});
    try{
      await ctx.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
      await ctx.addInitScript(()=>{window.stopboot=true;});
      const p=await ctx.newPage(), errors=[];
      p.on("pageerror",e=>errors.push(e.message));
      const ready=()=>p.waitForFunction(s=>window.UI?.state?.worldStorage?.ready&&window.u?.width()===s,size);
      await p.goto(base+"?size="+size+"&lang="+lang);await ready();
      await p.evaluate(()=>{UI.pause();u.reset();u.paint(70,75,1,species.Plant);});
      const cdp=touch ? await ctx.newCDPSession(p) : null;
      const canvas=p.locator("#sand-canvas"),viewportBox=p.locator("#world-view");
      const guide=viewportBox.locator(".straight-stroke-preview");
      const coord=async(x,y,z=1)=>{
        const b=await viewportBox.boundingBox();assert.ok(b);
        return {x:b.x+b.width*(z*(x+.5)/size+(1-z)/2),y:b.y+b.height*(z*(y+.5)/size+(1-z)/2)};
      };
      const touchPoint=(p,i)=>({x:p.x,y:p.y,id:i,radiusX:3,radiusY:3,force:.5});
      const send=(type,points)=>cdp.send("Input.dispatchTouchEvent",{type,touchPoints:points});
      const down=async (x,y,z)=>{const at=await coord(x,y,z);
        if(touch)await send("touchStart",[touchPoint(at,1)]);
        else {await p.mouse.move(at.x,at.y);await p.mouse.down();}
      };
      const move=async (x,y,z)=>{const at=await coord(x,y,z);
        if(touch)await send("touchMove",[touchPoint(at,1)]);
        else await p.mouse.move(at.x,at.y);
      };
      const up=async()=>{if(touch)await send("touchEnd",[]);else await p.mouse.up();};
      const stats=()=>p.evaluate(()=>({
        count:Array.from(u.ecology_stats()),tick:u.simulation_ticks(),rng:Array.from(u.simulation_random_state()),
        bank:Array.from(u.shared_bed_checkpoint()),weather:Array.from(u.weather_checkpoint()),undo:u.undo_depth(),redo:u.redo_depth()
      }));
      const work=()=>p.evaluate(()=>({id:UI.state.worldStorage.current.id,revision:UI.state.worldStorage.current.revision}));
      const persist=async()=>{
        await p.locator(".world-manager-button").click();
        const revision=(await work()).revision;
        await p.locator(".world-save").click();
        await p.waitForFunction(r=>UI.state.worldStorage.current.revision>r,revision);
        await p.locator(".world-menu-heading button").click();
      };
      const mid=()=>p.evaluate(()=>[u.species_at(70,75),u.species_at(63,97),u.species_at(50,75),u.species_at(90,75)]);
      const select=name=>p.locator('.element-button[data-species="'+name+'"]').press("Enter");
      const line=p.locator(".line-button");
      if(touch){
        assert.equal(await p.evaluate(()=>matchMedia("(hover: hover) and (pointer: fine)").matches),false);
        assert.equal(await line.count(),0);
        await select("Wall");
        await p.locator(".sizes button").first().press("Enter");
        const old=await stats();
        await down(50,75);await move(63,97);
        assert.equal(await p.evaluate(()=>u.species_at(63,97)),1);
        assert.equal((await stats()).undo,old.undo+1);
        assert.equal(await guide.count(),0);
        await move(90,75);await up();
        assert.equal(await p.evaluate(()=>u.species_at(90,75)),1);
        await p.getByRole("button",{name:lang==="zh"?"撤销":"Undo",exact:true}).press("Enter");
        assert.deepEqual(await mid(),[11,0,0,0]);
        assert.deepEqual(errors,[]);
        console.log("STRAIGHT_MATERIAL_BROWSER "+JSON.stringify({tag,lang,size,
          straightAvailable:false,originalTouchFreehand:true,undoOriginalTouch:true}));
        continue;
      }
      assert.equal(await p.evaluate(()=>matchMedia("(hover: hover) and (pointer: fine)").matches),true);
      assert.equal(await line.textContent(),lang==="zh"?"直线":"Line");
      await select("Heat");assert.equal(await line.isEnabled(),false);
      await select("Wall");await p.locator(".sizes button").first().press("Enter");
      assert.equal(await line.getAttribute("aria-pressed"),"false");
      await line.press("Enter");assert.equal(await line.getAttribute("aria-pressed"),"true");
      await persist();
      const before=await stats(),w0=await work();
      await down(50,75);await move(63,97);await guide.waitFor({state:"visible"});
      assert.deepEqual(await stats(),before);assert.deepEqual(await work(),w0);
      await move(90,75);await guide.waitFor({state:"visible"});
      assert.deepEqual(await stats(),before);assert.deepEqual(await work(),w0);
      await up();await guide.waitFor({state:"hidden"});
      const painted=await stats();
      assert.equal(painted.undo,before.undo+1);
      assert.equal(painted.tick,before.tick);
      assert.deepEqual(await mid(),[11,0,1,1]);
      const cells=await p.evaluate(()=>{
        const w=[];
        for(let x=0;x<u.width();x++)for(let y=0;y<u.height();y++)if(u.species_at(x,y)===species.Wall)w.push([x,y]);
        return w;
      });
      assert.deepEqual(cells,Array.from({length:41},(_,i)=>[i+50,75]).filter(([x])=>x!==70));
      await down(50,75);await move(90,75);await up();
      assert.deepEqual(await stats(),painted);
      // Abort while the preview is visible. A second touch turns into the
      // existing pinch gesture instead of accidentally committing a stroke.
      await persist();
      const uncanceled=await stats(),w1=await work();
      await down(50,105);await move(90,105);await guide.waitFor({state:"visible"});
      await p.keyboard.press("Escape");await up();
      await guide.waitFor({state:"hidden"});
      assert.deepEqual(await stats(),uncanceled);assert.deepEqual(await work(),w1);
      const undo=p.getByRole("button",{name:lang==="zh"?"撤销":"Undo",exact:true});
      const redo=p.getByRole("button",{name:lang==="zh"?"重做":"Redo",exact:true});
      await undo.press("Enter");assert.deepEqual(await mid(),[11,0,0,0]);
      await redo.press("Enter");assert.deepEqual(await mid(),[11,0,1,1]);
      assert.deepEqual(await stats(),painted);
      const hybrid=await ctx.newCDPSession(p);
      const h0=await coord(25,122),h1=await coord(45,122);
      const hybridSend=(type,points)=>hybrid.send("Input.dispatchTouchEvent",{type,touchPoints:points});
      await hybridSend("touchStart",[touchPoint(h0,1)]);
      await hybridSend("touchMove",[touchPoint(h1,1)]);
      assert.equal(await p.evaluate(()=>u.species_at(45,122)),1);
      assert.equal(await guide.isVisible(),false);
      await hybridSend("touchEnd",[]);
      await p.getByRole("button",{name:"Undo",exact:true}).press("Enter");
      assert.equal(await p.evaluate(()=>u.species_at(45,122)),0);
      await select("Empty");
      await down(50,75);await move(90,75);await up();
      assert.deepEqual(await mid(),[0,0,0,0]);
      assert.equal((await stats()).undo,painted.undo+1);
      await undo.press("Enter");assert.deepEqual(await mid(),[11,0,1,1]);
      if(!touch){
        await p.locator(".pan-button").press("Enter");
        assert.equal(await line.count(),0);
        await p.getByRole("button",{name:"Zoom in",exact:true}).press("Enter");
        await p.locator(".pan-button").press("Enter");
        await select("Wall");
        const start=Math.floor(size/2)-10,end=start+20,y=Math.floor(size/2)+5;
        await down(start,y,2);await move(end,y,2);await up();
        assert.deepEqual(await p.evaluate(({start,end,y})=>[u.species_at(start,y),u.species_at(end,y),u.species_at(end,y+3)],{start,end,y}),[1,1,0]);
      }
      // Persist explicitly through the actual world menu, rather than an engine
      // fixture replay; reload must retain the stroke and restore freehand mode.
      const identity=(await work()).id;
      await persist();
      await p.reload();await ready();await p.evaluate(()=>UI.pause());
      assert.equal((await work()).id,identity);
      assert.deepEqual(await mid(),[11,0,1,1]);
      assert.equal(await line.getAttribute("aria-pressed"),"false");
      assert.ok(await canvas.isVisible());
      assert.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
      assert.deepEqual(errors,[]);
      console.log("STRAIGHT_MATERIAL_BROWSER "+JSON.stringify({tag,lang,size,wall:40,preservedPlant:true,
        beforeCommitNoWrite:true,cancelNoWrite:true,noOpNoUndo:true,oneUndoAndRedo:true,eraser:true,
        straightAvailable:true,hybridTouchStayedFreehand:true,mappedZoom:true,savedReload:true}));
    }finally{await ctx.close();}
  }
};
