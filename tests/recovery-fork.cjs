const assert=require("node:assert/strict");
const crypto=require("node:crypto");
module.exports=async(b,url)=>{
  for(const size of [300,450])for(const reverse of [false,true]){
    const c=await b.newContext({locale:"en-US",viewport:{width:1200,height:800},serviceWorkers:"block"});
    try{
      const a=await c.newPage(),z=await c.newPage();
      await c.route("**/*",r=>new URL(r.request().url()).origin===new URL(url).origin?r.continue():r.abort());
      const ready=p=>p.waitForFunction(s=>window.UI?.state?.worldStorage?.ready&&u?.width()===s,size);
      await a.goto(url+"?size="+size);await ready(a);
      const identity=()=>UI.state.worldStorage.current;
      const original=await a.evaluate(identity);
      await z.goto(a.url());await ready(z);
      const peer=await z.evaluate(identity);
      assert.equal(peer.id,original.id);
      assert.equal(peer.revision,original.revision);
      const third=await c.newPage();await third.goto(a.url());await ready(third);
      const session=(p,x)=>p.evaluate(x=>{
        u.paint(x,80,1,species.Wall);
        const previous=window.paused;
        window.paused=false;
        try{dispatchEvent(new Event("pagehide"));}finally{window.paused=previous;}
      },x);
      const journal=p=>p.evaluate(k=>localStorage.getItem("sandspiel-recovery:"+k),original.id);
      const ordered=reverse?[[z,110],[a,60]]:[[a,60],[z,110]];
      await session(...ordered[0]);const first=await journal(a);
      await session(...ordered[1]);const base=process.env.SAND_BASELINE==="1";
      const second=base?await journal(a):await a.evaluate(k=>localStorage.getItem("sandspiel-recovery-peer:"+k),original.id);
      if(!base)assert.equal(await journal(a),first);
      assert.ok(first?.length&&second?.length);
      const j1=JSON.parse(first),j2=JSON.parse(second);
      assert.equal(j1.revision,j2.revision);
      assert.equal(j1.revision,original.revision);
      assert.notEqual(j1.writer,j2.writer);
      const points=raw=>{const bytes=Buffer.from(JSON.parse(raw).cells,"base64");return [60,110].map(x=>bytes[(x*size+80)*4]);};
      const one=reverse?[0,1]:[1,0],two=reverse?[1,0]:[0,1];
      assert.deepEqual(points(first),one);assert.deepEqual(points(second),two);
      await session(third,160);
      assert.equal(await journal(a),first,"third writer must not evict original journal");
      assert.equal(await a.evaluate(k=>localStorage.getItem("sandspiel-recovery-peer:"+k),original.id),second);
      await third.waitForFunction(()=>/Two recovery checkpoints|已有两份恢复快照/.test(UI.state.worldStorage.error));
      const recovered=await c.newPage();await recovered.goto(a.url());await ready(recovered);
      const restored=await recovered.evaluate(()=>[u.species_at(60,80),u.species_at(110,80)]);
      assert.deepEqual(restored,base?two:one);
      if(!base){
        const copies=await recovered.evaluate(()=>UI.state.worldStorage.list.filter(w=>w.name.startsWith("Recovered copy: ")));
        assert.equal(copies.length,1);
        const alternate=await c.newPage();
        const target=new URL(recovered.url());target.searchParams.set("world",copies[0].id);
        await alternate.goto(target.toString());await ready(alternate);
        assert.deepEqual(await alternate.evaluate(()=>[u.species_at(60,80),u.species_at(110,80)]),two);
        const retained=await journal(recovered);
        assert.equal(retained,null);
        assert.equal(await recovered.evaluate(k=>localStorage.getItem("sandspiel-recovery-peer:"+k),original.id),null);
        await alternate.reload();await ready(alternate);
        assert.equal(await alternate.evaluate(()=>UI.state.worldStorage.list.filter(w=>w.name.startsWith("Recovered copy: ")).length),1);
      }
      const hash=x=>crypto.createHash("sha256").update(x).digest("hex").slice(0,16);
      console.log(base?"REPRO":"PASSED",size,reverse?"B then A":"A then B","revision",j1.revision,"journal",hash(first),hash(second),"restored",restored.join(","));
    }finally{await c.close();}
  }
};
