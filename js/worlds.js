import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import { Species } from "../crate/pkg/sandtable";
import { getLanguage } from "./language";
import { validTicks, cleanHistory, restoreObservation, observationSnapshot } from "./ecology";

const DB = "sandspiel-worlds";
const ACTIVE = "sandspiel-active-world";
const LEGACY = "yagu-sand-canvas-v1";
const RECOVERY = "sandspiel-recovery:";
const valid = new Set(Object.values(Species).filter(Number.isInteger));
const tr = (en, zh) => getLanguage() === "zh" ? zh : en;
const id = () => crypto.randomUUID ? crypto.randomUUID() : Date.now().toString(36) + Math.random().toString(36).slice(2);
const writer = id();
let db, current, universe, stopped = false, busy = false, dirty = false, timer, saveTail = Promise.resolve();
let state = { ready: false, list: [], current: null, status: "loading", error: "" };
const listeners = new Set();
function emit(patch) {
  state = { ...state, ...patch };
  listeners.forEach(fn => fn(state));
}
function errorText(e) {
  return e?.message || String(e);
}
function fail(e) {
  emit({ status: "error", error: errorText(e) });
  console.warn("World storage:", e);
}
function getLocal(key) { try { return localStorage.getItem(key); } catch { return null; } }
function setLocal(key, value) { try { localStorage.setItem(key, value); return true; } catch { return false; } }
function removeLocal(key) { try { localStorage.removeItem(key); } catch {} }
function parse(value) { try { return JSON.parse(value || "null"); } catch { return null; } }
function supportedSize(n) { return n === 300 || n === 450; }
function validate(bytes, size) {
  if (!supportedSize(size) || !(bytes instanceof Uint8Array) || bytes.length !== size * size * 4) throw Error("Invalid world size or snapshot length");
  for (let i = 0; i < bytes.length; i += 4) {
    if (!valid.has(bytes[i])) throw Error("Invalid species in snapshot");
    if (bytes[i] === Species.Soil && (bytes[i+1] > 15 || bytes[i+2] > 4)) throw Error("Invalid soil state");
  }
  return bytes;
}
function decode(encoded, size) {
  if (typeof encoded !== "string" || encoded.length > 2e6) throw Error("Invalid snapshot encoding");
  const binary = atob(encoded);
  return validate(Uint8Array.from(binary, c => c.charCodeAt(0)), size);
}
function encode(bytes) {
  let binary = "";
  for (let i = 0; i < bytes.length; i += 24000) binary += String.fromCharCode(...bytes.subarray(i, i + 24000));
  return btoa(binary);
}
function openDB() {
  return new Promise((resolve, reject) => {
    const req = indexedDB.open(DB, 1);
    req.onupgradeneeded = () => {
      req.result.createObjectStore("worlds", { keyPath: "id" });
      req.result.createObjectStore("snapshots", { keyPath: "id" });
    };
    req.onerror = () => reject(req.error);
    req.onblocked = () => reject(Error("Close other game tabs to open world storage"));
    req.onsuccess = () => {
      const d = req.result;
      d.onversionchange = () => d.close();
      resolve(d);
    };
  });
}
// Resolve only after the transaction commits, not merely when a request succeeds.
function transact(stores, mode, run) {
  return new Promise((resolve, reject) => {
    const tx = db.transaction(stores, mode);
    let result, cause;
    tx.oncomplete = () => resolve(result);
    tx.onerror = tx.onabort = () => reject(cause || tx.error || Error("World transaction aborted"));
    const abort = e => { cause = e; try { tx.abort(); } catch {} };
    try { run(tx, value => { result = value; }, abort); }
    catch (e) { abort(e); }
  });
}
function read(store, key) {
  return transact([store], "readonly", (tx, done) => {
    const req = key === undefined ? tx.objectStore(store).getAll() : tx.objectStore(store).get(key);
    req.onsuccess = () => done(req.result);
  });
}
function putNew(name, size, bytes = new Uint8Array(size * size * 4), fixedId = id()) {
  validate(bytes, size);
  const now = Date.now();
  const meta = { id: fixedId, name, size, format: 1, revision: 1, createdAt: now, updatedAt: now, writer };
  return transact(["worlds", "snapshots"], "readwrite", (tx, done) => {
    tx.objectStore("worlds").add(meta);
    tx.objectStore("snapshots").add({ id: meta.id, format: 1, bytes });
    done(meta);
  });
}
function updateSnapshot(meta, bytes, heat = null, expected = meta.revision, updatedAt = Date.now(), owner = writer, format = heat ? 5 : 1, observation = null) {
  return transact(["worlds", "snapshots"], "readwrite", (tx, done, abort) => {
    const store = tx.objectStore("worlds");
    const req = store.get(meta.id);
    req.onsuccess = () => {
      const live = req.result;
      if (!live || live.revision !== expected) {
        abort(Error(tr("World changed in another tab; reload before saving.", "此世界已在其他标签页修改，请重新加载后再保存。")));
        return;
      }
      const next = { ...live, format, revision: live.revision + 1, updatedAt, writer: owner };
      store.put(next);
      tx.objectStore("snapshots").put({ id: meta.id, format, bytes, heat, ...observation });
      done(next);
    };
  });
}
async function refresh() {
  const list = (await read("worlds")).sort((a, b) => a.createdAt - b.createdAt);
  emit({ list, current });
  return list;
}
async function migrate() {
  for (const size of [300, 450]) {
    const keys = [LEGACY + "-" + size + "x" + size, ...(size === 300 ? [LEGACY] : [])];
    let saved;
    try { saved = keys.map(k => parse(sessionStorage.getItem(k))).find(x => x?.cols === size && x?.rows === size); }
    catch { continue; }
    if (!saved) continue;
    const fixedId = "legacy-" + size;
    if (!(await read("worlds", fixedId))) {
      const bytes = decode(saved.cells, size);
      await putNew(tr("Recovered " + size, "恢复世界 " + size), size, bytes, fixedId);
    }
    // Do not discard legacy data until a durable world exists.
    try { keys.forEach(k => sessionStorage.removeItem(k)); } catch {}
  }
}
async function recover(meta) {
  const key = RECOVERY + meta.id;
  const raw = getLocal(key);
  const journal = parse(raw);
  if (!journal) return meta;
  // A journal is valid only for the revision it captured or a subsequent save
  // by the same tab. Never overwrite a newer change from another tab.
  if (journal.at > meta.updatedAt && (journal.revision === meta.revision || journal.writer === meta.writer)) {
    const bytes = decode(journal.cells, meta.size);
    const heat = journal.heat ? decodeHeat(journal.heat, meta.size) : null;
    if (meta.format >= 2 && !heat) throw Error("Recovery snapshot missing thermal state");
    const format=[3,4,5].includes(journal.format) ? journal.format : (heat ? 2 : 1);
    if(format===5&&!validTicks(journal.ticks)) throw Error("Invalid recovery simulation clock");
    const observation=format===5?{ticks:journal.ticks,history:cleanHistory(journal.history,journal.ticks)}:null;
    meta = await updateSnapshot(meta, bytes, heat, meta.revision, journal.at, journal.writer, format, observation);
  }
  if (getLocal(key) === raw) removeLocal(key);
  return meta;
}
export async function prepareWorld(requestedSize) {
  if (location.pathname !== "/" || location.hash) return null;
  try {
    db = await openDB();
    await migrate();
    let list = await refresh();
    const params = new URLSearchParams(location.search);
    const requested = params.get("world");
    let meta = requested ? list.find(w => w.id === requested) : list.find(w => w.id === getLocal(ACTIVE));
    if (!requested && supportedSize(requestedSize) && meta?.size !== requestedSize) meta = list.find(w => w.size === requestedSize);
    if (!meta && !supportedSize(requestedSize)) meta = list.find(w => w.id === "legacy-300") || list.find(w => w.id === "legacy-450") || list[0];
    if (!meta) {
      const size = supportedSize(requestedSize) ? requestedSize : 450;
      meta = await putNew(tr("World " + (list.length + 1), "世界 " + (list.length + 1)), size);
    }
    meta = await recover(meta);
    const snapshot = await read("snapshots", meta.id);
    if (![1, 2, 3, 4, 5].includes(meta.format) || snapshot?.format !== meta.format) throw Error("Unsupported or missing world snapshot");
    if (snapshot.format >= 2) validateHeat(snapshot.heat, meta.size);
    validate(snapshot.bytes, meta.size);
    if (snapshot.format >= 4) for (let i=0;i<snapshot.bytes.length;i+=4) {
      const b=snapshot.bytes;
      if ([Species.Mite,Species.Predator].includes(b[i]) && (b[i+1]>100 || (b[i+2]&15)>4 || (b[i+2]>>4)>14)) throw Error('Invalid animal state');
    }
    if(snapshot.format===5&&!validTicks(snapshot.ticks))throw Error("Invalid simulation clock");
    current = meta;
    setLocal(ACTIVE, meta.id);
    // Keep the current world explicit in the URL so refresh and multiple tabs
    // cannot accidentally select a different world.
    const url = new URL(location.href);
    url.searchParams.set("world", meta.id);
    url.searchParams.set("size", String(meta.size));
    history.replaceState(null, "", url.toString());
    await refresh();
    emit({ ready: true, status: "saved", error: "" });
    return { size: meta.size, bytes: snapshot.bytes, heat: snapshot.heat, format: snapshot.format, ticks:snapshot.ticks, history:cleanHistory(snapshot.history,snapshot.ticks) };
  } catch (e) {
    fail(e);
    // Never silently replace an unreadable persistent world with a blank save.
    return null;
  }
}
function view() { return new Uint8Array(wasm.memory.buffer, universe.cells(), current.size * current.size * 4); }
function capture() { return new Uint8Array(view()); }
function heatView() { return new Int16Array(wasm.memory.buffer, universe.temperatures(), current.size * current.size); }
function captureHeat() { return new Int16Array(heatView()); }
function validateHeat(heat, size) {
  if (!(heat instanceof Int16Array) || heat.length !== size*size || heat.some(t=>t < -100 || t > 1400)) throw Error("Invalid thermal snapshot");
  return heat;
}
function decodeHeat(encoded, size) {
  if (typeof encoded !== "string" || encoded.length > 1e6) throw Error("Invalid thermal encoding");
  const raw = Uint8Array.from(atob(encoded), c=>c.charCodeAt(0));
  if (raw.length !== size*size*2) throw Error("Invalid thermal snapshot length");
  return validateHeat(new Int16Array(raw.buffer), size);
}
function journal() {
  if (!current || !universe || stopped || location.hash || (!dirty && window.paused)) return;
  const key = RECOVERY + current.id;
  try {
    const ok = setLocal(key, JSON.stringify({ format: 5, ...observationSnapshot(universe), revision: current.revision, writer, at: Date.now(), cells: encode(capture()), heat: encode(new Uint8Array(captureHeat().buffer)) }));
    if (!ok) throw Error(tr("Recovery checkpoint could not be stored.", "关闭前的恢复快照保存失败。"));
  } catch (e) { fail(e); }
}
function save(force = false) {
  if (!current || !universe || stopped || location.hash) return Promise.resolve();
  if (!force && !dirty && window.paused) return Promise.resolve();
  const task = saveTail.catch(() => {}).then(async () => {
    if (stopped || location.hash) return;
    const bytes = capture();
    const heat = captureHeat();
    const observation = observationSnapshot(universe);
    dirty = false;
    const key = RECOVERY + current.id;
    const oldJournal = getLocal(key);
    emit({ status: "saving", error: "" });
    try {
      current = await updateSnapshot(current, bytes, heat, current.revision, Date.now(), writer, 5, observation);
      if (getLocal(key) === oldJournal) removeLocal(key);
      emit({ current, status: "saved", error: "" });
    } catch (e) {
      dirty = true;
      fail(e);
      throw e;
    }
  });
  saveTail = task;
  return task;
}
function autoSave() { if (!busy) save().catch(() => {}); }
function mark() { dirty = true; }
export function attachWorld(u, snapshot) {
  if (!snapshot || !current) return false;
  universe = u;
  const dest = view();
  dest.set(snapshot.bytes);
  for (let i = 3; i < dest.length; i += 4) dest[i] = 0;
  if (snapshot.format < 3) { u.migrate_legacy_biology(); dirty = true; }
  if (snapshot.format < 4) { u.migrate_legacy_animals(); dirty = true; }
  restoreObservation(u,snapshot.ticks,snapshot.history);
  if(snapshot.format<5)dirty=true;
  if (snapshot.heat) heatView().set(snapshot.heat);
  else u.initialize_temperatures();
  u.flush_undos();
  u.push_undo();
  window.stopboot = true;
  window.paused = true;
  const canvas = document.getElementById("sand-canvas");
  canvas.addEventListener("pointerdown", mark, true);
  canvas.addEventListener("pointerup", () => { mark(); setTimeout(autoSave, 80); }, true);
  canvas.addEventListener("pointercancel", mark, true);
  document.getElementById("ui").addEventListener("click", mark, true);
  document.addEventListener("paste", mark, true);
  document.addEventListener("keydown", mark, true);
  timer = setInterval(() => { if (!document.hidden) autoSave(); }, 5000);
  addEventListener("pagehide", journal);
  document.addEventListener("visibilitychange", () => { if (document.hidden) { journal(); autoSave(); } });
  return true;
}
function navigate(meta) {
  stopped = true;
  clearInterval(timer);
  setLocal(ACTIVE, meta.id);
  const url = new URL("/", location.origin);
  url.searchParams.set("world", meta.id);
  url.searchParams.set("size", String(meta.size));
  location.assign(url.toString());
}
async function exclusive(fn) {
  if (busy) return;
  busy = true;
  try {
    if (!state.ready) throw Error(tr("World storage unavailable", "世界存档不可用"));
    return await fn();
  } catch (e) { fail(e); throw e; }
  finally { busy = false; }
}
function cleanName(name) {
  const value = String(name || "").trim().slice(0, 60);
  if (!value) throw Error(tr("Enter a world name.", "请输入世界名称。"));
  return value;
}
export const worlds = {
  get state() { return state; },
  subscribe(fn) { listeners.add(fn); return () => listeners.delete(fn); },
  async save() { return exclusive(() => save(true)); },
  async open(worldId) {
    return exclusive(async () => {
      if (worldId === current.id) return;
      await save(true);
      const meta = await read("worlds", worldId);
      if (!meta) throw Error(tr("World not found.", "世界不存在。"));
      navigate(meta);
    });
  },
  async create(name, size) {
    return exclusive(async () => {
      await save(true);
      const meta = await putNew(cleanName(name), size);
      navigate(meta);
    });
  },
  async rename(worldId, name) {
    return exclusive(async () => {
      name = cleanName(name);
      await saveTail.catch(() => {});
      const meta = await transact(["worlds"], "readwrite", (tx, done, abort) => {
        const store = tx.objectStore("worlds"), req = store.get(worldId);
        req.onsuccess = () => {
          if (!req.result) { abort(Error("World not found")); return; }
          const next = { ...req.result, name };
          store.put(next);
          done(next);
        };
      });
      if (worldId === current.id) current = { ...current, name: meta.name };
      await refresh();
    });
  },
  async remove(worldId) {
    return exclusive(async () => {
      if (worldId === current.id) throw Error(tr("Switch to another world first.", "请先切换到其他世界。"));
      await transact(["worlds", "snapshots"], "readwrite", tx => {
        tx.objectStore("worlds").delete(worldId);
        tx.objectStore("snapshots").delete(worldId);
      });
      removeLocal(RECOVERY + worldId);
      await refresh();
    });
  },
  async requestPersistence() {
    try { return !!(navigator.storage?.persist && await navigator.storage.persist()); }
    catch { return false; }
  },
};
