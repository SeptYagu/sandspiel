import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import { Species } from "../crate/pkg/sandtable";

const legacyKey = "yagu-sand-canvas-v1";
const valid = new Set(Object.values(Species).filter(Number.isInteger));
const key = (width, height) => `${legacyKey}-${width}x${height}`;
function read(keyName) {
  try { return JSON.parse(sessionStorage.getItem(keyName) || "null"); }
  catch { return null; }
}
export function hasClassicDraft() {
  const saved = read(key(300, 300)) || read(legacyKey);
  return saved?.cols === 300 && saved?.rows === 300;
}
export function installDraft(universe) {
  if (location.pathname !== "/" || location.hash) return false;
  const width = universe.width(), height = universe.height();
  const storageKey = key(width, height);
  const view = () => new Uint8Array(wasm.memory.buffer, universe.cells(), width * height * 4);
  let edited = false;
  const saved = read(storageKey) || (width === 300 && height === 300 ? read(legacyKey) : null);
  if (saved?.cols === width && saved?.rows === height && typeof saved.cells === "string" && saved.cells.length <= 2e6) {
    try {
      const data = atob(saved.cells);
      const dest = view();
      if (data.length !== dest.length) throw Error("Invalid draft length");
      for (let i = 0; i < data.length; i += 4) {
        if (!valid.has(data.charCodeAt(i))) throw Error("Invalid draft species");
      }
      for (let i = 0; i < data.length; i++) dest[i] = i % 4 === 3 ? 0 : data.charCodeAt(i);
      if (![3,4,5].includes(saved.format)) universe.migrate_legacy_biology();
      if (![4,5].includes(saved.format)) universe.migrate_legacy_animals();
      if(saved.format===5&&Number.isInteger(saved.ticks)&&saved.ticks>=0&&saved.ticks<=0xffffffff)universe.restore_simulation_ticks(saved.ticks);
      universe.initialize_temperatures();
      universe.flush_undos();
      universe.push_undo();
      edited = true;
      window.stopboot = true;
      window.paused = true;
      if (window.UI) window.UI.pause();
    } catch (error) { console.warn("Draft restore:", error); }
  }
  let dirty = edited;
  function save(force = false) {
    if (!edited || location.hash || (!force && !dirty)) return;
    try {
      const bytes = view();
      let binary = "";
      for (let i = 0; i < bytes.length; i += 24000) {
        binary += String.fromCharCode(...bytes.subarray(i, i + 24000));
      }
      sessionStorage.setItem(storageKey, JSON.stringify({ format: 5, ticks: universe.simulation_ticks(), cols: width, rows: height, cells: btoa(binary) }));
      dirty = false;
    } catch (error) { console.warn("Draft save:", error); }
  }
  document.getElementById("sand-canvas").addEventListener("pointerdown", () => { edited = true; dirty = true; }, true);
  document.addEventListener("pointerup", () => { if (dirty) setTimeout(() => save(), 80); }, true);
  document.getElementById("ui").addEventListener("click", () => { if (edited) dirty = true; }, true);
  setInterval(() => { if (!document.hidden) save(edited && !window.paused); }, 5000);
  addEventListener("pagehide", () => save(true));
  document.addEventListener("visibilitychange", () => { if (document.hidden) save(true); });
  return edited;
}
