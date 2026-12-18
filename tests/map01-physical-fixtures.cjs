"use strict";
const assert=require("node:assert/strict"),fs=require("node:fs/promises"),crypto=require("node:crypto"),{chromium}=require("playwright");
const root="http://127.0.0.1:8080/",sha="ee75ab6cb5c05fe893013aadf3030abd36b572c2",seed="rw2-baseline-07",size=Number(process.env.SIZE),recipe=process.env.TERRAIN,slug=size+"-"+recipe;
const hash=b=>crypto.createHash("sha256").update(b).digest("hex");
assert.ok([300,450].includes(size));assert.ok(["grassland","wet-bank-meadow"].includes(recipe));
const fields=["size","ticks","format","cells","heat","sharedBed"];
const ready=p=>p.waitForFunction(n=>window.UI?.state.worldStorage.ready && window.u?.width()===n && window.paused && !document.hidden,nsize(),{timeout:45000});
const nsize=()=>size,manager=p=>p.locator(".world-manager-button").click(),id=p=>new URL(p.url()).searchParams.get("world");
const present=async p=>{if(!await p.locator(".ecology-step").count())await p.locator(".ecology-button").click();await p.locator(".ecology-step").waitFor();};
async function raw(p){const d=p.waitForEvent("download");await p.locator(".world-backup-export").click();return fs.readFile(await (await d).path());}
async function fresh(b){const c=await b.newContext({viewport:{width:1440,height:900},locale:"en",serviceWorkers:"block"});
await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(root).origin?r.continue():r.abort());
await c.addInitScript(()=>{window.stopboot=true;});const p=await c.newPage();await p.goto(root+"?size="+size+"&lang=en");await ready(p);return [c,p];}
async function verify(b,buf,ticks){
 const a=JSON.parse(buf);assert.equal(a.kind,"sandspiel-world-backup");assert.equal(a.snapshot.ticks,ticks);assert.equal(a.snapshot.size,size);assert.equal(a.terrain.seed,seed);assert.equal(a.terrain.environment,"grassland");assert.equal(a.terrain.version,recipe==="grassland"?1:2);assert.equal(a.terrain.variant,recipe==="grassland"?undefined:recipe);
 assert.equal(Buffer.from(a.snapshot.cells,"base64").length,size*size*4);assert.equal(Buffer.from(a.snapshot.heat,"base64").length,size*size*2);
 const [c,p]=await fresh(b);try{await manager(p);const prev=id(p);
 await p.locator(".world-backup-file").setInputFiles({name:"fixture.sandspiel.json",mimeType:"application/json",buffer:buf});
 await p.waitForURL(u=>u.searchParams.has("world")&&u.searchParams.get("world")!==prev);await ready(p);assert.equal(await p.evaluate(()=>u.simulation_ticks()),ticks);
 await manager(p);const after=JSON.parse(await raw(p));for(const k of fields)assert.deepEqual(after.snapshot[k],a.snapshot[k],k);assert.deepEqual(after.terrain,a.terrain);
 }finally{await c.close();}
 return {file:slug+"-tick"+ticks+".sandspiel.json",size,recipe,seed,ticks,sha256:hash(buf),cellsSha256:hash(Buffer.from(a.snapshot.cells,"base64")),heatSha256:hash(Buffer.from(a.snapshot.heat,"base64")),bankWords:a.snapshot.sharedBed?.length||0,format:a.snapshot.format,restoreVerified:fields};
}
(async()=>{await fs.mkdir("evidence",{recursive:true});
 const b=await chromium.launch({args:["--use-gl=angle","--use-angle=swiftshader","--enable-unsafe-swiftshader"]});
 const report={source:sha,seed,recipe,size,run:process.env.GITHUB_RUN_ID,transport:process.env.GITHUB_SHA,browser:b.version(),grid:[],fixtures:[],claims:"Synthetic browser UI fixtures. CI software rendering is not a hardware performance measurement. Clock never restored or edited by harness; separate fresh-context import solely validates copies."};
 const write=async()=>fs.writeFile("evidence/"+slug+"-report.json",JSON.stringify(report,null,2));
 try{const [c,p]=await fresh(b);await manager(p);const previous=id(p);
 await p.locator(".world-name").fill(slug+" "+seed);await p.locator(".world-new-size").selectOption(String(size));await p.locator(".world-terrain-options summary").click();await p.locator(".world-environment").selectOption(recipe);await p.locator(".world-terrain-seed").fill(seed);await p.locator(".world-create-button").click();await p.waitForURL(u=>u.searchParams.has("world")&&u.searchParams.get("world")!==previous);await ready(p);
 report.graphics=await p.evaluate(()=>{const probe=document.createElement("canvas"),gl=probe.getContext("webgl2");let ext=gl?.getExtension("WEBGL_debug_renderer_info");const renderer=ext&&gl.getParameter(ext.UNMASKED_RENDERER_WEBGL);const mode=document.querySelector("#fluid-canvas").dataset.wind||"main";return {renderer,mode,build:document.getElementById("ui").dataset.buildCommit,origin:location.origin,path:location.pathname};});
 console.log("RENDER",report.graphics);assert.ok(/swiftshader/i.test(report.graphics.renderer));assert.equal(report.graphics.path,"/");assert.equal((await (await p.request.get(root+"build-commit.txt")).text()).trim(),sha);
 const capture=async ticks=>{await manager(p);const bytes=await raw(p);const fixture=await verify(b,bytes,ticks);await fs.writeFile("evidence/"+fixture.file,bytes);report.fixtures.push(fixture);await write();console.log("VERIFIED",ticks,fixture.file,fixture.sha256);await p.bringToFront();await p.locator(".world-menu-heading button").click();};
 assert.equal(await p.evaluate(()=>u.simulation_ticks()),0);await capture(0);assert.equal(await p.evaluate(()=>u.simulation_ticks()),0);
 await present(p);await p.locator(".ecology-speed").selectOption("10");
 const start=Date.now(),budget=510000;
 // Use normal 10x playback, then pause before target and finish with exactly
 // one real player-facing step at a time. Never call u.tick or set any clock.
 await p.evaluate(()=>{const guard=setInterval(()=>{if(u.simulation_ticks()>=37900||document.hidden){UI.pause();clearInterval(guard);}},20);UI.play();});
 for(;;){await new Promise(r=>setTimeout(r,4000));const [t,paused,visible]=await p.evaluate(()=>[u.simulation_ticks(),!!window.paused,!document.hidden]);const ms=Date.now()-start;report.grid.push({ms,t,paused,visible});assert.ok(visible);assert.ok(t>=0&&t<=38400);
 if(paused){assert.ok(t>=37900);break;}
 if(ms>budget||(ms>60000 && t/ms*budget<32000)){
 await p.evaluate(()=>UI.pause());report.status="verified-tick0-only";report.reason="True browser throughput on bounded CI not sufficient; no partial or relabelled day-four artifact.";report.lastTick=await p.evaluate(()=>u.simulation_ticks());await write();console.log("FALLBACK",report.lastTick);return;}
 }
 // One outstanding click at most; game.manualSteps uses standard GPU-ready dependency.
 await p.evaluate(async()=>{const deadline=performance.now()+90000;const step=document.querySelector(".ecology-step");while(u.simulation_ticks()<38400){if(!window.paused||document.hidden||step.disabled||performance.now()>deadline)throw Error("manual-step state/deadline");const t=u.simulation_ticks();step.click();while(u.simulation_ticks()===t){if(performance.now()>deadline)throw Error("manual-step timeout");await new Promise(r=>setTimeout(r,5));}if(u.simulation_ticks()!==t+1)throw Error("unexpected tick increment");if(t%16===0)await new Promise(r=>setTimeout(r,0));}});
 assert.equal(await p.evaluate(()=>u.simulation_ticks()),38400);await capture(38400);assert.notEqual(report.fixtures[0].cellsSha256,report.fixtures[1].cellsSha256);report.status="verified-day-four";await write();
 }catch(e){report.status=report.fixtures.some(x=>x.ticks===0)?"verified-tick0-only-breaking-error":"fixture-error";report.error=String(e.stack||e);await write();throw e;}
 finally{await b.close();}
})().catch(e=>{console.error(e);process.exitCode=1;});
