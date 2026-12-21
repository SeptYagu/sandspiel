"use strict";
const a=require("node:assert/strict"), fs=require("node:fs/promises");
const start=9599;
function fixture(n){
  const cells=Buffer.alloc(n*n*4), heat=Buffer.alloc(n*n*2), birth=Buffer.alloc(n*n*2);
  for(let k=0;k<n*n;k++)heat.writeInt16LE(20,k*2);
  function set(x,y,s,e,reserve,temp=20,age=0){
    const k=x*n+y;
    cells.set([s,e,reserve,0],k*4);heat.writeInt16LE(temp,k*2);birth.writeUInt16LE(age,k*2);
  }
  for(const [y,role] of [[80,15],[155,24]]){
    for(let k=0;k<24;k++){
      const x=20+7*k;
      set(x,y,role,99,100,20,1);
      for(let s=-2;s<=2;s++)set(x+s,y+1,1,0,0);
    }
  }
  set(225,80,15,99,100,200,1);set(225,155,24,99,100,200,1);
  set(225,81,1,0,0);set(225,156,1,0,0);
  return {kind:"sandspiel-world-backup",version:1,name:"Animal events: real native action",
    snapshot:{format:5,size:n,ticks:start,cells:cells.toString("base64"),heat:heat.toString("base64"),
      birth:birth.toString("base64"),random:[73,1,0],history:[],
      animalBirths:[0,0,0,0,1,0,0]}};
}
module.exports=async function checkAnimalEventCsv(browser,base){
   const origin=new URL(base).origin;
   for(const [tag,lang,size,viewport] of [
     ["desktop","en",300,{width:1320,height:850}],
     ["portrait","zh",450,{width:390,height:844}],
     ["landscape","en",300,{width:667,height:375}],
   ]){
     const ctx=await browser.newContext({viewport,acceptDownloads:true,locale:lang==="zh"?"zh-CN":"en-US",
       hasTouch:tag!=="desktop",serviceWorkers:"block"});
     try{
       await ctx.route("**/*",r=>new URL(r.request().url()).origin===origin?r.continue():r.abort());
       await ctx.addInitScript(()=>{window.stopboot=true;});
       const p=await ctx.newPage(),errors=[];
       p.on("pageerror",e=>errors.push(e.message));
       const ready=()=>p.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
       const pause=()=>p.evaluate(()=>{if(!UI.state.paused)UI.pause();});
       await p.goto(base+"?size="+size+"&lang="+lang);await ready();await pause();
       const old=new URL(p.url()).searchParams.get("world");
       a.ok(old);
       await p.locator(".world-manager-button").click();
       await p.locator(".world-backup-file").setInputFiles({name:"animal-events-proof.sandspiel.json",
          mimeType:"application/json",buffer:Buffer.from(JSON.stringify(fixture(size)))});
       await p.waitForURL(url=>url.searchParams.get("world")&&url.searchParams.get("world")!==old);
       await ready();await pause();
       const state=()=>p.evaluate(()=>({tick:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),
         world:UI.state.worldStorage.current,counts:Array.from(u.ecology_stats()),
         births:Array.from(u.animal_birth_observation()),deaths:Array.from(u.animal_death_observation()),
         grass:Array.from(u.grass_seed_birth_observation()),
         random:Array.from(u.simulation_random_state()),weather:Array.from(u.weather_checkpoint())}));
       const before=await state();
       a.equal(before.tick,start);a.deepEqual(before.births,[0,0,0,0,1,0,0]);
       a.deepEqual(before.deaths,[start,1,0,0,0,0,0,0,0,0,0,0]);
       await p.evaluate(()=>{u.push_undo();u.tick();});
       const live=await state();a.equal(live.tick,9600);
       const [m,pred]=live.births.slice(-2);
       a.ok(m>0&&pred>0,"native mature actors must actually produce both types");
       a.equal(live.deaths[4],1);a.equal(live.deaths[9],1);
       a.equal(live.deaths.slice(2).reduce((u,v)=>u+v,0),2);
       const panel=p.locator(".ecology-births");
       const open=async()=>{
          if(!(await panel.isVisible()))await p.locator(".ecology-button").press("Enter");
          if(await panel.getAttribute("open")===null)await panel.locator("summary").press("Enter");
       };
       await open();
       const button=panel.locator(".ecology-animal-event-export");
       a.equal(await button.textContent(),lang==="zh"?"导出动物记录 CSV":"Export animal records CSV");
       const save=async t=>{
          const event=p.waitForEvent("download");await button.press("Enter");const result=await event;
          a.equal(result.suggestedFilename(),`sandspiel-animal-events-${t}.csv`);
          const path=await result.path();a.ok(path);
          const csv=await fs.readFile(path,"utf8");
          a.ok(csv.endsWith("\r\n"));
          const [header,...line]=csv.trimEnd().split("\r\n").map(x=>x.split(","));
          a.equal(header.length,21);a.ok(line.every(x=>x.length===header.length));
          return line.map(row=>Object.fromEntries(header.map((k,i)=>[k,row[i]])));
       };
       const [past,today]=await save(live.tick);
       a.deepEqual(await state(),live);
       a.equal(past.simulation_day,"1");a.equal(past.death_coverage,"not_observed");
       a.equal(past.mite_deaths_extreme_temperature,"");a.equal(past.predator_recorded_deaths_total,"");
       a.equal(past.mite_births,"0");a.equal(today.mite_births,String(m));a.equal(today.predator_births,String(pred));
       a.equal(today.birth_coverage,"partial");a.equal(today.death_coverage,"partial");
       a.equal(today.birth_observed_from_tick,"4800");a.equal(today.death_observed_from_tick,"9599");
       a.equal(today.death_observed_through_tick,"9600");
       a.equal(today.mite_deaths_extreme_temperature,"1");a.equal(today.predator_deaths_extreme_temperature,"1");
       a.equal(today.mite_recorded_deaths_total,"1");a.equal(today.predator_recorded_deaths_total,"1");
       a.ok(await p.evaluate(()=>document.documentElement.scrollWidth<=innerWidth+1));
       if(tag==="desktop"){
         await p.keyboard.press("Control+z");
         await p.waitForFunction(t=>u.simulation_ticks()===t,start);await open();
         const back=await state();
         a.deepEqual(back.births,before.births);a.deepEqual(back.deaths,before.deaths);
         const [,reset]=await save(start);a.deepEqual(await state(),back);
         a.equal(reset.mite_births,"0");a.equal(reset.predator_births,"0");
         a.equal(reset.mite_recorded_deaths_total,"0");a.equal(reset.predator_recorded_deaths_total,"0");
       }
       a.deepEqual(errors,[]);
       console.log("ANIMAL_EVENT_CSV_BROWSER "+JSON.stringify({tag,lang,size,tick:9600,miteBirths:m,predatorBirths:pred,
         miteHeatDeaths:1,predatorHeatDeaths:1,oldDeathBlank:true,observedBirthZero:true,restoreAfterUndo:tag==="desktop",
         actualLiveExportNoWrite:true,independentCoverage:true}));
     }finally{await ctx.close();}
   }
};
