"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs/promises");
module.exports=async function sharedBedSaves(browser,url){
  const context=await browser.newContext({locale:"en-US",viewport:{width:390,height:844},serviceWorkers:"block"});
  try{
    const page=await context.newPage();let writes=0;
    await context.route("**/save-api/**",r=>{
      if(!["GET","HEAD"].includes(r.request().method()))writes++;
      const path=new URL(r.request().url()).pathname;
      return r.fulfill({json:path.endsWith("/session")?{authenticated:true,checkpoint:2}:{worlds:[]}});
    });
    await context.addInitScript(()=>{window.stopboot=true;});
    const target=new URL(url);target.searchParams.set("size","300");target.searchParams.set("lang","en");
    const ready=()=>page.waitForFunction(()=>window.UI?.state.worldStorage.ready && window.u?.width()===300);
    const read=()=>page.evaluate(()=>Array.from(u.shared_bed_checkpoint()));
    const bank=[22*300+44,19+(87<<8)+(0xa3<<16),65536+200];
    const open=()=>page.locator(".world-manager-button").click();
    await page.goto(target.href);await ready();await page.evaluate(()=>UI.pause());
    assert.equal(await page.evaluate(words=>u.restore_shared_bed_checkpoint(Uint32Array.from(words)),bank),true);
    await open();await page.locator(".world-save").click();
    await page.waitForFunction(()=>UI.state.worldStorage.current.format===6);
    await page.reload();await ready();assert.deepEqual(await read(),bank);
    const journal=await page.evaluate(()=>{
      const was=window.paused;window.paused=false;
      try{dispatchEvent(new Event("pagehide"));return JSON.parse(localStorage.getItem("sandspiel-recovery:"+UI.state.worldStorage.current.id));}
      finally{window.paused=was;}
    });
    assert.equal(journal.format,6);assert.deepEqual(journal.sharedBed,bank);
    await page.reload();await ready();assert.deepEqual(await read(),bank);
    await open();
    const download=page.waitForEvent("download");await page.locator(".world-backup-export").click();
    const item=JSON.parse(await fs.readFile(await (await download).path(),"utf8"));
    assert.equal(item.snapshot.format,6);assert.deepEqual(item.snapshot.sharedBed,bank);
    const original=await page.evaluate(()=>UI.state.worldStorage.current.id);
    const input=page.locator(".world-backup-file"),upload=obj=>input.setInputFiles({name:"test.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(obj))});
    await upload({...item,snapshot:{...item.snapshot,sharedBed:bank.concat(bank)}});
    await page.locator(".world-error").waitFor();assert.deepEqual(await read(),bank);
    assert.equal(await page.evaluate(()=>UI.state.worldStorage.current.id),original);
    await upload(item);
    await page.waitForURL(u=>u.searchParams.get("world")&&u.searchParams.get("world")!==original);
    await ready();assert.deepEqual(await read(),bank);
    await open();await page.getByRole("button",{name:"Upload current world",exact:true}).click();
    await page.getByText("Cloud sync cannot preserve seeds sharing a bed. Export a local backup instead.",{exact:true}).waitFor();
    assert.equal(writes,0);assert.deepEqual(await read(),bank);
    console.log("Shared-bed records survived IndexedDB, close journal, backup and new-world import; malformed backup and unsupported cloud upload changed no save.");
  }finally{await context.close();}
};
