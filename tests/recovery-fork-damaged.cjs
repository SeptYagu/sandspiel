const a=require('node:assert/strict');
module.exports=async(browser,url)=>{
 for(const [size,locale] of [[300,'en-US'],[450,'zh-CN']]){
 const c=await browser.newContext({locale,viewport:{width:size===450?412:1150,height:846},serviceWorkers:'block'});
 await c.addInitScript(()=>{window.paused=true});
 const p=await c.newPage(),q=await c.newPage();
 try{
  const ready=p=>p.waitForFunction(s=>window.UI?.state?.worldStorage?.ready&&u?.width()===s,size,{timeout:15000});
  await p.goto(url+'?size='+size+'&lang='+locale.slice(0,2));await ready(p);
  await q.goto(p.url());await ready(q);
  const id=await p.evaluate(()=>UI.state.worldStorage.current.id);
  const write=(page,x)=>page.evaluate(x=>{u.paint(x,80,1,species.Wall);const before=window.paused;window.paused=false;try{dispatchEvent(new Event('pagehide'))}finally{window.paused=before}},x);
  const key='sandspiel-recovery:'+id,peer='sandspiel-recovery-peer:'+id;
  const read=(page,key)=>page.evaluate(key=>localStorage.getItem(key),key);
  await write(p,65);await write(q,115);
  const raw=await read(p,peer);a(raw);
  const malformed=JSON.stringify({...JSON.parse(await read(p,key)),cells:'bad'});
  await p.evaluate(([key,malformed])=>localStorage.setItem(key,malformed),[key,malformed]);
  const diskA=await c.newPage(),diskB=await c.newPage(),worldUrl=p.url();
  await Promise.all([diskA.goto(worldUrl),diskB.goto(worldUrl)]);await Promise.all([ready(diskA),ready(diskB)]);
  a.equal(await read(diskA,key),malformed);a.equal(await read(diskA,peer),null);
  const idList=()=>UI.state.worldStorage.list.filter(x=>x.id.startsWith('recovered-'));
  const dbCopies=await diskA.evaluate(idList);a.equal(dbCopies.length,1);
  const clone=new URL(worldUrl);clone.searchParams.set('world',dbCopies[0].id);
  await diskB.goto(clone.toString());await ready(diskB);
  a.deepEqual(await diskB.evaluate(()=>[u.species_at(65,80),u.species_at(115,80)]),[0,1]);
  a.equal((await diskB.evaluate(idList)).length,1);
  await diskB.reload();await ready(diskB);a.equal((await diskB.evaluate(idList)).length,1);
  console.log(size,locale,'validated peer recovered once in parallel opens; malformed primary unchanged; recovered copy restores independent wall');
 } finally{await c.close()}
 }
};
