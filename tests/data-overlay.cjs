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
const u = { width: () => 2, height: () => 2, cells: () => 0, temperatures: () => 16, light_field: () => new Uint8Array([100, 82, 100, 0]) };
const { createDataOverlay: create, traceSquare } = vm.runInNewContext(source + "\n({createDataOverlay, traceSquare})", {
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
assert.equal(reports.at(-1).min, 0);
assert.equal(reports.at(-1).max, 100);
frame("", 2263, 2);
assert.equal(overlay.style.display, "none");
frame("temperature", 2264, 2);
assert.equal(overlay.style.display, "block");
assert.equal(reports.at(-1).max, 90);
assert.equal(redraws, 5);
console.log("Pass: revision-driven contour, throttle, resize, layer switching");

// Shared scratch may contain any coordinates from the preceding square.
const points = new Float64Array(8).fill(999);
const checkSquare = (values, expected) => {
  const commands = [];
  const path = {
    moveTo: (...coords) => commands.push(["M", ...coords]),
    lineTo: (...coords) => commands.push(["L", ...coords]),
  };
  const item = { path };
  const n = traceSquare(item, points, 20, 20, ...values, 0, 100, 100);
  assert.equal(n, expected.length / 2);
  assert.deepEqual(commands, expected);
};
checkSquare([1, -1, -1, -1], [["M",20.5,20],["L",20,20.5]]);
checkSquare([1, -1, 1, -1], [["M",20.5,20],["L",21,20.5],["M",20.5,21],["L",20,20.5]]);
checkSquare([1, -3, 1, -3], [["M",20.25,20],["L",20,20.25],["M",21,20.75],["L",20.75,21]]);
checkSquare([1, 2, 2, 1], []);
console.log("Pass: contour segments, both saddle pairings, and reused scratch");
