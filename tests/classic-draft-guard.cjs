// Browser integration of the actual artifact with a deliberately unavailable
// IndexedDB. Use isolated synthetic session storage, no real player data.
const a=require("node:assert/strict");
const cases=[
  {name:"unknown-fallback",lang:"en",n:300,at:81,legacy:true},
  {name:"malformed-fallback",lang:"zh",n:300,at:81,legacy:true},
  {name:"damaged-primary",lang:"zh",n:450,at:0,legacy:false},
  {name:"valid-primary",lang:"en",n:300,at:49,legacy:false},
  {name:"replaced-primary",lang:"zh",n:450,at:49,legacy:false},
];
module.exports=async function classicDraftGuard(br,url,baseline=false){
 for(const fixture of cases){
  if(baseline&&!["unknown-fallback","malformed-fallback","damaged-primary"].includes(fixture.name))continue;
  const context=await br.newContext({viewport:{width:1280,height:800},serviceWorkers:"block"});
  let out;
  try{
   await context.addInitScript(({name,n,legacy})=>{
    window.stopboot=true;
    IDBFactory.prototype.open=function(){throw new DOMException("Fixture IndexedDB unavailable","SecurityError")};
    const old="yagu-sand-canvas-v1", primary=old+"-"+n+"x"+n;
    const good=(ticks,format=5)=>JSON.stringify({format,ticks,cols:n,rows:n,cells:btoa(String.fromCharCode(1,0,0,0)+"\0".repeat(n*n*4-4))});
    if(!sessionStorage.getItem("fixture-draft-seeded")){
     const broken={ "unknown-fallback":good(900,91), "malformed-fallback":"draft:{incomplete", "damaged-primary":JSON.stringify({...JSON.parse(good(3)),cells:"AQAAAA=="})};
     const original=broken[name]||good(49);
     sessionStorage.setItem(primary,original);sessionStorage.setItem("fixture-draft-original",original);
     if(legacy)sessionStorage.setItem(old,good(81));
     sessionStorage.setItem("fixture-draft-seeded","1");
    }
    window.qaClassicKeys={old,primary,original:sessionStorage.getItem("fixture-draft-original")};
   },fixture);
   const p=await context.newPage();const actual=new URL(url);
   actual.searchParams.set("size",fixture.n);actual.searchParams.set("lang",fixture.lang);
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
      edit:u.species_at(33,35)};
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
   } else {
    a.equal(out.raw,out.original);
    await p.reload();await ready();
    a.equal(await p.evaluate(()=>sessionStorage.getItem(qaClassicKeys.primary)===qaClassicKeys.original),true);
    a.equal(await p.evaluate(()=>u.simulation_ticks()),fixture.at);
   }
   console.log(fixture.name,"protected or saved as expected",fixture.n,fixture.lang);
  }finally{await context.close();}
 }
};
