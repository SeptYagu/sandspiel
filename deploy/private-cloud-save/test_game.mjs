// Game-level acceptance for the private cloud saves in the world menu.
//
// Drives the real built game against the real service: game_service.py owns the
// API on loopback and this file serves dist plus the same-origin /save-api/
// proxy, which is what the reverse proxy does in production.
//
//   # Populate dist/ from an exact successful GitHub Actions release.
//   npm install --prefix test --ignore-scripts playwright && npx playwright install chromium
//   node test_game.mjs
//
// Optional: SAND_PW=/path/to/playwright/index.mjs to reuse an existing install.
// Local only; never deploy this file or its node_modules to the device.
import { existsSync } from 'node:fs';
import fs from 'node:fs';
import http from 'node:http';
import path from 'node:path';
import { spawn } from 'node:child_process';
import { fileURLToPath, pathToFileURL } from 'node:url';

const HERE = path.dirname(fileURLToPath(import.meta.url));
const DIST = path.join(HERE, '..', '..', 'dist');
const ORIGIN = 'http://localhost:8099';
const UPSTREAM = 18793;
const PASSWORD = 'isolated local test password';
const ARGS = ['--use-gl=angle', '--use-angle=swiftshader', '--enable-unsafe-swiftshader'];
const MIME = { '.html': 'text/html', '.js': 'text/javascript', '.css': 'text/css', '.wasm': 'application/wasm', '.json': 'application/json', '.png': 'image/png', '.svg': 'image/svg+xml', '.txt': 'text/plain' };
const fail = (msg, extra) => { throw new Error(msg + (extra === undefined ? '' : ' ' + JSON.stringify(extra))); };

const pwPath = process.env.SAND_PW || './test/node_modules/playwright/index.mjs';
const pwUrl = pwPath.startsWith('.')
  ? new URL(pwPath, import.meta.url).href
  : pathToFileURL(path.resolve(pwPath)).href;
const { chromium } = await import(pwUrl);

if (!existsSync(path.join(DIST, 'index.html'))) throw new Error('Materialize the verified prebuilt game first: ' + DIST);

function front() {
  return http.createServer((req, res) => {
    if (req.url.startsWith('/save-api/')) {
      const up = http.request({
        host: '127.0.0.1', port: UPSTREAM, path: req.url, method: req.method,
        headers: req.headers, agent: false,
      }, r => { res.writeHead(r.statusCode, r.headers); r.pipe(res); });
      up.on('error', () => { res.writeHead(502, { 'Content-Type': 'application/json' }); res.end('{"error":"upstream"}'); });
      req.pipe(up);
      return;
    }
    const clean = decodeURIComponent(req.url.split('?')[0]);
    const file = path.join(DIST, clean === '/' ? 'index.html' : clean);
    if (!file.startsWith(DIST) || !existsSync(file) || fs.statSync(file).isDirectory()) {
      res.writeHead(404); res.end('not found'); return;
    }
    res.writeHead(200, {
      'Content-Type': MIME[path.extname(file)] || 'application/octet-stream',
      'Cache-Control': 'no-store',
    });
    fs.createReadStream(file).pipe(res);
  });
}

const ready = p => p.waitForFunction(() => window.u && window.UI && window.UI.state.worldStorage.ready, null, { timeout: 120000 });
const worldId = p => p.evaluate(() => new URL(location.href).searchParams.get('world'));
const cellAt = (p, x, y) => p.evaluate(([x, y]) => window.u.species_at(x, y), [x, y]);
const species = (p, name) => p.evaluate(n => window.species[n], name);
const cloud = p => p.locator('.world-cloud');

async function openGame(browser, viewport, mobile = false) {
  const ctx = await browser.newContext({ viewport, isMobile: mobile, hasTouch: mobile, locale: 'en-US', serviceWorkers: 'block' });
  const page = await ctx.newPage();
  const errors = [];
  page.on('pageerror', e => errors.push(String(e)));
  await page.goto(ORIGIN + '/');
  await ready(page);
  // Software WebGL is expensive and the simulation is irrelevant here.
  await page.evaluate(() => window.UI.pause());
  return { ctx, page, errors };
}

async function openMenu(page) {
  await page.locator('.world-manager-button').click();
  await page.locator('.world-menu').waitFor({ state: 'visible' });
}

async function save(page) {
  await page.locator('.world-save').click();
  await page.waitForFunction(() => window.UI.state.worldStorage.status === 'saved');
}

// The first sign-in costs one 600k-iteration PBKDF2 on the service, so it is
// deliberately given a long window on slow or busy machines.
async function login(page) {
  await cloud(page).getByLabel('云存档密码').waitFor({ timeout: 60000 });
  await cloud(page).getByLabel('云存档密码').fill(PASSWORD);
  await cloud(page).getByRole('button', { name: '登录', exact: true }).click();
  try {
    await cloud(page).getByRole('button', { name: '上传当前世界', exact: true }).waitFor({ timeout: 120000 });
  } catch {
    throw new Error('login stuck: ' + JSON.stringify(await page.evaluate(() => document.querySelector('.world-cloud')?.innerText)));
  }
}

const state = path.join(HERE, 'test', 'state-' + Date.now());
const api = spawn('python', ['game_service.py', state, ORIGIN, String(UPSTREAM)], { cwd: HERE, stdio: ['ignore', 'pipe', 'inherit'] });
const server = front();
let browser;
try {
  await new Promise(r => server.listen(8099, '127.0.0.1', r));
  await new Promise((resolve, reject) => {
    api.stdout.once('data', resolve);
    api.once('exit', code => reject(new Error('game_service.py exited: ' + code)));
  });
  browser = await chromium.launch({ executablePath: process.env.SAND_CHROMIUM || undefined, args: ARGS });

  // ---- device A: paint, save, log in, upload --------------------------------
  let cloudId, remote, savedTicks, savedTemp, captured;
  {
    const { ctx, page: a, errors } = await openGame(browser, { width: 390, height: 844 }, true);
    cloudId = await worldId(a);
    await a.evaluate(() => {
      const u=window.u,s=window.species;
      u.reset();u.restore_simulation_ticks(0);
      for(let dx=-1;dx<=1;dx++)for(let dy=-1;dy<=1;dy++) if(dx||dy)u.paint(130+dx,130+dy,1,s.Wall);
      u.paint(130,130,1,s.Mite);
      for (let i = 0; i < 64; i++) u.tick();
      u.restore_simulation_ticks(2400);
      window.u.paint(100, 100, 3, window.species.Wall);
      window.u.heat_brush(110, 110, 1, 60);
    });
    captured=await a.evaluate(()=>JSON.stringify({age:Array.from(u.life_stage_at(130,130)),random:Array.from(u.simulation_random_state()),weather:Array.from(u.weather_checkpoint())}));
    if(JSON.parse(captured).age.join()!=='2,1')fail('synthetic animal age was not mature',captured);
    savedTicks = await a.evaluate(() => window.u.simulation_ticks());
    savedTemp = await a.evaluate(() => window.u.temperature_at(110, 110));
    const ambient = await a.evaluate(() => window.u.temperature_at(300, 40));
    if (!(savedTicks >= 64)) fail('clock did not advance before upload', savedTicks);
    if (!(savedTemp > ambient + 30)) fail('heated cell was not hot before upload', { savedTemp, ambient });

    await openMenu(a);
    await save(a);
    if (await a.locator('.world-cloud').count() !== 1) fail('cloud section missing from the world menu');
    await login(a);
    await cloud(a).getByRole('button', { name: '上传当前世界', exact: true }).click();
    await cloud(a).getByText('当前世界已同步。', { timeout: 60000 }).waitFor();

    const listed = await a.evaluate(async () => (await fetch('/save-api/worlds', { credentials: 'same-origin' })).json());
    remote = listed.worlds.find(w => w.id === cloudId);
    if (!remote) fail('uploaded world missing on the server', listed);
    if (remote.size !== 450 || remote.format !== 5) fail('stored world has wrong shape', remote);
    const snapshot=await a.evaluate(async id=>(await (await fetch('/save-api/worlds/'+encodeURIComponent(id))).json()).snapshot,cloudId);
    if(typeof snapshot.birth!=='string'||JSON.stringify(snapshot.random)!==JSON.stringify(JSON.parse(captured).random)||
       JSON.stringify(snapshot.weather)!==JSON.stringify(JSON.parse(captured).weather))fail('server dropped a portable checkpoint');
    console.log('upload ok:', remote.id, remote.size + 'x' + remote.size, 'modern content bytes',JSON.stringify(snapshot).length);

    // A local edit must survive a "continue": the pull is refused, not forced.
    await a.evaluate(() => window.u.paint(200, 200, 2, window.species.Water));
    await cloud(a).getByRole('button', { name: '继续', exact: true }).click();
    await cloud(a).getByText('本机版本有改动，没覆盖。你可以另存云端副本。', { timeout: 60000 }).waitFor();
    if (await worldId(a) !== cloudId) fail('a refused pull must not navigate');
    if (await cellAt(a, 200, 200) !== await species(a, 'Water')) fail('refused pull overwrote the local edit');

    // The cloud version stays reachable as a separate local copy.
    await cloud(a).getByRole('button', { name: '另存副本', exact: true }).click();
    await a.waitForFunction(id => new URL(location.href).searchParams.get('world') !== id, cloudId, { timeout: 120000 });
    await ready(a);
    const copyId = await worldId(a);
    if (await cellAt(a, 100, 100) !== await species(a, 'Wall')) fail('copy does not carry the cloud cells');
    if (await cellAt(a, 200, 200) === await species(a, 'Water')) fail('copy inherited the protected local edit');
    if (errors.length) fail('page errors on device A', errors);
    console.log('copy ok:', copyId);
    await ctx.close();
  }

  // ---- device B: fresh storage, log in, restore the same world --------------
  {
    const { ctx, page: b, errors } = await openGame(browser, { width: 1280, height: 800 });
    if (await worldId(b) === cloudId) fail('fresh browser unexpectedly has the cloud world');
    await openMenu(b);
    await login(b);
    await cloud(b).getByRole('button', { name: '继续', exact: true }).first().click();
    await b.waitForFunction(id => new URL(location.href).searchParams.get('world') === id, cloudId, { timeout: 120000 });
    await ready(b);
    await b.evaluate(() => window.UI.pause());
    if (await cellAt(b, 100, 100) !== await species(b, 'Wall')) fail('restored world lost its cells');
    const restoredTemp = await b.evaluate(() => window.u.temperature_at(110, 110));
    if (restoredTemp !== savedTemp) fail('restored world lost its temperature field', { restoredTemp, savedTemp });
    const ticks = await b.evaluate(() => window.u.simulation_ticks());
    if (ticks !== savedTicks) fail('restored world clock mismatch', { ticks, savedTicks });
    const loaded=await b.evaluate(()=>JSON.stringify({age:Array.from(u.life_stage_at(130,130)),random:Array.from(u.simulation_random_state()),weather:Array.from(u.weather_checkpoint())}));
    if(loaded!==captured)fail('age, RNG or weather diverged on the second browser');
    console.log('restore ok: world', cloudId, 'ticks', ticks, 'temp', restoredTemp, 'age/RNG/weather exact');

    await openMenu(b);
    await cloud(b).getByRole('button', { name: '退出', exact: true }).click();
    await cloud(b).getByLabel('云存档密码').waitFor({ timeout: 60000 });
    if (await b.evaluate(async () => (await fetch('/save-api/worlds', { credentials: 'same-origin' })).status) !== 401) fail('logout left the session usable');
    if (errors.length) fail('page errors on device B', errors);
    await ctx.close();
  }

  // ---- device C: signed out, the list stays hidden and unreadable -----------
  {
    const { ctx, page: c } = await openGame(browser, { width: 390, height: 844 }, true);
    await openMenu(c);
    await cloud(c).getByLabel('云存档密码').waitFor({ timeout: 60000 });
    if (await cloud(c).getByText(remote.name, { exact: false }).count() !== 0) fail('signed-out browser can read the world list');
    if (await c.evaluate(async () => (await fetch('/save-api/worlds', { credentials: 'same-origin' })).status) !== 401) fail('signed-out read was not rejected');
    await ctx.close();
  }

  console.log('Browser verified: probe, login, upload, conflict refusal, cloud copy, cross-device restore, logout');
} finally {
  if (browser) await browser.close();
  server.close();
  api.kill();
}
