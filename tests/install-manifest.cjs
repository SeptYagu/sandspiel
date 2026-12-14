const assert = require('node:assert/strict');

module.exports = async function checkInstallManifest(browser, url) {
  const page = await browser.newPage();
  try {
    await page.goto(url, {waitUntil: 'domcontentloaded'});
    const origin = new URL(url).origin;
    const links = await page.locator('link[rel~="manifest"]').evaluateAll(
      elements => elements.map(element => element.href)
    );
    assert.deepEqual(links, [new URL('/manifest.json', origin).href]);
    for (const manifestURL of [...links, new URL('/assets/site.webmanifest', origin).href]) {
      const result = await page.evaluate(async manifestURL => {
        const response = await fetch(manifestURL);
        if (!response.ok) throw Error('Missing manifest: ' + response.status);
        const manifest = await response.json();
        const icons = await Promise.all(manifest.icons.map(async icon => {
          const href = new URL(icon.src, response.url);
          if (href.origin !== location.origin) throw Error('Off-origin icon: ' + href);
          const image = new Image();
          image.src = href.href;
          await image.decode();
          return [icon.sizes, icon.type, image.naturalWidth, image.naturalHeight];
        }));
        // A bad configured URL must not be hidden by Chromium's implicit defaults.
        return {
          raw: [manifest.id, manifest.start_url, manifest.scope],
          resolved: [manifest.id, manifest.start_url, manifest.scope].map(
            path => new URL(path, response.url).href
          ),
          icons
        };
      }, manifestURL);
      assert.deepEqual(result.raw, ['/', '/', '/']);
      assert.deepEqual(result.resolved, Array(3).fill(new URL('/', origin).href));
      assert.deepEqual(result.icons, [
        ['192x192', 'image/png', 192, 192],
        ['256x256', 'image/png', 256, 256],
        ['512x512', 'image/png', 512, 512]
      ]);
    }
    console.log('Standalone manifest uses this origin and all three icons decode at their stated dimensions');
  } finally {
    await page.close();
  }
};
