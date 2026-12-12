import assert from 'node:assert/strict';
import chromium from './test/node_modules/@sparticuz/chromium/build/index.js';
import { chromium as pw } from './test/node_modules/playwright/index.mjs';
const b=await pw.launch({executablePath:await chromium.executablePath(),args:chromium.args.filter(x=>x!=="--disable-web-security")});
const origin='http://localhost:18792';
try {
  const a=await b.newContext();
  const p=await a.newPage();
  p.on('console',x=>console.log('console',x.text()));
  await p.goto(origin+'/?first');
  async function login(page){
    await page.getByLabel('云存档密码').fill('demo login for isolated test');
    await page.getByRole('button',{name:'登录',exact:true}).click();
  }
  await login(p);
  await p.getByRole('button',{name:'上传当前世界'}).click();
  await p.getByText('当前世界已同步。').waitFor();
  await p.reload();
  await p.getByText('测试湿地',{exact:false}).waitFor();
  const cok=(await a.cookies()).find(x=>x.name==='__Secure-sandworld');
  assert.equal(cok.httpOnly,true);
  assert.equal(cok.sameSite,'Strict');
  const d=await b.newContext({viewport:{width:390,height:844}, isMobile:true,hasTouch:true});
  const q=await d.newPage();
  await q.goto(origin);
  await q.getByLabel('云存档密码').waitFor();
  assert.equal(await q.getByText('测试湿地',{exact:false}).count(),0);
  await login(q);
  await q.getByRole('button',{name:'继续',exact:true}).click();
  await q.waitForFunction(()=>document.body.dataset.loaded==='150');
  await q.getByRole('button',{name:'退出',exact:true}).click();
  await q.getByLabel('云存档密码').waitFor();
  assert.equal(await q.evaluate(async()=> (await fetch('/save-api/worlds')).status),401);
  console.log('Browser verified: login, refresh keeps session, separate mobile login and same-world restore, logout denies reads');
} finally {await b.close()}
