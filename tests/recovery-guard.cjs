const assert=require("node:assert/strict"),fs=require("node:fs");
module.exports=async(b,url)=>{
  for(const mode of ["third","quota","invalid"]){
    const ctx=await b.newContext({locale:"en-US",viewport:{width:1200,height:800},acceptDownloads:true});
    try{
      const a=await ctx.newPage(), z=await ctx.newPage();
      const third=mode==="third"?await ctx.newPage():null;
      const size=mode==="third"?450:300;
      const ready=p=>p.waitForFunction(s=>window.UI?.state.worldStorage.ready&&window.u?.width()===s,size);
      await a.goto(url+"?lang=en&size="+size);await ready(a);
      const meta=await a.evaluate(()=>UI.state.worldStorage.current);
      const main="sandspiel-recovery:"+meta.id,peer="sandspiel-recovery-peer:"+meta.id;
      await z.goto(a.url());await ready(z);
      if(third){await third.goto(a.url());await ready(third);}
      const touch=(p,x)=>p.evaluate(x=>{
        u.paint(x,82,1,species.Wall);
        const was=paused;window.paused=false;
        try{dispatchEvent(new Event("pagehide"));}finally{window.paused=was;}
      },x);
      const raw=(p,k)=>p.evaluate(k=>localStorage.getItem(k),k);
      await touch(a,60);
      const original=await raw(a,main);
      assert.ok(original);
      if(mode==="quota")await z.evaluate(key=>{
        const original=Storage.prototype.setItem;
        Storage.prototype.setItem=function(k,v){
          if(k===key)throw new DOMException("Fixture quota","QuotaExceededError");
          return original.call(this,k,v);
        };
      },peer);
      await touch(z,100);
      assert.equal(await raw(a,main),original);
      const backup=await raw(a,peer);
      if(mode==="third"){
        assert.ok(backup);
        await touch(third,140);
        assert.equal(await raw(a,main),original);
        assert.equal(await raw(a,peer),backup);
      }
      if(mode==="invalid"){
        assert.ok(backup);
        const truncated=backup.slice(0,-9);
        await z.evaluate(([k,s])=>localStorage.setItem(k,s),[peer,truncated]);
        const fresh=await ctx.newPage();await fresh.goto(a.url());await ready(fresh);
        await fresh.locator(".world-manager-button").click();
        await fresh.locator(".world-recovery-notice").filter({hasText:/additional recovery data was kept/}).waitFor();
        assert.equal(await fresh.evaluate(()=>u.species_at(60,82)),1);
        assert.equal(await raw(fresh,peer),truncated);
      }else{
        if(mode==="quota")assert.equal(backup,null);
        const tab=third||z;
        const file=tab.waitForEvent("download");
        await tab.locator(".world-manager-button").click();
        await tab.locator(".world-unsaved-export").click();
        const download=await file;
        const data=JSON.parse(fs.readFileSync(await download.path(),"utf8"));
        const snapshot=data.snapshot;
        assert.equal(snapshot.size,size);
        const bytes=Buffer.from(snapshot.cells,"base64"),x=mode==="third"?140:100;
        assert.equal(bytes[(x*size+82)*4],1);
        assert.equal(await raw(a,main),original);
        assert.equal(await raw(a,peer),backup);
      }
      console.log("PASS",mode,size,"valid original preserved; fallback handled without overwrite");
    }finally{await ctx.close();}
  }
};
