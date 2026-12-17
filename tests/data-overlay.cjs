const assert = require("node:assert/strict");
const fs = require("node:fs");
const path = require("node:path");
const vm = require("node:vm");

const source = fs.readFileSync(path.join(__dirname, "../js/dataOverlay.js"), "utf8")
  .replace(/^import .*;$/gm, "")
  .replace(/^export /gm, "");
let redraws = 0, contexts = 0, canvases = 0, pixelImages = 0;
let resize;
let width = 450;
const context = {
  createImageData: (w, h) => { pixelImages++; return { data: new Uint8ClampedArray(w*h*4) }; },
  putImageData: () => redraws++,
  setTransform() {}, clearRect() {}, drawImage() {}, stroke() {},
  strokeText() {}, fillText() {},
};
const makeCanvas = () => {
  canvases++;
  return { style: {}, dataset: {}, setAttribute() {}, getContext: () => { contexts++; return context; } };
};
let overlay;
const sand = {
  parentElement: { appendChild: node => { overlay = node; } },
  getBoundingClientRect: () => ({ width, height: width }),
};
const memory = new ArrayBuffer(24);
const temperatures = new Int16Array(memory, 16, 4);
temperatures.fill(20);
const u = { width: () => 2, height: () => 2, cells: () => 0, temperatures: () => 16, light_field: () => new Uint8Array([100, 82, 100, 0]) };
const { createDataOverlay: create, traceSquare, metricById } = vm.runInNewContext(source + "\n({createDataOverlay, traceSquare, metricById})", {
  document: { createElement: makeCanvas },
  wasm: { memory: { buffer: memory } },
  Species: { Empty: 0, Plant:11, TreeRoot:26, TreeStem:27, TreeLeaf:28, Soil:22, Mite:15, Predator:24 }, Float32Array,
  Path2D: class { moveTo() {} lineTo() {} },
  ResizeObserver: class { constructor(callback) { resize = callback; } observe(node) { assert.equal(node, sand); } },
});
const draw = create(u, sand);
const reports = [];
const frame = (id, ms, revision) => draw(id, ms, revision, r => reports.push(r));
frame("", 0, 0);
assert.equal(redraws, 0);
assert.deepEqual([canvases, contexts, pixelImages], [1, 0, 0], "the hidden node must not allocate either backing store");
assert.equal(resize, undefined, "normal sandbox must not subscribe to the inactive layer's resize");
frame("unknown", 5, 0);
assert.deepEqual([canvases, contexts, pixelImages], [1, 0, 0]);
frame("temperature", 10, 0);
assert.deepEqual([canvases, contexts, pixelImages], [2, 2, 1], "first real layer allocates its complete rendering path");
assert.equal(typeof resize, "function");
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
assert.deepEqual([canvases, contexts, pixelImages], [2, 2, 1], "layer switches and reopen must reuse backing stores");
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

for (const [metric, species] of [
  ["plantWater",[11,26,27,28]], ["soilWater",[22,22,22,22]], ["animalWater",[15,24,15,24]],
]) {
  const cells = new Uint8Array(memory,0,16);
  species.forEach((id,i)=>cells.set([id,65,[0,4,5,6][i],0],i*4));
  assert.equal(metricById(metric).hi,6);
  assert.equal(metricById(metric).unit,"/6");
  frame(metric,5000,3);
  assert.deepEqual([reports.at(-1).count,reports.at(-1).min,reports.at(-1).max],[4,0,6]);
}
