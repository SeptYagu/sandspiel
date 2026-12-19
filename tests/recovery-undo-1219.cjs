const {chromium}=require('playwright'),assert=require('node:assert/strict');
(async()=>{const b=await chromium.launch({args:['--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});
try{for(const [width,height,lang,size] of [[1280,800,'en',300],[390,844,'zh',450],[844,390,'en',300]]){
const c=await b.newContext({viewport:{width,height},serviceWorkers:'block'});
await c.route('**/*',r=>new URL(r.request().url()).hostname==='127.0.0.1'?r.continue():r.abort());
await c.addInitScript(()=>{window.stopboot=true;window.Worker=class {constructor(){throw Error('No workers in main-thread test')}}});
const p=await c.newPage(), errors=[];p.on('pageerror',e=>errors.push(e.message));
await p.goto('http://127.0.0.1:8080/?size='+size+'&lang='+lang);
await p.waitForFunction(()=>window.UI?.state.worldStorage?.ready&&window.u);
await p.locator('[data-species="Wall"]').click();const box=await p.locator('#sand-canvas').boundingBox();
await p.mouse.click(box.x+120.5*box.width/size,box.y+80.5*box.height/size);
const view=()=>p.evaluate(()=>[u.species_at(120,80),u.undo_depth(),u.redo_depth()]);
const before=await view();assert(before[0]&&before[1]);
await p.evaluate(()=>{document.querySelector('#fluid-canvas').getContext('webgl2').getExtension('WEBGL_lose_context').loseContext()});
const panel=p.locator('#graphics-recovery');await panel.locator('button').first().waitFor();await p.waitForFunction(()=>document.querySelectorAll('#graphics-recovery button').length>=2&&!document.querySelector('#graphics-recovery button').disabled);
const release=await p.locator('#ui').getAttribute('data-build-commit'); console.log('source',release);assert.equal(release,process.env.EXPECTED_SHA);
const stable=await view();assert.deepEqual(stable,before);await p.keyboard.press('Control+z');const after=await view();
console.log(JSON.stringify({width,height,lang,size,before,after,errors}));
if(process.env.BASE==='1'){assert.equal(after[0],0);assert.equal(after[2],before[2]+1)}else{assert.deepEqual(after,before);assert.deepEqual(errors,[])}
await c.close()
}}finally{await b.close()}})().catch(e=>{console.error(e);process.exitCode=1})
