const assert=require("node:assert/strict");
module.exports=async(browser,base)=>{
  for(const [lang,other,size] of [["en","zh",300],["zh","en",450]]){
    const context=await browser.newContext({locale:lang==="en"?"zh-CN":"en-US"});
    try{
      await context.route("**/*",r=>new URL(r.request().url()).origin===new URL(base).origin?r.continue():r.abort());
      const a=await context.newPage(),b=await context.newPage();
      const ready=p=>p.waitForFunction(()=>window.UI?.state.worldStorage.ready&&window.u);
      const check=async p=>{
        await ready(p);
        assert.equal(new URL(p.url()).searchParams.get("lang"),lang,"World navigation must carry current tab's explicit language");
        assert.equal(await p.evaluate(()=>document.documentElement.lang),lang==="zh"?"zh-CN":"en");
        assert.equal(await p.evaluate(()=>u.width()),size);
      };
      const menu=async()=>a.locator(".world-manager-button").click();
      await a.goto(base+"?lang="+lang+"&size="+size);await check(a);
      const original=new URL(a.url()).searchParams.get("world");
      assert.ok(original);
      await b.goto(a.url().replace("lang="+lang,"lang="+other));await ready(b);
      assert.equal(await a.evaluate(()=>localStorage.getItem("sandspiel-language")),other);
      await menu();
      await a.locator(".world-name").fill("Locale fixture");
      await a.locator(".world-new-size").selectOption(String(size));
      await Promise.all([a.waitForURL(url=>url.searchParams.get("world")!==original),a.locator(".world-create-button").click()]);
      await check(a);
      const created=new URL(a.url()).searchParams.get("world");
      assert.ok(created&&created!==original);
      await b.reload();await ready(b);
      assert.equal(await a.evaluate(()=>localStorage.getItem("sandspiel-language")),other);
      await menu();
      await Promise.all([a.waitForURL(url=>url.searchParams.get("world")===original),a.locator('[data-world-id="'+original+'"]').click()]);
      await check(a);
      await menu();
      assert.equal(await a.locator('[data-world-id="'+created+'"]').count(),1);
      assert.equal(new URL(b.url()).searchParams.get("lang"),other);
      await a.reload();await check(a);
      console.log("PASS independent",lang,"world creation, reopening, reload and opposite-language peer at",size);
    }finally{await context.close();}
  }
};
