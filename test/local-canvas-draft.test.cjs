const assert = require("node:assert/strict");
const fs = require("node:fs");
const vm = require("node:vm");
const test = require("node:test");
const source = fs.readFileSync(require("node:path").join(__dirname, "../js/local-canvas-draft.js"), "utf8");

const key = "yagu-sand-canvas-v1";
function start(cells, { storage = new Map(), hash = "" } = {}) {
  const listeners = new Map();
  const output = {};
  let paused = false;
  let checkpoints = 0;
  let clock = [];
  class HTMLCanvasElement {}
  const doc = {
    getElementById: () => output,
    createElement: () => output,
    body: { appendChild() {} },
    addEventListener: (name, fn) => listeners.set(name, fn),
  };
  const context = {
    window: {}, document: doc, location: { pathname: "/", hash },
    sessionStorage: { getItem: k => storage.get(k), setItem: (k,v) => storage.set(k,v) },
    setTimeout: fn => clock.push(fn), setInterval() {},
    addEventListener: (name, fn) => listeners.set(name, fn),
    HTMLCanvasElement, btoa, atob, console: { warn() {} },
  };
  vm.runInNewContext(source, context);
  context.window.uzSandDraft({view:()=>cells, width:()=>2, height:()=>1,
    pause:()=>{paused=true}, checkpoint:()=>checkpoints++});
  return { storage, output,
    paint() { listeners.get("pointerdown")({target:new HTMLCanvasElement()}); },
    leave() { listeners.get("pagehide")(); },
    run() { while (clock.length) clock.shift()(); },
    result: () => ({ paused, checkpoints, bootStopped: context.window.stopboot }),
  };
}
test("refresh preserves exact material bytes and deliberately pauses the scene", () => {
  const pixels = Uint8Array.of(1, 0, 4, 255, 4, 7, 0, 77);
  const first=start(pixels);
  first.paint();
  first.leave();
  assert.deepEqual(JSON.parse(first.storage.get(key)), {
    cols:2, rows:1, cells:btoa(String.fromCharCode(...pixels)),
  });
  const restored = new Uint8Array(8);
  const second=start(restored,{storage:first.storage});
  second.run();
  assert.deepEqual(restored,pixels);
  assert.deepEqual(second.result(),{paused:true,checkpoints:1,bootStopped:true});
});
test("a shared URL never overwrites this tab's local draft", () => {
  const previous = JSON.stringify({cols:2,rows:1,cells:"AQIDBAUGBwg="});
  const storage=new Map([[key,previous]]);
  const shared=new Uint8Array(8);
  const game=start(shared,{hash:"#shared-world",storage});
  game.run();
  game.paint();
  game.leave();
  assert.equal(storage.get(key),previous);
  assert.deepEqual(shared,new Uint8Array(8));
});
test("corrupt or wrong-sized storage leaves current canvas intact", () => {
  for(const value of ['{', '{"cols":2,"rows":1,"cells":"???"}', '{"cols":1,"rows":1,"cells":"AA=="}']){
    const board=Uint8Array.of(4,5,6,7,8,9,10,11);
    const game=start(board,{storage:new Map([[key,value]])});
    game.run();
    assert.deepEqual(board,Uint8Array.of(4,5,6,7,8,9,10,11));
    assert.equal(game.result().paused,false);
  }
});