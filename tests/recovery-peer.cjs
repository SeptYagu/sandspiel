const assert = require("node:assert/strict");
module.exports = async function checkPeerRecovery(browser, url, baseline = false) {
  const context = await browser.newContext({ locale:"en-US", viewport:{width:1280,height:800} });
  try {
    const older = await context.newPage();
    const newer = await context.newPage();
    const ready = page => page.waitForFunction(() => window.UI?.state.worldStorage.ready && window.u?.width()===300);
    const inspect = page => page.evaluate(() => {
      const meta = UI.state.worldStorage.current;
      const raw = localStorage.getItem("sandspiel-recovery:" + meta.id);
      return {id:meta.id, revision:meta.revision, ticks:u.simulation_ticks(), raw};
    });
    const initialUrl = new URL(url);
    initialUrl.searchParams.set("size","300");
    await older.goto(initialUrl.toString());
    await ready(older);
    const old = await inspect(older);
    await newer.goto(older.url());
    await ready(newer);
    const closeCheckpoint = page => page.evaluate(() => {
      const was = window.paused; window.paused = false;
      try { dispatchEvent(new Event("pagehide")); } finally { window.paused = was; }
    });
    await closeCheckpoint(older);
    const oldJournal = JSON.parse((await inspect(older)).raw);
    assert.equal(oldJournal.revision,old.revision,"old tab did not write its initial checkpoint");
    await newer.evaluate(() => u.tick());
    await newer.locator(".world-manager-button").click();
    await newer.locator(".world-save").click();
    await newer.waitForFunction(rev => UI.state.worldStorage.current.revision > rev, old.revision);
    // Save one additional tick to the close journal without a second IDB save.
    await newer.evaluate(() => {u.paint(100,80,1,species.Wall); u.tick();});
    await closeCheckpoint(newer);
    const next = await inspect(newer);
    assert.ok(next.raw && JSON.parse(next.raw).revision === next.revision);
    assert.equal(JSON.parse(next.raw).ticks,next.ticks);
    assert.ok(next.ticks > old.ticks);
    await closeCheckpoint(older);
    const after = await inspect(older);
    if (baseline) {
      assert.notEqual(after.raw,next.raw,"expected the old pagehide to replace the newer journal");
      assert.equal(JSON.parse(after.raw).revision,old.revision);
      console.log("Existing build: closing rev",old.revision,"replaced the valid rev",next.revision,"journal");
    } else {
      assert.equal(after.raw,next.raw,"old pagehide replaced a newer saved-revision journal");
      const reopened = await context.newPage();
      await reopened.goto(newer.url());
      await ready(reopened);
      const got = await inspect(reopened);
      assert.equal(got.ticks,next.ticks,"newer journal did not recover its additional tick");
      assert.equal(got.revision,next.revision+1,"newer journal recovery did not commit");
      assert.equal(got.raw,null,"accepted journal did not clear");
      assert.ok(await reopened.evaluate(() => u.species_at(100,80)===species.Wall),
        "newer journal did not recover the uncommitted wall edit");
      console.log("Newer journal survives stale tab and restores exact extra tick");
    }
  } finally { await context.close(); }
};
