"use strict";
const assert = require("node:assert/strict");

// The opposite sides of each red swatch match the original palette's fixed
// native IDs; nearby Violet, Water, Wall, Sand, white and alpha are controls.
const swatches = [
  ["#4b0008",6],["#4b0800",6],["#b40014",8],["#b41400",8],
  ["#ff6e7e",17],["#ff7e6e",17],["#ff0068",8],["#ff0072",15],
  ["#004060",3],["#000000",1],["#bbbbbb",2],["#ffffff",0],["#b40014",0,0.5],
];
const xAt = i => 10 + 20 * i, top = 43;
module.exports = async function checkSvgRedImport(browser, url) {
  const origin = new URL(url).origin;
  for (const [size, language] of [[300,"en"],[450,"zh"]]) {
    const context = await browser.newContext({viewport:{width:1200,height:800},locale:language,serviceWorkers:"block"});
    try {
      await context.route("**/*",route => {
        const u = new URL(route.request().url());
        return u.origin === origin && !u.pathname.startsWith("/save-api/")
          ? route.continue() : route.abort();
      });
      await context.addInitScript(() => { window.stopboot = true; });
      const page = await context.newPage(), errors = [];
      page.on("pageerror", e => errors.push(e.message));
      const entry = new URL(url);
      entry.searchParams.set("lang", language);
      entry.searchParams.set("size", size);
      const ready = id => page.waitForFunction(({ n, id }) =>
        window.UI?.state.worldStorage.ready && window.u?.width() === n &&
        (!id || window.UI.state.worldStorage.current?.id === id), { n: size, id });
      await page.goto(entry.href);
      await ready(null);
      const marker = () => page.evaluate(() => ({
        id:UI.state.worldStorage.current.id, revision:UI.state.worldStorage.current.revision,
        ticks:u.simulation_ticks(), species:u.species_at(19,16)
      }));
      const ids = () => page.evaluate(() => UI.state.worldStorage.list.map(w=>w.id).sort());
      const read = (id, sites=[]) => page.evaluate(async ({id, sites}) => {
        const db = await new Promise((resolve,reject) => {
          const req=indexedDB.open("sandspiel-worlds");
          req.onsuccess=()=>resolve(req.result);
          req.onerror=()=>reject(req.error);
        });
        try {
          const {meta,data} = await new Promise((resolve,reject)=>{
            const tx=db.transaction(["worlds","snapshots"],"readonly");
            const m=tx.objectStore("worlds").get(id), d=tx.objectStore("snapshots").get(id);
            tx.oncomplete=()=>resolve({meta:m.result,data:d.result});
            tx.onabort=()=>reject(tx.error);
          });
          if (!meta || !(data?.bytes instanceof Uint8Array)) throw Error("No committed world");
          const digest=async b=>!b?null:Array.from(new Uint8Array(await crypto.subtle.digest("SHA-256",b)),
            x=>x.toString(16).padStart(2,"0")).join("");
          const histogram=new Array(32).fill(0);
          for(let i=0;i<data.bytes.length;i+=4)histogram[data.bytes[i]]++;
          return {meta,format:data.format,ticks:data.ticks??null,bytes:data.bytes.length,
            cells:await digest(data.bytes),heat:await digest(data.heat),histogram,
            observations:sites.map(([x,y])=>data.bytes[4*(x*meta.size+y)])};
        } finally {db.close();}
      },{id,sites});
      const paste=async (svg,type,accepted)=>{
        const d=page.waitForEvent("dialog");
        const dispatched=page.evaluate(svg=>{
          const data=new DataTransfer();
          data.setData("text/plain",svg);
          const p=new ClipboardEvent("paste",{clipboardData:data,cancelable:true,bubbles:true});
          document.body.dispatchEvent(p);
          return p.defaultPrevented;
        },svg);
        const prompt=await d;
        assert.equal(prompt.type(),type);
        await (accepted?prompt.accept():prompt.dismiss());
        assert.equal(await dispatched,true);
        await page.waitForFunction(()=>!UI.loadingSVG);
      };
      await page.evaluate(()=>{
        if(!UI.state.paused)UI.pause();
        u.paint(19,16,1,species.Stone);
        u.restore_simulation_ticks(177);
      });
      await page.locator(".world-manager-button").click();
      const startRev=(await marker()).revision;
      await page.locator(".world-save").click();
      await page.waitForFunction(rev=>UI.state.worldStorage.current.revision>rev &&
        UI.state.worldStorage.status==="saved", startRev);
      await page.locator(".world-menu-heading button").click();
      const initial=await marker(), source=initial.id, original=await read(source), before=await ids();
      assert.equal(initial.ticks,177);
      assert.equal(initial.species,13);
      assert.equal(original.ticks,177);
      assert.equal(original.bytes,size*size*4);
      const svg='<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 '+size+' '+size+'">'+
        swatches.map(([color,,opacity=1],i)=>'<rect x="'+xAt(i)+'" y="'+top+
          '" width="16" height="14" fill="'+color+'" fill-opacity="'+opacity+'"/>').join("")+"</svg>";
      await paste('<svg xmlns="http://www.w3.org/2000/svg"><rect>',"alert",true);
      assert.deepEqual(await ids(),before,"malformed artwork wrote a new world");
      await paste(svg,"confirm",false);
      assert.deepEqual(await ids(),before,"cancelled artwork wrote a new world");
      assert.deepEqual(await read(source),original);
      assert.deepEqual(await marker(),initial);
      await paste(svg,"confirm",true);
      await page.locator(".world-menu").waitFor();
      const after=await ids(), art=after.find(id=>!before.includes(id));
      assert(art);
      assert.deepEqual(after,[...before,art].sort());
      assert.deepEqual(await read(source),original,"import overwrote the source world");
      assert.deepEqual(await marker(),initial,"import changed the live source world");
      const sites=[...swatches.map((_,i)=>[xAt(i)+7,top+5]),[2,2]];
      const expected=[...swatches.map((swatch)=>swatch[1]),0], actual=await read(art,sites);
      assert.deepEqual(actual.observations,expected,"saved artwork lost an expected color/material");
      const histogram=new Array(32).fill(0);histogram[0]=size*size;
      for(const id of expected)if(id){histogram[id]+=16*14;histogram[0]-=16*14;}
      assert.deepEqual(actual.histogram,histogram,"some artwork pixels are missing or unexpected");
      assert.equal(actual.meta.size,size);
      assert.equal(actual.meta.revision,1);
      assert.equal(actual.format,1);
      assert.equal(actual.ticks,null);
      const opened=page.waitForURL(u=>u.searchParams.get("world")===art);
      await page.locator('.world-open[data-world-id="'+art+'"]').click();
      await opened;
      await ready(art);
      assert.deepEqual(await page.evaluate(sites=>sites.map(([x,y])=>u.species_at(x,y)),sites),expected,
        "opened native world differs from the saved artwork");
      assert.equal((await marker()).ticks,0);
      // A user deliberately opening another world normally saves the source.
      // That is later than the import and must leave its persistent material
      // and clock intact; only revision/time bookkeeping may advance.
      const afterOpen=await read(source);
      assert.equal(afterOpen.meta.revision,original.meta.revision+1);
      assert.equal(afterOpen.meta.id,original.meta.id);
      assert.equal(afterOpen.ticks,original.ticks);
      assert.equal(afterOpen.cells,original.cells);
      assert.equal(afterOpen.heat,original.heat);
      assert.deepEqual(errors,[]);
      console.log("SVG_RED_IMPORT_BROWSER "+JSON.stringify({size,language,actualMaterialIds:actual.observations,
        materialAreas:Object.fromEntries(histogram.map((n,i)=>[i,n]).filter(([,n])=>n)),
        untouchedOriginal:true,cancelAndMalformedWroteNothing:true,openedInNative:true}));
    }finally{await context.close();}
  }
};
