"use strict";
const assert=require("node:assert/strict");

// Authored in a genuine 1200x400 pixel coordinate space. Stock v297's
// resized viewport still uses that space unscaled, so the far pool vanishes.
const layout='<rect x="80" y="40" width="160" height="80" fill="black"/>'+
             '<rect x="960" y="160" width="160" height="80" fill="#004060"/>';
const fit='<svg xmlns="http://www.w3.org/2000/svg" width="1200px" height="400">'+layout+'</svg>';
const authored='<svg xmlns="http://www.w3.org/2000/svg" width="1200px" height="400" viewBox="900 0 300 300">'+layout+'</svg>';
const relative='<svg xmlns="http://www.w3.org/2000/svg" width="100%" height="100%">'+
              '<rect x="30" y="20" width="24" height="30" fill="#004060"/></svg>';
module.exports=async function testLegacyIntrinsicSVG(browser,url,{stock=false}={}){
  const origin=new URL(url).origin;
  for(const [size,language] of [[300,"en"],[450,"zh"]]){
    const context=await browser.newContext({viewport:{width:1200,height:800},locale:language,serviceWorkers:"block"});
    try{
      await context.route("**/*",r=>{
        const u=new URL(r.request().url());
        return u.origin===origin&&!u.pathname.startsWith("/save-api/")?r.continue():r.abort();
      });
      await context.addInitScript(()=>{window.stopboot=true;});
      const page=await context.newPage(), errors=[];
      page.on("pageerror",e=>errors.push(e.message));
      const ready=id=>page.waitForFunction(({n,id})=>window.UI?.state.worldStorage.ready&&window.u?.width()===n&&
        (!id||UI.state.worldStorage.current?.id===id),{n:size,id});
      const target=new URL(url);target.searchParams.set("lang",language);target.searchParams.set("size",size);
      await page.goto(target.href);await ready(null);
      const ids=()=>page.evaluate(()=>UI.state.worldStorage.list.map(w=>w.id).sort());
      const here=()=>page.evaluate(()=>({world:UI.state.worldStorage.current.id,rev:UI.state.worldStorage.current.revision,
        tick:u.simulation_ticks(),marker:u.species_at(12,16)}));
      await page.evaluate(()=>{
        if(!UI.state.paused)UI.pause();
        u.paint(12,16,1,species.Stone);
        u.restore_simulation_ticks(177);
      });
      await page.locator(".world-manager-button").click();
      const prior=(await here()).rev;
      await page.locator(".world-save").click();
      await page.waitForFunction(rev=>UI.state.worldStorage.current.revision>rev && UI.state.worldStorage.status==="saved",prior);
      await page.locator(".world-menu-heading button").click();
      const identity=await here();
      assert.equal(identity.tick,177);
      assert.equal(identity.marker,13);
      const read=(id,sites=[])=>page.evaluate(async({id,sites})=>{
        const db=await new Promise((resolve,reject)=>{
          const r=indexedDB.open("sandspiel-worlds");r.onsuccess=()=>resolve(r.result);r.onerror=()=>reject(r.error);
        });
        try{
          const {world,snapshot}=await new Promise((resolve,reject)=>{
            const tx=db.transaction(["worlds","snapshots"],"readonly");
            const a=tx.objectStore("worlds").get(id),b=tx.objectStore("snapshots").get(id);
            tx.oncomplete=()=>resolve({world:a.result,snapshot:b.result});
            tx.onabort=()=>reject(tx.error);
          });
          if(!(snapshot?.bytes instanceof Uint8Array))throw Error("Expected saved world");
          const digest=async bytes=>bytes==null?null:
            Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",bytes)),x=>x.toString(16).padStart(2,"0")).join("");
          const histogram=new Array(32).fill(0);
          for(let i=0;i<snapshot.bytes.length;i+=4)histogram[snapshot.bytes[i]]++;
          return {world,format:snapshot.format,cells:await digest(snapshot.bytes),heat:await digest(snapshot.heat),
            tick:snapshot.ticks??null,histogram,
            seen:sites.map(([x,y])=>snapshot.bytes[4*(x*world.size+y)])};
        }finally{db.close();}
      },{id,sites});
      const paste=async artwork=>{
        const dialog=page.waitForEvent("dialog");
        const dispatched=page.evaluate(art=>{
          const data=new DataTransfer();data.setData("text/plain",art);
          const p=new ClipboardEvent("paste",{clipboardData:data,cancelable:true,bubbles:true});
          document.body.dispatchEvent(p);return p.defaultPrevented;
        },artwork);
        const prompt=await dialog;assert.equal(prompt.type(),"confirm");await prompt.accept();
        assert.equal(await dispatched,true);
        await page.waitForFunction(()=>!UI.loadingSVG);
        await page.locator(".world-menu").waitFor();
      };
      const original=await read(identity.world);
      const inspect=async(art,points,expected)=>{
        const started=await ids();await paste(art);
        const done=await ids(),added=done.filter(x=>!started.includes(x));
        assert.equal(added.length,1);
        assert.deepEqual(done,[...started,added[0]].sort());
        assert.deepEqual(await here(),identity);
        assert.deepEqual(await read(identity.world),original);
        const result=await read(added[0],points);
        assert.equal(result.format,1);
        const nonempty=Object.fromEntries(result.histogram.map((n,k)=>[k,n]).filter(([k,n])=>k&&n));
        assert.deepEqual(nonempty,expected.area);
        assert.deepEqual(result.seen,expected.points);
        await page.locator(".world-menu-heading button").click();
        return {id:added[0],nonempty,points:result.seen};
      };
      const scale=size/1200, xMid=size/2;
      const locationPoints=[[size/10,2*size/5],[Math.round(size*0.85),xMid],[120,70]];
      const r=await inspect(fit,locationPoints,stock?{area:{1:12800},points:[0,0,1]}:
        {area:{1:12800*scale**2,3:12800*scale**2},points:[1,3,0]});
      const b=await inspect(authored,[[size/3,Math.round(size*0.6)],[10,10]],{
        area:{3:12800*(size/300)**2},points:[3,0]});
      const c=await inspect(relative,[[35,25],[size-10,20]],{area:{3:720},points:[3,0]});
      // Open separately saved result through the game to verify actual native grid,
      // not just that IDB accepted an inert SVG blob.
      await page.locator(".world-manager-button").click();
      const opened=page.waitForURL(u=>u.searchParams.get("world")===r.id);
      await page.locator('.world-open[data-world-id="'+r.id+'"]').click();
      await opened;await ready(r.id);
      assert.deepEqual(await page.evaluate(a=>a.map(([x,y])=>u.species_at(x,y)),locationPoints),r.points);
      assert.equal(await page.evaluate(()=>u.simulation_ticks()),0);
      const after=await read(identity.world);
      // Deliberate world switching may save the original normally, unlike import.
      assert.equal(after.cells,original.cells);
      assert.equal(after.heat,original.heat);
      assert.equal(after.tick,original.tick);
      assert.deepEqual(errors,[]);
      console.log("SVG_INTRINSIC_FIT_BROWSER "+JSON.stringify({stock,size,language,oldWorldUntouchedOnImport:true,
        nativeReopen:true,legacyAreas:r.nonempty,legacyPoints:r.points,authoredCrop:b.nonempty,relativeUnchanged:c.nonempty}));
    }finally{await context.close();}
  }
};
