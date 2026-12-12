const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const source = fs.readFileSync(path.join(__dirname, "../js/dataOverlay.js"), "utf8")
  .replace(/^import .*;$/gm, "")
  .replace(/^export /gm, "");
let redraws = 0;
let resize;
let width = 450;
const context = {
  createImageData: (w, h) => ({ data: new Uint8ClampedArray(w*h*4) }),
  putImageData: () => redraws++,
  setTransform() {}, clearRect() {}, drawImage() {}, stroke() {},
  strokeText() {}, fillText() {},
};
const makeCanvas = () => ({ style: {}, dataset: {}, setAttribute() {}, getContext: () => context });
let overlay;
const sand = {
  parentElement: { appendChild: node => { overlay = node; } },
  getBoundingClientRect: () => ({ width, height: width }),
};
const memory = new ArrayBuffer(24);
const temperatures = new Int16Array(memory, 16, 4);
temperatures.fill(20);
const u = { width: () => 2, height: () => 2, cells: () => 0, temperatures: () => 16, daylight: () => 100 };
const create = vm.runInNewContext(source + "\ncreateDataOverlay", {
  document: { createElement: makeCanvas },
  wasm: { memory: { buffer: memory } },
  Species: { Empty: 0 }, Float32Array,
  Path2D: class { moveTo() {} lineTo() {} },
  ResizeObserver: class { constructor(callback) { resize = callback; } observe(node) { assert.equal(node, sand); } },
});
const draw = create(u, sand);
const reports = [];
const frame = (id, ms, revision) => draw(id, ms, revision, r => reports.push(r));
frame("", 0, 0);
assert.equal(redraws, 0);
frame("temperature", 10, 0);
for (let ms = 11; ms <= 2010; ms++) frame("temperature", ms, 0);
assert.equal(redraws, 1, "unchanged state must never re-scan");
assert.equal(reports[0].max, 20);
temperatures[0] = 80;
frame("temperature", 2011, 1);
assert.equal(reports.at(-1).max, 80);
temperatures[1] = 90;
frame("temperature", 2020, 2);
assert.equal(redraws, 2, "burst edits still throttle contour computation");
frame("temperature", 2261, 2);
assert.equal(reports.at(-1).max, 90, "last pending edit is not dropped");
width = 300;
resize();
assert.equal(overlay.style.width, "300px");
assert.equal(redraws, 3, "resize does not scan simulation");
frame("light", 2262, 2);
assert.equal(overlay.dataset.metric, "light", "metric switch redraws immediately");
frame("", 2263, 2);
assert.equal(overlay.style.display, "none");
frame("temperature", 2264, 2);
assert.equal(overlay.style.display, "block");
assert.equal(reports.at(-1).max, 90);
assert.equal(redraws, 5);
console.log("Pass: revision-driven contour, throttle, resize, layer switching");
