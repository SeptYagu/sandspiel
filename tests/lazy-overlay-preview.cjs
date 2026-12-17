'use strict';
const assert=require('node:assert/strict'),fs=require('node:fs'),path=require('node:path'),crypto=require('node:crypto'),{chromium}=require(process.env.DOT_PLAYWRIGHT||'playwright');
const origin='https://sandspiel.yagu1.us.ci';
const baseSHA='c9338d0ade3f1596757215c6e42d239affa081b2',sha=process.env.GITHUB_SHA||process.env.SHA;
const type={html:'text/html; charset=utf-8',css:'text/css',js:'text/javascript',wasm:'application/wasm',json:'application/json',png:'image/png',svg:'image/svg+xml',woff2:'font/woff2'};
function replay(dir,id){const root=path.resolve(dir);
 assert.match(id,/^[a-f0-9]{40}$/);
 assert.equal(fs.readFileSync(path.join(root,'build-commit.txt'),'utf8').trim(),id);
 return async r=>{const u=new URL(r.request().url());if(u.origin!==origin||r.request().method()!=='GET')return r.abort();
  const f=path.resolve(root,'.'+u.pathname+(u.pathname.endsWith('/')?'index.html':''));
  if(!f.startsWith(root+path.sep)||!fs.existsSync(f)||!fs.statSync(f).isFile())return r.abort();
  return r.fulfill({path:f,contentType:type[path.extname(f).slice(1)]||'application/octet-stream'});
 };
}
(async()=>{const b=await chromium.launch({executablePath:process.env.DOT_CHROMIUM,args:['--no-sandbox','--use-gl=angle','--use-angle=swiftshader','--enable-unsafe-swiftshader']});try{
 for(const [size,w,h,l] of [[300,390,844,'zh'],[450,932,430,'en'],[450,1200,840,'zh']]){
  const results=[];
  for(const [dir,id,active] of [[process.env.BASE_DIST,baseSHA,false],[process.env.DIST??'dist',sha,true]]){
   if(process.env.ONLY_BASE==='1'&&active)continue;
   const c=await b.newContext({viewport:{width:w,height:h},isMobile:h>w,hasTouch:w<1000,serviceWorkers:'block'});try{
    const p=await c.newPage(),errors=[];p.on('pageerror',e=>errors.push(e.message));
    const bind=await replay(dir,id);await p.route('**/*',bind);
    await c.addInitScript(({size,l})=>{
      window.stopboot=true;localStorage.setItem('sandspiel-language',l);
      window.overlayAlloc={canvas:0,scratch:0,images:0};
      const get=HTMLCanvasElement.prototype.getContext, image=CanvasRenderingContext2D.prototype.createImageData;
      HTMLCanvasElement.prototype.getContext=function(type,...args){
        if(type==='2d'&&this.id==='data-overlay')overlayAlloc.canvas++;
        else if(type==='2d'&&!this.id&&this.width===size&&this.height===size)overlayAlloc.scratch++;
        return get.call(this,type,...args);
      };
      CanvasRenderingContext2D.prototype.createImageData=function(w,h,...args){
        if(w===size&&h===size&&this.canvas.width===size&&this.canvas.height===size)overlayAlloc.images++;
        return image.call(this,w,h,...args);
      };
    },{size,l});
    await p.goto(origin+'/?size='+size);await p.waitForFunction(n=>window.UI?.state.worldStorage.ready&&window.u?.width()===n,size);
    assert.equal(await p.locator('#ui').getAttribute('data-build-commit'),id);
    await p.evaluate(()=>{UI.pause();u.reset();u.restore_simulation_ticks(0);u.seed_initial_simulation(211);u.restore_simulation_random_state(211,0x734f6b89,0);u.initialize_temperatures();u.paint(55,80,13,6);u.paint(110,135,15,9);u.paint(100,110,10,22);});
    const counters=()=>p.evaluate(()=>({...window.overlayAlloc}));
    await p.evaluate(()=>document.fonts.ready.then(()=>true));
    const early=await counters();
    assert.deepEqual(early,active?{canvas:0,scratch:0,images:0}:{canvas:1,scratch:1,images:1});
    if(!(await p.locator('.ecology-menu').count()))await p.locator('[data-species=Data]').click();
    const layers=[];
    for(const metric of ['temperature','light','soilWater']){
      await p.locator('[data-layer="'+metric+'"]').click();
      await p.waitForFunction(m=>UI.state.dataSummary?.id===m&&document.querySelector('#data-overlay')?.dataset.metric===m,metric);
      const o=await p.locator('#data-overlay').evaluate(cv=>({png:cv.toDataURL(),size:[cv.width,cv.height],span:cv.dataset.segments,summary:UI.state.dataSummary}));
      assert.deepEqual(o.size,[size*2,size*2]);assert.ok(o.summary.count>0);
      if(metric==='temperature')assert.ok(o.summary.max>o.summary.min&&+o.span>0);
      const fixture=await p.evaluate(m=>Object.values(m==="light"?u.light_field():u.weather_checkpoint()).join(","),metric);
      layers.push({...o,fixture:crypto.createHash("sha256").update(fixture).digest("hex"),png:crypto.createHash('sha256').update(o.png).digest('hex')});
    }
    await p.locator('[data-layer=""]').click();await p.locator('#data-overlay').waitFor({state:'hidden'});
    await p.locator('[data-layer="temperature"]').click();await p.locator('#data-overlay').waitFor();
    assert.deepEqual(await counters(),{canvas:1,scratch:1,images:1});
    assert.deepEqual(errors,[]);
    results.push(layers);
    console.log(active?'candidate':'baseline',size,w,h,l,JSON.stringify(early),JSON.stringify(layers.map(x=>[x.png,x.summary.count,x.span])));
   }finally{await c.close();}
  }
  if(results.length===2)assert.deepEqual(results[1],results[0], 'same metric pixels, legend summary and contour count');
 }
}finally{await b.close();}})().catch(e=>{console.error(e);process.exitCode=1;});
