// Browser integration of the actual artifact with a deliberately unavailable
// IndexedDB. Use isolated synthetic session storage, no real player data.
const a=require("node:assert/strict");
const cases=[
  {name:"unknown-fallback",lang:"en",n:300,at:81,legacy:true},
  {name:"malformed-fallback",lang:"zh",n:300,at:81,legacy:true},
  {name:"damaged-primary",lang:"zh",n:450,at:0,legacy:false},
  {name:"damaged-guarded",lang:"zh",n:300,at:81,legacy:true},
  {name:"valid-primary",lang:"en",n:300,at:49,legacy:false},
  {name:"replaced-primary",lang:"zh",n:450,at:49,legacy:false},
  {name:"standalone-guarded",lang:"en",n:300,at:49,legacy:false},
];
module.exports=async function classicDraftGuard(br,url,baseline=false){
 for(const fixture of cases){
  if(baseline&&!["unknown-fallback","malformed-fallback","damaged-primary"].includes(fixture.name))continue;
  const context=await br.newContext({viewport:{width:1280,height:800},serviceWorkers:"block"});
  let out;
  try{
   await context.addInitScript(({name,n,legacy})=>{
    window.stopboot=true;
    if(new URL(location.href).searchParams.get("storage")==="classic")
      IDBFactory.prototype.open=function(){throw new DOMException("Fixture IndexedDB unavailable","SecurityError")};
    const old="yagu-sand-canvas-v1", primary=old+"-"+n+"x"+n;
    const good=(ticks,format=5)=>JSON.stringify({format,ticks,cols:n,rows:n,cells:btoa(String.fromCharCode(1,0,0,0)+"\0".repeat(n*n*4-4))});
    if(!sessionStorage.getItem("fixture-draft-seeded")){
     const broken={ "unknown-fallback":good(900,91), "damaged-guarded":good(900,91), "malformed-fallback":"draft:{incomplete", "damaged-primary":JSON.stringify({...JSON.parse(good(3)),cells:"AQAAAA=="})};
     const original=broken[name]||good(49);
     if(name==="standalone-guarded")sessionStorage.setItem(primary+"-guarded-v1",good(49));
     else sessionStorage.setItem(primary,original);
     sessionStorage.setItem("fixture-draft-original",original);
     if(name==="damaged-guarded")sessionStorage.setItem(primary+"-guarded-v1","malformed-guarded:preserve");
     if(legacy)sessionStorage.setItem(old,good(81));
     sessionStorage.setItem("fixture-draft-seeded","1");
    }
    window.qaClassicKeys={old,primary,original:sessionStorage.getItem("fixture-draft-original")};
   },fixture);
   const p=await context.newPage();const actual=new URL(url);
   if(fixture.name!=="standalone-guarded")actual.searchParams.set("size",fixture.n);
   actual.searchParams.set("lang",fixture.lang);actual.searchParams.set("storage","classic");
   await p.goto(actual.href);
   const ready=()=>p.waitForFunction(n=>window.UI&&window.u?.width()===n&&UI.state.worldStorage.status==="error",fixture.n,{timeout:15000});
   await ready();await p.evaluate(()=>UI.pause());
   const initial=await p.evaluate(()=>({ticks:u.simulation_ticks(),wall:u.species_at(0,0),locale:document.documentElement.lang}));
   a.equal(initial.locale,fixture.lang==="zh"?"zh-CN":"en");
   const runEdits=()=>p.evaluate(()=>{
    const node=document.getElementById("sand-canvas");
    node.dispatchEvent(new PointerEvent("pointerdown",{bubbles:true,pointerId:1,clientX:35,clientY:35}));
    // A known isolated edit, independent of camera zoom and default brush.
    u.paint(33,35,1,species.Wall);
    u.restore_simulation_ticks(u.simulation_ticks()+2);
    dispatchEvent(new Event("pagehide"));
   });
   if(fixture.name==="replaced-primary"){
    await p.evaluate(()=>sessionStorage.setItem(qaClassicKeys.primary,"external-newer-verbatim"));
   }
   await runEdits();
   out=await p.evaluate(()=>{
    const {old,primary,original}=qaClassicKeys;
    return {raw:sessionStorage.getItem(primary),legacy:sessionStorage.getItem(old),original,
      storedTick:(()=>{try{return JSON.parse(sessionStorage.getItem(primary))?.ticks}catch{return null}})(),
      guarded:sessionStorage.getItem(primary+"-guarded-v1"),edit:u.species_at(33,35)};
   });
   a.equal(out.edit,1);
   if(baseline){
    if(fixture.name==="unknown-fallback")a.equal(initial.ticks,0,"baseline should not find the valid older slot");
    a.notEqual(out.raw,out.original,"baseline must reproduce overwrite");
    console.log(fixture.name,"baseline overwritten");
    continue;
   }
   a.equal(initial.ticks,fixture.at);
   if(fixture.legacy){a.equal(initial.wall,1);a.equal(JSON.parse(out.legacy).ticks,81);}
   if(fixture.name==="valid-primary"){
    a.equal(out.storedTick,51);a.notEqual(out.raw,out.original);
    await p.reload();await ready();
    a.deepEqual(await p.evaluate(()=>[u.simulation_ticks(),u.species_at(33,35)]),[51,1]);
   } else if(fixture.name==="replaced-primary"){
    a.equal(out.raw,"external-newer-verbatim");
   } else if(fixture.name==="standalone-guarded"){
    a.equal(out.raw,null);a.equal(JSON.parse(out.guarded).ticks,51);
    await p.reload();await ready();
    a.deepEqual(await p.evaluate(()=>[u.width(),u.simulation_ticks(),u.species_at(33,35)]),[300,51,1]);
   } else {
    a.equal(out.raw,out.original);
    const guarded=fixture.name==="damaged-guarded" ? null:JSON.parse(out.guarded);
    if(guarded)a.equal(guarded.ticks,fixture.at+2);
    else a.equal(out.guarded,"malformed-guarded:preserve");
    await p.reload();await ready();
    a.equal(await p.evaluate(()=>sessionStorage.getItem(qaClassicKeys.primary)===qaClassicKeys.original),true);
    a.equal(await p.evaluate(()=>u.simulation_ticks()),fixture.at+(guarded?2:0));
    if(guarded)a.equal(await p.evaluate(()=>u.species_at(33,35)),1);
    if(fixture.name==="unknown-fallback"){
      actual.searchParams.delete("storage");
      await p.goto(actual.href);
      await p.waitForFunction(()=>window.UI?.state.worldStorage.ready);
      const reopened=await p.evaluate(()=>{
        const k=qaClassicKeys;
        return [u.simulation_ticks(),u.species_at(33,35),sessionStorage.getItem(k.primary)===k.original,
          sessionStorage.getItem(k.primary+"-guarded-v1"),UI.state.worldStorage.list.length,UI.state.worldStorage.current.name];
      });
      a.deepEqual(reopened,[83,1,true,null,2,"Recovered separate draft 300"]);
    }
   }
   console.log(fixture.name,"protected or saved as expected",fixture.n,fixture.lang);
  }finally{await context.close();}
 }
};
