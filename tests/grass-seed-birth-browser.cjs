const a=require("node:assert/strict"),fs=require("node:fs/promises");
const start=9215;
const founderColumn=96;
const sideColumns=Array.from({length:66},(_,i)=>4+i*4).filter(x=>x!==founderColumn);
function fixture(n){
  const cell=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  function set(x,y,s,e,m,b=0){
    const i=x*n+y;
    cell.set([s,e,m,0],i*4);
    birth.writeUInt16LE(b,i*2);
  }
  // At the real terminal cadence and known birth age: one stem with an
  // actual rooted mother, 65 independent paid branches, two placed controls.
  set(founderColumn,20,11,40,2,1);
  set(founderColumn,21,11,50,2,1);
  set(founderColumn,22,22,4,2);
  set(founderColumn,23,1,0,0);
  for(const x of sideColumns){
    set(x,21,11,100,50,1);
    set(x,22,22,4,2);
    set(x,23,1,0,0);
  }
  set(n-10,21,19,30,0,3);
  set(n-10,22,22,0,1);
  set(n-5,21,25,30,0,3);
  set(n-5,22,22,0,1);
  set(n-10,23,1,0,0);
  set(n-5,23,1,0,0);
  return {kind:"sandspiel-world-backup",version:1,name:"Grass birth fixture",snapshot:{
    format:5,size:n,ticks:start,cells:cell.toString("base64"),heat:heat.toString("base64"),
    birth:birth.toString("base64"),history:[],random:[73,1,0]}};
}
function isolatedGerminationFixture(n) {
  const cells=Buffer.alloc(n*n*4),heat=Buffer.alloc(n*n*2),birth=Buffer.alloc(n*n*2);
  for(let i=0;i<n*n;i++)heat.writeInt16LE(20,2*i);
  for(let k=0;k<16;k++){
    const x=4+4*k, i=x*n+21;
    // Stable small wells prevent heat exposure, sideways moisture leakage
    // and seed/soil movement. The stock rules allow real dark germination.
    for(let y=20;y<=23;y++){
      cells.set([1,0,0,0],4*((x-1)*n+y));
      cells.set([1,0,0,0],4*((x+1)*n+y));
    }
    cells.set([1,0,0,0],4*(i-1));
    cells.set([19,30,0x11,0],4*i);
    cells.set([22,4,4,0],4*(i+1));
    cells.set([1,0,0,0],4*(i+2));
    birth.writeUInt16LE(1,2*i);
  }
  return {kind:"sandspiel-world-backup",version:1,name:"Isolated planted seeds, no parents",
     snapshot:{format:5,size:n,ticks:0,cells:cells.toString("base64"),heat:heat.toString("base64"),
        birth:birth.toString("base64"),history:[],random:[73,1,0]}};
}
module.exports=async function grassSeedBirthBrowser(browser,base){
  for(const [tag,lang,n,viewport] of [
    ["desktop","en",300,{width:1320,height:850}],
    ["portrait","zh",450,{width:390,height:844}],
    ["landscape","en",300,{width:667,height:375}],
  ]){
    const c=await browser.newContext({viewport,hasTouch:tag!=="desktop",locale:lang==="zh"?"zh-CN":"en-US",acceptDownloads:true,serviceWorkers:"block"});
    try{
      await c.addInitScript(()=>{window.stopboot=true;});
      await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
      const p=await c.newPage(),errors=[];
      p.on("pageerror",e=>errors.push(e.message));
      const ready=()=>p.waitForFunction(()=>window.UI?.state?.worldStorage?.ready&&window.u);
      const pause=()=>p.evaluate(()=>{if(!UI.state.paused)UI.pause();});
      const world=()=>p.evaluate(()=>UI.state.worldStorage.current.id);
      const meta=()=>p.evaluate(()=>{const m=UI.state.worldStorage.current;return [m.id,m.revision,m.format];});
      const mark=()=>p.evaluate(()=>Array.from(u.grass_seed_birth_observation()));
      const getDialog=async()=>{if(!(await p.locator(".world-backup-file").count()))await p.locator(".world-manager-button").click();};
      const load=async(obj)=>{
        await getDialog();
        const old=await world();
        await p.locator(".world-backup-file").setInputFiles({name:"fixture.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(obj))});
        await p.waitForURL(url=>url.searchParams.get("world")&&url.searchParams.get("world")!==old);
        await ready();await pause();
      };
      await p.goto(base+"?size="+n+"&lang="+lang);await ready();await pause();
      await load(fixture(n)); // actual prior-format backup; no new history field
      a.deepEqual(await mark(),[start,1,0,0]);
      const proof=await p.evaluate(({cols,fc})=>{
        const point=()=>({tick:u.simulation_ticks(),repro:Array.from(u.grass_seed_birth_observation()),germ:Array.from(u.grass_germination_observation()),
          ecosystem:Array.from(u.ecology_stats()),random:Array.from(u.simulation_random_state()),heat:Array.from(u.weather_checkpoint()),
          undone:u.undo_depth(),redone:u.redo_depth()});
        const inField=()=>Object.fromEntries([[fc,[u.species_at(fc,20),u.species_at(fc,21)]],
          ...cols.map(x=>[x,[u.species_at(x,20),u.species_at(x,21)]])]);
        const before=point();u.push_undo();u.tick();
        const after=point(),field=inField(),placed=u.species_at(u.width()-10,21),placedTree=u.species_at(u.width()-5,21);
        const back=u.undo_edit_checkpoint(),rolledBack=point();
        const forward=u.redo_edit_checkpoint(),rolledForward=point();
        return {before,after,field,placed,placedTree,back,forward,rolledBack,rolledForward};
      },{cols:sideColumns,fc:founderColumn});
      a.deepEqual(proof.field[founderColumn],[19,11]);
      a.equal(proof.placed,19);a.equal(proof.placedTree,25);
      const actual=sideColumns.filter(x=>proof.field[x][0]===19).length;
      const clones=sideColumns.filter(x=>proof.field[x][0]===11).length;
      a.ok(actual>0&&clones>0);
      const receipt=[start,1,1,actual];
      a.deepEqual(proof.after.repro,receipt);
      a.equal(proof.after.tick,start+1);
      a.deepEqual(proof.after.germ,proof.before.germ);
      a.equal(proof.after.ecosystem[19]-proof.before.ecosystem[19],actual+1);
      a.deepEqual(proof.after.ecosystem.slice(25,27),proof.before.ecosystem.slice(25,27));
      a.ok(proof.back&&proof.forward);
      for(const [previous,next] of [[proof.before,proof.rolledBack],[proof.after,proof.rolledForward]]){
        for(const k of ["tick","repro","germ","ecosystem","random","heat"])a.deepEqual(next[k],previous[k]);
      }
      // Verify the editable browser view of observations at all three actual viewports.
      if(!(await p.locator(".ecology-menu").isVisible()))await p.locator(".ecology-button").press("Enter");
      const sel=p.locator(".ecology-seed-births summary");
      a.equal(await sel.textContent(),lang==="zh"?"草本结籽记录":"Grass seed births");
      const beforeView=await p.evaluate(()=>[u.simulation_ticks(),u.undo_depth(),u.redo_depth(),Array.from(u.simulation_random_state()),u.ecology_stats()[19]]);
      await sel.press("Enter");
      a.equal(await p.locator("[data-seed-birth-total]").textContent(),String(actual+1));
      a.equal(await p.locator("[data-seed-birth-stem]").textContent(),"1");
      a.equal(await p.locator("[data-seed-birth-branch]").textContent(),String(actual));
      a.equal(await p.locator("[data-seed-birth-day] th").textContent(),"2*");
      a.equal(await p.evaluate(()=>document.documentElement.scrollWidth>innerWidth+1),false);
      a.deepEqual(await p.evaluate(()=>[u.simulation_ticks(),u.undo_depth(),u.redo_depth(),Array.from(u.simulation_random_state()),u.ecology_stats()[19]]),beforeView);
      const observe=async()=>p.evaluate(()=>({tick:u.simulation_ticks(),undo:u.undo_depth(),redo:u.redo_depth(),
        births:Array.from(u.grass_seed_birth_observation()),germ:Array.from(u.grass_germination_observation()),
        state:Array.from(u.simulation_random_state()),counts:Array.from(u.ecology_stats()),meta:UI.state.worldStorage.current}));
      const downloadGrass=async()=>{
        const button=p.locator(".ecology-grass-export");
        a.equal(await button.textContent(),lang==="zh"?"导出草本记录 CSV":"Export grass records CSV");
        const before=await observe();
        const [d]=await Promise.all([p.waitForEvent("download"),button.press("Enter")]);
        a.equal(d.suggestedFilename(),"sandspiel-grass-reproduction-"+before.tick+".csv");
        const lines=(await fs.readFile(await d.path(),"utf8")).trimEnd().split("\r\n");
        a.equal(lines.length,2);
        a.equal(lines[0].split(",").length,13);
        a.deepEqual(await observe(),before);
        return lines[1].split(",");
      };
      const born=await downloadGrass();
      a.deepEqual(born,["2","partial",String(start),String(start+1),"1",String(actual),String(actual+1),
        "partial",String(start),String(start+1),"0","0","0"]);
      await sel.press("Enter");
      const id=await world();
      const [,rev]=await meta();
      await getDialog();
      await p.locator(".world-save").click();
      await p.waitForFunction(v=>UI.state.worldStorage.current.revision>v,rev);
      await p.reload();await ready();await pause();
      a.equal(await world(),id);
      a.deepEqual(await mark(),receipt);
      if(tag==="desktop"){
        const journal=await p.evaluate(()=>{
          const was=window.paused;window.paused=false;
          try{dispatchEvent(new Event("pagehide"));return JSON.parse(localStorage.getItem("sandspiel-recovery:"+UI.state.worldStorage.current.id));}
          finally{window.paused=was;}
        });
        a.equal(journal.format,5);a.deepEqual(journal.grassSeedBirths,receipt);
        await p.reload();await ready();await pause();
        a.equal(await world(),id);a.deepEqual(await mark(),receipt);
      }
      await getDialog();
      const [d]=await Promise.all([p.waitForEvent("download"),p.locator(".world-backup-export").click()]);
      const backup=JSON.parse(await fs.readFile(await d.path(),"utf8"));
      a.equal(backup.version,1);a.equal(backup.snapshot.format,5);
      a.deepEqual(backup.snapshot.grassSeedBirths,receipt);
      if(tag==="desktop"){
        await getDialog();
        const bad={...backup,snapshot:{...backup.snapshot,grassSeedBirths:[start,2,1,actual]}};
        const saved=await meta();
        await p.locator(".world-backup-file").setInputFiles({name:"bad.sandspiel.json",mimeType:"application/json",buffer:Buffer.from(JSON.stringify(bad))});
        await p.locator(".world-error").waitFor();
        a.deepEqual(await meta(),saved);a.deepEqual(await mark(),receipt);
        // Exercise the actual cloud UI with only an isolated fake service.
        // Upload remains physical-only, but replacing this world must not
        // discard local history. Saving the cloud file as another world works.
        let remote=null;
        await p.route("**/save-api/**",async route=>{
          const req=route.request(),path=new URL(req.url()).pathname;
          if(path.endsWith("/session"))return route.fulfill({json:{authenticated:true,checkpoint:2}});
          if(req.method()==="PUT"){
            const payload=req.postDataJSON();
            a.equal(payload.snapshot.grassSeedBirths,undefined);
            a.equal(payload.snapshot.ticks,start+1);
            remote={revision:1,name:"Verified cloud fixture",snapshot:payload.snapshot};
            return route.fulfill({json:{revision:1}});
          }
          if(path.endsWith("/worlds"))return route.fulfill({json:{worlds:remote?[{id,revision:remote.revision,name:remote.name,size:n}]:[]}});
          if(path.endsWith("/"+id)&&remote)return route.fulfill({json:remote});
          return route.fulfill({status:404,json:{}});
        });
        await p.locator(".world-menu-heading button").click();
        await getDialog();
        const cloud=p.locator(".world-cloud");
        await cloud.getByRole("button",{name:"Upload current world",exact:true}).click();
        await cloud.getByText("Current world synced.",{exact:true}).waitFor();
        a.ok(remote);
        remote.revision=2;
        await cloud.getByRole("button",{name:"Refresh list",exact:true}).click();
        await cloud.getByRole("button",{name:"Open",exact:true}).click();
        await cloud.getByText("Local grass seed records kept. Save the cloud version as a copy.",{exact:true}).waitFor();
        a.deepEqual(await meta(),saved);a.deepEqual(await mark(),receipt);
        const cloudCopy=p.waitForURL(url=>url.searchParams.get("world")&&url.searchParams.get("world")!==id);
        await cloud.getByRole("button",{name:"Save a copy",exact:true}).click();
        await cloudCopy;await ready();await pause();
        a.deepEqual(await mark(),[start+1,1,0,0]);
      }
      await load(backup);
      a.notEqual(await world(),id);a.deepEqual(await mark(),receipt);
      const prior=await world();
      const old={...backup,snapshot:{...backup.snapshot}};
      delete old.snapshot.grassSeedBirths;
      await load(old);
      a.notEqual(await world(),prior);a.deepEqual(await mark(),[start+1,1,0,0]);
      await load(isolatedGerminationFixture(n));
      const roots=await p.evaluate(()=>{
        const initial=Array.from({length:16},(_,k)=>{
          const x=4+4*k;
          return [u.species_at(x,21),u.species_at(x,22),u.species_at(x,23),u.temperature_at(x,22)];
        });
        const before=Array.from(u.ecology_stats());
        const begin=u.simulation_ticks();
        for(let i=0;i<2400;i++){
          u.tick();
          if(i%8===7&&u.grass_germination_observation()[2]>0)break;
        }
        const g=Array.from(u.grass_germination_observation());
        const cells=Array.from(u.ecology_stats());
        const end=u.simulation_ticks();
        return {g,b:Array.from(u.grass_seed_birth_observation()),seed:cells[19],tissue:cells[11],
          waterBefore:before[25],waterAfter:cells[25],mineralBefore:before[26],mineralAfter:cells[26],
          initial,beforeSeeds:before[19],beforeGrass:before[11],begin,end};
      });
      console.log("GRASS_REPRO_GERMINATION_FIXTURE "+JSON.stringify({tag,n,...roots}));
      a.equal(roots.begin,0);
      a.equal(roots.beforeSeeds,16);
      a.equal(roots.beforeGrass,0);
      a.ok(roots.initial.every(([seed,bed,support,heat])=>seed===19&&bed===22&&support===1&&heat>0));
      a.ok(roots.end>0&&roots.end<=2400);
      a.deepEqual(roots.b,[0,0,0,0]);
      a.ok(roots.g[2]>0&&roots.g[2]<=16&&roots.tissue>0);
      a.equal(roots.g[3],0);
      a.equal(roots.waterBefore,roots.waterAfter);
      a.equal(roots.mineralBefore,roots.mineralAfter);
      if(!(await p.locator(".ecology-menu").isVisible()))await p.locator(".ecology-button").press("Enter");
      await p.locator(".ecology-seed-births summary").press("Enter");
      const sprouted=await downloadGrass();
      a.deepEqual(sprouted,["1","partial","0",String(roots.end),"0","0","0",
        "partial","0",String(roots.end),String(roots.g[2]),"0",String(roots.g[2])]);
      a.deepEqual(errors,[]);
      console.log("GRASS_REPRODUCTION_CSV_BROWSER "+JSON.stringify({tag,lang,n,actualBirths:actual+1,
        seededWithoutNewBirth:16,actualGerminations:roots.g[2],noMutation:true,stableHeader:true}));
      console.log("GRASS_SEED_BIRTH_BROWSER "+JSON.stringify({tag,lang,n,actual:{stem:1,branch:actual,clones},clock:start+1,
        truePlacedExcluded:2,waterMineralClosed:true,undoRedo:true,localRefresh:true,manualBackup:true,recoveryJournal:tag==="desktop",oldNoHistory:true}));
    }finally{await c.close();}
  }
};
