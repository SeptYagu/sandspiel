import { BANK_FORMAT, readSharedBed, captureSharedBed, restoreSharedBed } from "./shared-bed-checkpoint.mjs";
import { recoveryFormat } from "./recovery-format.mjs";
import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import { Species, Universe } from "../crate/pkg/sandtable";
import { decodeDraft, guardedDraftKey } from "./draft";
import { validateCells as validate, validateBiology } from "./snapshot-validation";
import { formatBackup, parseBackup, backupFilename, MAX_BACKUP_BYTES } from "./world-backup.mjs";
import { generateFromRecipe, generateNewWorld as generateWorld, parseEvolutionSeed } from "./worldgen-recipe.mjs";
import { terrainPreviewRgba, terrainPreviewSites } from "./terrain-preview.mjs";
import { parseMapRecipe } from "./map-recipe-transfer.mjs";
import { validateRandomCheckpoint } from "./random-checkpoint.mjs";
import { validateBirthObservation, validateGrassGerminations, validateGrassSeedBirths } from "./birth-observation.mjs";
import { DEATH_ROW_WIDTH, validateDeathObservation } from "./death-observation.mjs";
import { validateWeatherCheckpoint } from "./weather-checkpoint.mjs";
import { ageBytes, birthStamps } from "./age-checkpoint.mjs";
import { getLanguage } from "./language";
import { validTicks, cleanHistory, restoreObservation, observationSnapshot, observationHistory } from "./ecology";

const DB = "sandspiel-worlds";
const ACTIVE = "sandspiel-active-world";
const LEGACY = "yagu-sand-canvas-v1";
const RECOVERY = "sandspiel-recovery:";
const RECOVERY_PEER = "sandspiel-recovery-peer:";
const tr = (en, zh) => getLanguage() === "zh" ? zh : en;
const id = () => crypto.randomUUID ? crypto.randomUUID() : Date.now().toString(36) + Math.random().toString(36).slice(2);
const writer = id();
let db, current, universe, stopped = false, busy = false, dirty = false, timer, saveTail = Promise.resolve();
let changeSerial = 0, writing = false, writeStarted = 0;
// Only the active world's rejected value is retained. A replaced journal
// from another tab is not the same record and is handled on the next load.
let rejectedRecovery = null;
function isRejectedRecovery(key, raw) {
  return rejectedRecovery?.key === key && rejectedRecovery.raw === raw;
}
// Never resume writes from an obsolete universe after importing over it.
let frozen = false;
const savedListeners = new Set();
function notifySaved(worldId) {
  for (const fn of savedListeners) { try { fn(worldId); } catch (e) { console.warn("World save listener:", e); } }
}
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
// Read both halves at one revision, even with a concurrent tab writing.
function readWorld(worldId) {
  return transact(["worlds", "snapshots"], "readonly", (tx, done) => {
    const pair = {};
    for (const [store, field] of [["worlds", "meta"], ["snapshots", "snapshot"]]) {
      const req = tx.objectStore(store).get(worldId);
      req.onsuccess = () => { pair[field] = req.result; };
    }
    done(pair);
  });
}
function putNew(name, size, bytes = new Uint8Array(size * size * 4), fixedId = id(), generated = null) {
  validate(bytes, size);
  if (generated) validateHeat(generated.heat, size);
  const openingTicks=generated?.openingTicks??0;
  if (!validTicks(openingTicks)) throw Error("Invalid opening clock");
  const now = Date.now();
  const format = generated ? 5 : 1;
  const meta = { id: fixedId, name, size, format, revision: 1, createdAt: now, updatedAt: now, writer,
    ...(generated ? { terrain: generated.terrain } : {}) };
  return transact(["worlds", "snapshots"], "readwrite", (tx, done) => {
    tx.objectStore("worlds").add(meta);
    tx.objectStore("snapshots").add({ id: meta.id, format, bytes,
      ...(generated ? { heat: generated.heat, ticks: openingTicks, history: [] } : {}) });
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
function sameDraft({meta, snapshot}, draft, size) {
  return meta?.size === size && meta.format === draft.format && snapshot?.format === draft.format &&
    (snapshot.ticks ?? 0) === draft.ticks && snapshot.bytes instanceof Uint8Array &&
    snapshot.bytes.length === draft.bytes.length && snapshot.bytes.every((b,i) => b === draft.bytes[i]) &&
    snapshot.heat instanceof Int16Array && snapshot.heat.length === draft.heat.length &&
    snapshot.heat.every((temperature,i) => temperature === draft.heat[i]) &&
    (draft.animalBirths===undefined ? snapshot.animalBirths===undefined : Array.isArray(snapshot.animalBirths) && snapshot.animalBirths.length===draft.animalBirths.length && draft.animalBirths.every((word,i)=>word===snapshot.animalBirths[i])) &&
    (draft.animalDeaths===undefined ? snapshot.animalDeaths===undefined : Array.isArray(snapshot.animalDeaths) && snapshot.animalDeaths.length===draft.animalDeaths.length && draft.animalDeaths.every((word,i)=>word===snapshot.animalDeaths[i])) &&
    (draft.grassGerminations===undefined ? snapshot.grassGerminations===undefined : Array.isArray(snapshot.grassGerminations) && snapshot.grassGerminations.length===draft.grassGerminations.length && draft.grassGerminations.every((word,i)=>word===snapshot.grassGerminations[i])) &&
    (draft.grassSeedBirths===undefined ? snapshot.grassSeedBirths===undefined : Array.isArray(snapshot.grassSeedBirths) && snapshot.grassSeedBirths.length===draft.grassSeedBirths.length && draft.grassSeedBirths.every((word,i)=>word===snapshot.grassSeedBirths[i])) &&
    (draft.sharedBed===undefined ? snapshot.sharedBed===undefined : Array.isArray(snapshot.sharedBed) && snapshot.sharedBed.length===draft.sharedBed.length && draft.sharedBed.every((word,i)=>word===snapshot.sharedBed[i]));
}

async function migrateDraft(key, size) {
  const raw = sessionStorage.getItem(key);
  if (!raw) return;
  const draft = decodeDraft(JSON.parse(raw), size);
  const base = "legacy-" + size;
  // Compare the full migrated data, including regenerated temperature,
  // before discarding the only remaining readable legacy draft.
  const temp = Universe.new(size, size);
  try {
    new Uint8Array(wasm.memory.buffer, temp.cells(), draft.bytes.length).set(draft.bytes);
    temp.initialize_temperatures();
    draft.heat = validateHeat(new Int16Array(wasm.memory.buffer, temp.temperatures(), size * size).slice(),size);
  } finally { temp.free(); }
  // Retrying after a crash must not clone a verified copy. A damaged
  // previous migration is kept unchanged; it is not a readable duplicate.
  const candidates = (await read("worlds")).filter(w => w.id === base || w.id.startsWith(base + "-"));
  let found = false;
  for (const entry of candidates) {
    if (sameDraft(await readWorld(entry.id), draft, size)) { found = true; break; }
  }
  if (!found) {
    const worldId = candidates.length ? base + "-" + id() : base;
    const now = Date.now();
    const label = key === guardedDraftKey(size,size)
      ? tr("Recovered separate draft ", "恢复的独立草稿 ")
      : tr("Recovered draft ", "恢复草稿 ");
    const meta = { id:worldId, name:label + size,
      size, format:draft.format, revision:1, createdAt:now, updatedAt:now, writer };
    await transact(["worlds","snapshots"], "readwrite", tx => {
      tx.objectStore("worlds").add(meta);
      tx.objectStore("snapshots").add({id:worldId, ...draft, history:[]});
    });
    if (!sameDraft(await readWorld(worldId), draft, size)) throw Error("Draft verification failed");
  }
  if (sessionStorage.getItem(key) === raw) sessionStorage.removeItem(key);
}

async function migrate() {
  for (const size of [300, 450]) {
    const keys = [LEGACY + "-" + size + "x" + size, guardedDraftKey(size,size), ...(size === 300 ? [LEGACY] : [])];
    for (const key of keys) {
      try { await migrateDraft(key, size); }
      catch (error) { console.warn("Retained unreadable or unsaved draft:", key, error.message); }
    }
  }
}
function decodeRecovery(journal, meta) {
    if (!journal) throw Error("Unreadable recovery journal");
    // Validate even stale-looking journals before removing them. A damaged
    // checkpoint is retained, not treated as a redundant copy.
    const format = recoveryFormat(journal.format, typeof journal.heat === "string" && !!journal.heat, meta.format);
    const bytes = decode(journal.cells, meta.size);
    const heat = journal.heat ? decodeHeat(journal.heat, meta.size) : null;
    validateBiology(bytes, format);
    const bank=readSharedBed(format,journal.sharedBed,meta.size);
    if (format >= 5 && !validTicks(journal.ticks)) throw Error("Invalid recovery simulation clock");
    const observation = format >= 5 ? {ticks:journal.ticks,history:cleanHistory(journal.history,journal.ticks)} : null;
    if(bank!==undefined)observation.sharedBed=bank;
    if (observation && journal.random !== undefined) observation.random = validateRandomCheckpoint(journal.random);
    if (observation && journal.birth !== undefined) observation.birth = decodeBirth(journal.birth,meta.size);
    if (observation && journal.weather !== undefined) observation.weather = validateWeatherCheckpoint(journal.weather,meta.size);
    if (observation && journal.grassGerminations !== undefined) observation.grassGerminations = validateGrassGerminations(journal.grassGerminations,journal.ticks);
    if (observation && journal.grassSeedBirths !== undefined) observation.grassSeedBirths = validateGrassSeedBirths(journal.grassSeedBirths,journal.ticks);
    if (observation && journal.animalBirths !== undefined) observation.animalBirths = validateBirthObservation(journal.animalBirths,journal.ticks);
    if (observation && journal.animalDeaths !== undefined) observation.animalDeaths = validateDeathObservation(journal.animalDeaths,journal.ticks);
    return {format,bytes,heat,observation};
}

async function recoveredPeer(meta) {
  const key=RECOVERY_PEER+meta.id, raw=getLocal(key);
  if(raw===null)return;
  try {
    const record=parse(raw);
    if(!record||![5,BANK_FORMAT].includes(record.format)||!Number.isSafeInteger(record.revision)||record.revision<1||
        record.revision>meta.revision||typeof record.writer!=="string"||
        !/^[a-z0-9-]{1,100}$/i.test(record.writer))throw Error("Unknown peer checkpoint");
    const {format,bytes,heat,observation}=decodeRecovery(record,meta);
    // Retrying after a crash or two concurrent reopenings must not make a second copy.
    const digest=new Uint8Array(await crypto.subtle.digest("SHA-256",new TextEncoder().encode(raw)));
    const peerId="recovered-"+Array.from(digest,n=>n.toString(16).padStart(2,"0")).join("");
    const createdAt=Date.now();
    const name=tr("Recovered copy: ", "恢复副本：")+meta.name;
    await transact(["worlds","snapshots"],"readwrite",(tx,done)=>{
      const store=tx.objectStore("worlds");
      const req=store.get(peerId);
      req.onsuccess=()=>{
        if(!req.result){
          store.add({id:peerId,name:name.slice(0,80),size:meta.size,format,revision:1,
            createdAt,updatedAt:createdAt,writer,...(meta.terrain?{terrain:meta.terrain}:{})});
          tx.objectStore("snapshots").add({id:peerId,format,bytes,heat,...observation});
        }
        done();
      };
    });
    if(getLocal(key)===raw)removeLocal(key);
  } catch(error) {
    console.warn("Retained unreadable or unsaved peer recovery journal:",error.message);
  }
}

function recoveryApplies(journal,meta) {
  return journal.at > meta.updatedAt && (journal.revision === meta.revision || journal.writer === meta.writer);
}

async function recover(meta) {
  const key = RECOVERY + meta.id;
  const raw = getLocal(key);
  rejectedRecovery = null;
  if (raw === null) { await recoveredPeer(meta);return meta; }
  const journal = parse(raw);
  let format, bytes, heat, observation;
  try {
    ({format,bytes,heat,observation}=decodeRecovery(journal,meta));
  } catch (error) {
    rejectedRecovery = { key, raw };
    console.warn("Retained invalid world recovery journal:", error.message);
    await recoveredPeer(meta);
    return meta;
  }
  // A journal is valid only for the revision it captured or a subsequent save
  // by the same tab. Never overwrite a newer change from another tab.
  if (recoveryApplies(journal,meta)) {
    meta = await updateSnapshot(meta, bytes, heat, meta.revision, journal.at, journal.writer, format, observation);
  }
  if (getLocal(key) === raw) removeLocal(key);
  await recoveredPeer(meta);
  return meta;
}
function snapshotForOpen(meta,snapshot) {
  if (!meta || ![1, 2, 3, 4, 5, BANK_FORMAT].includes(meta.format) || snapshot?.format !== meta.format) throw Error("Unsupported or missing world snapshot");
  if (snapshot.format >= 2) validateHeat(snapshot.heat, meta.size);
  validate(snapshot.bytes, meta.size);
  validateBiology(snapshot.bytes, snapshot.format);
  const bank=readSharedBed(snapshot.format,snapshot.sharedBed,meta.size);
  if(snapshot.format>=5&&!validTicks(snapshot.ticks))throw Error("Invalid simulation clock");
  const random=snapshot.random===undefined?undefined:validateRandomCheckpoint(snapshot.random);
  const birth=snapshot.birth===undefined?undefined:validateBirth(snapshot.birth,meta.size);
  const weather=snapshot.weather===undefined?undefined:validateWeatherCheckpoint(snapshot.weather,meta.size);
  const grassGerminations=validateGrassGerminations(snapshot.grassGerminations,snapshot.ticks);
  const grassSeedBirths=validateGrassSeedBirths(snapshot.grassSeedBirths,snapshot.ticks);
  const animalBirths=validateBirthObservation(snapshot.animalBirths,snapshot.ticks);
  const animalDeaths=validateDeathObservation(snapshot.animalDeaths,snapshot.ticks);
  return { size: meta.size, bytes: snapshot.bytes, heat: snapshot.heat, format: snapshot.format, ticks:snapshot.ticks, history:cleanHistory(snapshot.history,snapshot.ticks), random, birth, weather, animalBirths, animalDeaths, grassGerminations, grassSeedBirths, sharedBed:bank };
}

// Check an inactive world without promoting a checkpoint, touching the
// current world, or consuming the other tab's recovery data. A recoverable
// world still takes the usual prepareWorld path after explicit navigation.
function canOpenInactive(meta,snapshot) {
  try { snapshotForOpen(meta,snapshot); return true; }
  catch { /* A newer applicable journal may supply the entire snapshot. */ }
  if(!meta)return false;
  const journal=parse(getLocal(RECOVERY + meta.id));
  if(!journal || !recoveryApplies(journal,meta))return false;
  try { decodeRecovery(journal,meta); return true; }
  catch { return false; }
}

export async function prepareWorld(requestedSize) {
  if (location.pathname !== "/" || location.hash) return null;
  let failedWorldId = null;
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
    failedWorldId = meta.id;
    meta = await recover(meta);
    const pair = await readWorld(meta.id);
    meta = pair.meta;
    const snapshot = pair.snapshot;
    const prepared = snapshotForOpen(meta, snapshot);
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
    return prepared;
  } catch (e) {
    emit({ failedWorldId });
    fail(e);
    // Never silently replace an unreadable persistent world with a blank save.
    return null;
  }
}
function view() { return new Uint8Array(wasm.memory.buffer, universe.cells(), current.size * current.size * 4); }
function capture() { return new Uint8Array(view()); }
function heatView() { return new Int16Array(wasm.memory.buffer, universe.temperatures(), current.size * current.size); }
function captureHeat() { return new Int16Array(heatView()); }
function birthView() { return new Uint16Array(wasm.memory.buffer, universe.birth_stamps(), current.size*current.size); }
function validateBirth(stamps,size) {
  if(!(stamps instanceof Uint16Array)||stamps.length!==size*size)throw Error("Invalid birth stamp length");
  return stamps;
}
function decodeBirth(encoded,size) {
  if(typeof encoded!=="string"||encoded.length!==4*Math.ceil(size*size*2/3))throw Error("Invalid birth encoding");
  return birthStamps(Uint8Array.from(atob(encoded),c=>c.charCodeAt(0)),size);
}

function validateHeat(heat, size) {
  if (!(heat instanceof Int16Array) || heat.length !== size*size) throw Error("Invalid thermal snapshot");
  for (let i=0;i<heat.length;i++) {
    if (heat[i] < -100 || heat[i] > 1400) throw Error("Invalid thermal snapshot");
  }
  return heat;
}
function decodeHeat(encoded, size) {
  if (typeof encoded !== "string" || encoded.length > 1e6) throw Error("Invalid thermal encoding");
  const raw = Uint8Array.from(atob(encoded), c=>c.charCodeAt(0));
  if (raw.length !== size*size*2) throw Error("Invalid thermal snapshot length");
  return validateHeat(new Int16Array(raw.buffer), size);
}
function checkpoint(visibleObservation = null) {
  return {...captureSharedBed(universe,current.size),...(visibleObservation ?? observationSnapshot(universe)), random:Array.from(universe.simulation_random_state()), birth:new Uint16Array(birthView()),
    weather:Array.from(universe.weather_checkpoint()),grassGerminations:Array.from(universe.grass_germination_observation()),grassSeedBirths:Array.from(universe.grass_seed_birth_observation()),animalBirths:Array.from(universe.animal_birth_observation()),animalDeaths:Array.from(universe.animal_death_observation())};
}
// Read the single visible checkpoint synchronously. Unlike a save, this
// never forces a census row, opens a database transaction or notifies sync.
function captureVisibleWorld() {
  const bytes=capture(), heat=captureHeat();
  const ticks=universe.simulation_ticks();
  const obs=checkpoint({ticks,history:observationHistory()});
  if(universe.simulation_ticks()!==ticks)throw Error("World advanced during capture");
  return {format:obs.sharedBed?BANK_FORMAT:5,bytes,heat,...obs};
}
function journal() {
  if (!current || !universe || stopped || frozen || location.hash || (!dirty && !writing && window.paused)) return;
  const key = RECOVERY + current.id;
  try {
    const old=getLocal(key);
    let target=key;
    if (isRejectedRecovery(key, old)) throw Error(tr("Preserved a damaged recovery checkpoint.", "已保留损坏的恢复快照。"));
    if(old){
      const previous=parse(old);
      if(!previous)throw Error("Preserved unreadable recovery journal");
      // A tab running an older build may still save the current world to
      // IndexedDB, but it must not overwrite a journal it cannot interpret.
      recoveryFormat(previous.format,typeof previous.heat==="string" && !!previous.heat,current.format);
      // Checkpoint freshness follows the committed revision, not pagehide
      // order: a stale tab must not replace a newer tab's pending changes.
      if (Number.isSafeInteger(previous.revision) && previous.revision > current.revision) {
        throw Error(tr("A newer tab already has a recovery checkpoint. Reload before saving.",
                       "较新的标签页已有恢复快照，请重新加载后再保存。"));
      }
      if(previous.revision===current.revision&&previous.writer!==writer){
        target=RECOVERY_PEER+current.id;
        const conflict=getLocal(target);
        const retained=parse(conflict);
        if(conflict!==null&&(!retained||retained.revision!==current.revision||retained.writer!==writer)){
          throw Error(tr("Two recovery checkpoints are already retained.", "已有两份恢复快照，不能再自动保存。"));
        }
      }
    }
    const {birth,...state}=checkpoint();
    // A format-5 reader must reject a live bank. A newer journal for a
    // committed v6 world may legitimately describe its last seed disappearing.
    const format=state.sharedBed || current.format===BANK_FORMAT ? BANK_FORMAT : 5;
    if(format===BANK_FORMAT && !state.sharedBed)state.sharedBed=[];
    const ok = setLocal(target, JSON.stringify({ format, ...state, birth:encode(ageBytes(birth)), revision: current.revision, writer, at: Math.max(Date.now(), current.updatedAt + 1, writeStarted + 1), cells: encode(capture()), heat: encode(new Uint8Array(captureHeat().buffer)) }));
    if (!ok) throw Error(tr("Recovery checkpoint could not be stored.", "关闭前的恢复快照保存失败。"));
  } catch (e) { fail(e); }
}
function save(force = false) {
  if (!current || !universe || stopped || frozen || location.hash) return Promise.resolve();
  if (!force && !dirty && window.paused) return Promise.resolve();
  const task = saveTail.catch(() => {}).then(async () => {
    if (stopped || frozen || location.hash) return;
    if (!force && !dirty && window.paused) return;
    const serial = changeSerial;
    const bytes = capture();
    const heat = captureHeat();
    const observation = checkpoint();
    const key = RECOVERY + current.id;
    const oldJournal = getLocal(key);
    const ownJournal = oldJournal && !isRejectedRecovery(key, oldJournal) && parse(oldJournal)?.writer === writer;
    writeStarted = Date.now();
    writing = true;
    try {
      emit({ status: "saving", error: "" });
      validate(bytes, current.size);
      validateBiology(bytes, 5);
      validateHeat(heat, current.size);
      current = await updateSnapshot(current, bytes, heat, current.revision, writeStarted, writer, observation.sharedBed ? BANK_FORMAT : 5, observation);
      // A change made during the transaction still needs its own checkpoint.
      dirty = changeSerial !== serial;
      if (ownJournal && getLocal(key) === oldJournal) removeLocal(key);
      emit({ current, status: "saved", error: "" });
      notifySaved(current.id);
    } catch (e) {
      dirty = true;
      fail(e);
      throw e;
    } finally { writing = false; }
  });
  saveTail = task;
  return task;
}
function autoSave() { if (!busy) save().catch(() => {}); }
export function markWorldChanged() {
  if (!current || frozen || stopped) return;
  changeSerial++;
  dirty = true;
}
function startAutosave() {
  clearInterval(timer);
  timer = setInterval(() => { if (!document.hidden) autoSave(); }, 5000);
}
export function attachWorld(u, snapshot) {
  if (!snapshot || !current) return false;
  universe = u;
  restoreSharedBed(u,readSharedBed(snapshot.format,snapshot.sharedBed,current.size));
  const dest = view();
  dest.set(snapshot.bytes);
  if (!snapshot.random) for (let i = 3; i < dest.length; i += 4) dest[i] = 0;
  if (snapshot.format < 3) { u.migrate_legacy_biology(); dirty = true; }
  if (snapshot.format < 4) { u.migrate_legacy_animals(); dirty = true; }
  if (Number.isInteger(current.terrain?.simulationSeed)) u.seed_initial_simulation(current.terrain.simulationSeed);
  restoreObservation(u,snapshot.ticks,snapshot.history);
  if(snapshot.grassGerminations&&!u.restore_grass_germination_observation(Uint32Array.from(snapshot.grassGerminations)))throw Error("Invalid grass germination observation");
  if(snapshot.grassSeedBirths&&!u.restore_grass_seed_birth_observation(Uint32Array.from(snapshot.grassSeedBirths)))throw Error("Invalid grass seed birth observation");
  if(snapshot.animalBirths&&!u.restore_animal_birth_observation(Uint32Array.from(snapshot.animalBirths)))throw Error("Invalid animal birth observation");
  if(snapshot.animalDeaths&&!u.restore_animal_death_observation(Uint32Array.from(snapshot.animalDeaths)))throw Error("Invalid animal death observation");
  if(snapshot.random)u.restore_simulation_random_state(...snapshot.random);
  if(snapshot.birth)birthView().set(snapshot.birth);
  if(snapshot.weather&&!u.restore_weather_checkpoint(Int32Array.from(snapshot.weather)))throw Error("Invalid weather checkpoint");
  if(snapshot.format<5)dirty=true;
  if (snapshot.heat) heatView().set(snapshot.heat);
  else u.initialize_temperatures();
  // Loading a saved world is not an edit. The next real paint or clear
  // creates its own pre-edit checkpoint (including the observation rows).
  u.flush_undos();
  window.stopboot = true;
  window.paused = true;
  const canvas = document.getElementById("sand-canvas");
  // Only simulation and editing commands mark the world dirty. Pointer
  // release just shortens the delay after a real edit.
  const finish = () => { if (dirty) setTimeout(autoSave, 80); };
  canvas.addEventListener("pointerup", finish);
  canvas.addEventListener("pointercancel", finish);
  startAutosave();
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
  // A different tab may have changed the shared storage preference.
  url.searchParams.set("lang", getLanguage());
  location.assign(url.toString());
}
async function exclusive(fn) {
  if (busy) return;
  busy = true;
  try {
    if (frozen || stopped) throw Error(tr("Reload this world before editing.", "请重新加载世界后再编辑。"));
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
function openingTerrain(size,options) {
  if(!options?.environment)return null;
  const typed=String(options.seed ?? "").trim();
  if(typed.length>80)throw Error(tr("Enter at most 80 characters for the seed.", "地图种子最多 80 个字符。"));
  let evolutionSeed;
  try { evolutionSeed=parseEvolutionSeed(options.evolutionSeed); }
  catch { throw Error(tr(
    "Enter an evolution seed from 0 to 4294967295, or leave it blank.",
    "演化种子请输入 0 到 4294967295 之间的整数，或留空。")); }
  return generateWorld(size,typed||id(),options.environment,Species,options.startSeason ?? "spring",evolutionSeed,options.noStartingSeeds ?? false,options.wetShore ?? false);
}
// A failed renderer must not run world creation, draft migration or autosave.
// Recovery reads the committed pair. Older records are upgraded in a scratch
// universe, never in the stored snapshot or in the running world.
export async function recoveryList() {
  if (!db) db=await openDB();
  return read("worlds");
}
export async function saveBeforeRecovery() {
  if(dirty) await save();
  await saveTail;
}
export async function savedBackup(worldId) {
  let {meta,snapshot}=await readWorld(worldId);
  if(!meta || !snapshot || snapshot.format!==meta.format) throw Error("Missing snapshot");
  readSharedBed(snapshot.format,snapshot.sharedBed,meta.size);
  if([1,2,3,4].includes(meta.format)){
    const size=meta.size;
    const cells=validate(snapshot.bytes,size);
    validateBiology(cells,meta.format);
    if(meta.format>=2 || snapshot.heat) validateHeat(snapshot.heat,size);
    const copy=Universe.new(size,size);
    try {
      const grid=new Uint8Array(wasm.memory.buffer,copy.cells(),cells.length);
      grid.set(cells);
      if(!snapshot.random)for(let i=3;i<grid.length;i+=4)grid[i]=0;
      if(meta.format<3)copy.migrate_legacy_biology();
      if(meta.format<4)copy.migrate_legacy_animals();
      if(!snapshot.heat)copy.initialize_temperatures();
      snapshot={...snapshot,format:5,ticks:snapshot.ticks??0,history:snapshot.history??[],
        bytes:new Uint8Array(wasm.memory.buffer,copy.cells(),cells.length).slice(),
        heat:snapshot.heat || new Int16Array(wasm.memory.buffer,copy.temperatures(),size*size).slice()};
      meta={...meta,format:5};
    } finally {copy.free();}
  }
  return formatPortableBackup(meta,snapshot);
}
function formatPortableBackup(meta,snapshot) {
  const data=portableSnapshot(meta,snapshot);
  if(!data) throw Error(tr("This world could not be exported.", "无法导出这个世界。"));
  if(snapshot.random!==undefined)data.random=validateRandomCheckpoint(snapshot.random);
  if(snapshot.birth!==undefined)data.birth=encode(ageBytes(validateBirth(snapshot.birth,meta.size)));
  if(snapshot.weather!==undefined)data.weather=validateWeatherCheckpoint(snapshot.weather,meta.size);
  if(snapshot.grassGerminations!==undefined)data.grassGerminations=validateGrassGerminations(snapshot.grassGerminations,snapshot.ticks);
  if(snapshot.grassSeedBirths!==undefined)data.grassSeedBirths=validateGrassSeedBirths(snapshot.grassSeedBirths,snapshot.ticks);
  if(snapshot.animalBirths!==undefined)data.animalBirths=validateBirthObservation(snapshot.animalBirths,snapshot.ticks);
  if(snapshot.animalDeaths!==undefined)data.animalDeaths=validateDeathObservation(snapshot.animalDeaths,snapshot.ticks);
  return {filename:backupFilename(meta.name),text:formatBackup(meta.name,data,meta.terrain)};
}

export const worlds = {
  get state() { return state; },
  subscribe(fn) { listeners.add(fn); return () => listeners.delete(fn); },
  async save() { return exclusive(() => save(true)); },
  async openAvailable(worldId) {
    // No saving, recovery-log promotion or other writes in this path:
    // only navigate after the player explicitly selects a readable world.
    if(busy||stopped||state.ready||!db||!state.failedWorldId||
       worldId===state.failedWorldId||!state.list.some(meta=>meta.id===worldId))return;
    busy=true;
    try {
      const {meta,snapshot}=await readWorld(worldId);
      snapshotForOpen(meta,snapshot);
      navigate(meta);
    }catch{
      throw Error(tr("This saved world could not be opened. No save was changed.","无法打开这个世界，已有存档没有被改动。"));
    }finally{busy=false;}
  },
  async open(worldId) {
    const rejected=await exclusive(async () => {
      if (worldId === current.id) return;
      const {meta,snapshot}=await readWorld(worldId);
      if (!meta) return tr("World not found.", "世界不存在。");
      if (!canOpenInactive(meta,snapshot))return tr(
        "This saved world could not be opened. The current world is still open.",
        "无法打开这个世界，当前世界仍保持打开。");
      await save(true);
      navigate(meta);
    });
    // Report a target-specific problem in the dialog without marking the
    // healthy active world's storage as failed.
    if(rejected)throw Error(rejected);
  },
  previewTerrain(size,options) {
    const opening=openingTerrain(size,options);
    if(!opening)return null;
    // No database, active universe, simulation draw, save or sync.
    return {size,terrain:opening.terrain,ledger:opening.ledger,
      pixels:terrainPreviewRgba(size,opening.cells,Species),
      sites:terrainPreviewSites(size,opening.cells,opening.heat,Species)};
  },
  async create(name, size, options = null) {
    return exclusive(async () => {
      const title = cleanName(name);
      const terrain=openingTerrain(size,options);
      await save(true);
      const meta = terrain ? await putNew(title, size, terrain.cells, id(), terrain) : await putNew(title, size);
      navigate(meta);
    });
  },
  async rebuildFromRecipe(name, text) {
    // Reject unrecognized recipes before taking the storage writing path.
    let recipe;
    try { recipe = parseMapRecipe(text); }
    catch { throw Error(tr("Invalid or unsupported map recipe. No save was changed.", "地图配方无效或版本不受支持；未改动已有存档。")); }
    const title = cleanName(name);
    return exclusive(async () => {
      const generated = generateFromRecipe(recipe.size, recipe, Species);
      await save();
      // New key and atomic add only: the source can remain edited and need not be open.
      const meta = await putNew(title, recipe.size, generated.cells, id(), generated);
      navigate(meta);
    });
  },
  async importSVG(bytes, expectedId) {
    return exclusive(async () => {
      if (current.id !== expectedId || location.hash || location.pathname !== "/") return;
      const size = current.size;
      validate(bytes, size);
      // Keep the active world and its undo history intact. A fresh legacy
      // snapshot runs through the same biological initialization as old art.
      const created = await putNew(tr("SVG import", "SVG 导入"), size, bytes);
      await refresh();
      return created;
    });
  },
  async copyCurrentProgress(expectedId) {
    const result=await exclusive(async()=>{
      if(!current || !universe || current.id!==expectedId || location.hash || location.pathname!=="/")return;
      let created;
      try {
        // No call to save(), no forced census, and no asynchronous boundary
        // before the full copy is captured from the running world.
        const source=current;
        const size=source.size;
        const live=captureVisibleWorld();
        const rootName=tr("copy","副本");
        const names=new Set(state.list.map(x=>x.name));
        let title, i=0;
        do {
          i++;
          const suffix=" · "+rootName+(i===1?"":" "+i);
          title=source.name.slice(0,60-suffix.length).trimEnd()+suffix;
        } while(names.has(title));
        const now=Date.now();
        const meta={id:id(),name:title,size,format:live.format,revision:1,createdAt:now,updatedAt:now,writer,
          ...(source.terrain?{terrain:{...source.terrain}}:{})};
        const checked=snapshotForOpen(meta,live);
        const {size:checkedSize,...snapshot}=checked;
        if(checkedSize!==size)throw Error("Copied world size differs");
        const data=Object.fromEntries(Object.entries(snapshot).filter(([,v])=>v!==undefined));
        created=await transact(["worlds","snapshots"],"readwrite",(tx,done)=>{
          // add, never put: neither a new-ID collision nor a failed write
          // may modify the original, or leave half an entry in the list.
          tx.objectStore("worlds").add(meta);
          tx.objectStore("snapshots").add({id:meta.id,...data});
          done(meta);
        });
      } catch (e) {
        return {failed:true};
      }
      // A refresh failure occurs after a durable commit. Do not report that no
      // copy exists or prompt a second creation that would duplicate it.
      let listed=true;
      try {await refresh();} catch {listed=false;}
      return {created,listed};
    });
    if(result?.failed)throw Error(tr("The copy could not be saved. The original world was not changed.",
                                    "副本未保存，原世界没有改动。"));
    return result;
  },
  async exportBackup(expectedId=current?.id) {
    return exclusive(() => {
      if(!current || !universe || stopped || frozen || current.id!==expectedId ||
         location.hash || location.pathname!=="/") {
        throw Error(tr("The displayed world changed or is unavailable. Reopen it to export.",
                       "当前世界已变更或无法读取，请重新打开后再导出。"));
      }
      const live=captureVisibleWorld();
      return formatPortableBackup({...current,format:live.format},live);
    });
  },
  async importBackup(file) {
    return exclusive(async () => {
      if(!file || !Number.isInteger(file.size) || file.size<1 || file.size>MAX_BACKUP_BYTES) {
        throw Error(tr("The backup must be smaller than 3 MiB.", "请选择不超过 3 MiB 的世界备份。"));
      }
      let clean, bytes, heat, observation, random, birth, weather, animalBirths, animalDeaths, sharedBed, grassGerminations, grassSeedBirths;
      try {
        clean=parseBackup(await file.text());
        const incoming=clean.snapshot;
        if(![CLOUD_FORMAT,BANK_FORMAT].includes(incoming.format) || !supportedSize(incoming.size) || !validTicks(incoming.ticks)) {
          throw Error("Unsupported snapshot format");
        }
        sharedBed=readSharedBed(incoming.format,incoming.sharedBed,incoming.size);
        bytes=decode(incoming.cells,incoming.size);
        heat=decodeHeat(incoming.heat,incoming.size);
        validateBiology(bytes,incoming.format);
        observation=cleanHistory(incoming.history,incoming.ticks);
        if(incoming.random!==undefined)random=validateRandomCheckpoint(incoming.random);
        if(incoming.birth!==undefined)birth=decodeBirth(incoming.birth,incoming.size);
        if(incoming.weather!==undefined)weather=validateWeatherCheckpoint(incoming.weather,incoming.size);
        animalBirths=validateBirthObservation(incoming.animalBirths,incoming.ticks);
        grassGerminations=validateGrassGerminations(incoming.grassGerminations,incoming.ticks);
        grassSeedBirths=validateGrassSeedBirths(incoming.grassSeedBirths,incoming.ticks);
        animalDeaths=validateDeathObservation(incoming.animalDeaths,incoming.ticks);
      } catch (error) {
        throw Error(tr("This is not a readable Sandspiel backup. The current world was not replaced.",
                       "这个文件不是可读取的沙盒备份，当前世界没有被替换。"));
      }
      await save(true);
      const now=Date.now(), name=(clean.name || tr("Imported world","导入世界")).slice(0,60);
      const entry={id:id(),name,size:clean.snapshot.size,format:clean.snapshot.format,
        revision:1,createdAt:now,updatedAt:now,writer,...(clean.terrain?{terrain:clean.terrain}:{})};
      const created=await writeImported(entry,bytes,heat,clean.snapshot.ticks,observation,true,random,birth,weather,animalBirths,animalDeaths,sharedBed,grassGerminations,grassSeedBirths);
      navigate(created);
    });
  },
  async rename(worldId, name) {
    return exclusive(async () => {
      name = cleanName(name);
      await saveTail.catch(() => {});
      const active=worldId===current.id;
      if (active && dirty) await save(true);
      let changed=false;
      const meta = await transact(["worlds"], "readwrite", (tx, done, abort) => {
        const store = tx.objectStore("worlds"), req = store.get(worldId);
        req.onsuccess = () => {
          if (!req.result) { abort(Error("World not found")); return; }
          const live=req.result;
          if (active && live.revision!==current.revision) {
            abort(Error(tr("World changed in another tab. Reload first.", "其他标签页已修改此世界，请先刷新。")));
            return;
          }
          if (live.name===name) { done(live); return; }
          changed=true;
          const next = { ...live, name, revision:live.revision+1, updatedAt:Date.now(), writer };
          store.put(next);
          done(next);
        };
      });
      if (!changed) return;
      if (active) current=meta;
      notifySaved(worldId);
      await refresh();
    });
  },
  async remove(worldId) {
    return exclusive(async () => {
      if (worldId === current.id) throw Error(tr("Switch to another world first.", "请先切换到其他世界。"));
      if (getLocal(RECOVERY_PEER + worldId) !== null) {
        const original = await readWorld(worldId);
        if (original?.meta) await recoveredPeer(original.meta);
        if (getLocal(RECOVERY_PEER + worldId) !== null) {
          throw Error(tr("A separate recovery copy is still pending; the world was not deleted.",
                         "另有恢复副本尚未保存，未删除世界。"));
        }
      }
      await transact(["worlds", "snapshots"], "readwrite", tx => {
        tx.objectStore("worlds").delete(worldId);
        tx.objectStore("snapshots").delete(worldId);
      });
      removeLocal(RECOVERY + worldId);
      clearCloudLink(worldId);
      await refresh();
    });
  },
  async requestPersistence() {
    try { return !!(navigator.storage?.persist && await navigator.storage.persist()); }
    catch { return false; }
  },
};

// ---------------------------------------------------------------------------
// Private cloud saves. See deploy/private-cloud-save/README.md: the game owns
// its IndexedDB schema, the sync layer only ever sees a plain snapshot object.
// Only committed format-5 worlds (cells + heat + clock + ecology samples) are
// eligible, and only worlds the game actually saved are announced.
const CLOUD_LINK = "sandspiel-cloud-link:";
const CLOUD_FORMAT = 5;
// Links normally live in localStorage. The map keeps them usable for this
// session if the browser refuses storage, and a missing link only ever means
// "ask before overwriting", never "overwrite".
const cloudLinks = new Map();
function cloudLink(worldId) {
  const stored = parse(getLocal(CLOUD_LINK + worldId));
  if (stored && Number.isInteger(stored.cloudRevision) && Number.isInteger(stored.localRevision)) return stored;
  return cloudLinks.get(worldId) || null;
}
function setCloudLink(worldId, versions) {
  const value = { cloudRevision: versions.cloudRevision, localRevision: versions.localRevision };
  cloudLinks.set(worldId, value);
  setLocal(CLOUD_LINK + worldId, JSON.stringify(value));
}
function clearCloudLink(worldId) {
  cloudLinks.delete(worldId);
  removeLocal(CLOUD_LINK + worldId);
}
function portableSnapshot(meta, snapshot) {
  if (!meta || !snapshot || ![CLOUD_FORMAT,BANK_FORMAT].includes(meta.format) || snapshot.format !== meta.format) return null;
  const bank=readSharedBed(snapshot.format,snapshot.sharedBed,meta.size);
  const bytes = validate(snapshot.bytes, meta.size);
  const heat = validateHeat(snapshot.heat, meta.size);
  validateBiology(bytes, meta.format);
  if (!validTicks(snapshot.ticks)) throw Error("Invalid simulation clock");
  const ticks = snapshot.ticks;
  return {
    format: meta.format, ...(bank===undefined?{}:{sharedBed:bank}),
    size: meta.size,
    cells: encode(bytes),
    heat: encode(new Uint8Array(heat.buffer, heat.byteOffset, heat.length * 2)),
    ticks,
    history: cleanHistory(snapshot.history, ticks),
  };
}
let cloudCheckpointSupport = 0;
export function setCloudCheckpointSupport(supported) {cloudCheckpointSupport=[1,2].includes(supported)?supported:0;}
async function cloudReadLocal(worldId, {committedOnly=false}={}) {
  if (!db) return null;
  // Uploads describe committed state, so finish a pending edit first. Without
  // the `dirty` guard every sync round would write a fresh revision and the
  // world would never look unchanged to the sync layer.
  if (!committedOnly && worldId === current?.id && dirty && !stopped && !frozen) await save(true);
  const {meta, snapshot} = await readWorld(worldId);
  const data = portableSnapshot(meta, snapshot);
  if(data?.format===BANK_FORMAT){
    if(data.sharedBed.length) {
      const err=Error(tr("Cloud sync cannot preserve seeds sharing a bed. Export a local backup instead.","云同步暂不支持共床草籽，请导出本机备份。"));
      err.code="shared_bed_local_only";
      throw err;
    }
    // A recovered v6 journal can represent the very last seed being consumed.
    delete data.sharedBed;
    data.format=CLOUD_FORMAT;
  }
  if(data&&cloudCheckpointSupport) {
    if(snapshot.random!==undefined)data.random=validateRandomCheckpoint(snapshot.random);
    if(snapshot.birth!==undefined)data.birth=encode(ageBytes(validateBirth(snapshot.birth,meta.size)));
    if(cloudCheckpointSupport>=2&&snapshot.weather!==undefined)data.weather=validateWeatherCheckpoint(snapshot.weather,meta.size);
  }
  return data ? { id: meta.id, name: meta.name, localRevision: meta.revision, snapshot: data } : null;
}
// Cloud snapshots omit these local observations. A closed all-zero day is
// evidence; a solitary empty partial day keeps the usual replacement behavior.
function hasLocalObservation(words, rowWidth) {
  return words!==undefined && (words.length>1+rowWidth || words.slice(2).some(count=>count!==0));
}
function protectLocalCloudObservations(snapshot) {
  if(!snapshot)return;
  const {ticks}=snapshot;
  if(hasLocalObservation(validateGrassSeedBirths(snapshot.grassSeedBirths,ticks),3)){
    const error=Error(tr("The local world has grass seed records that the cloud cannot preserve. Save the cloud version as a copy.",
                         "云端不能保留本机的草本结籽记录，已保留本机世界。请把云端版本另存为副本。"));
    error.code="grass_seed_births_local_only";
    throw error;
  }
  if(hasLocalObservation(validateGrassGerminations(snapshot.grassGerminations,ticks),3) ||
     hasLocalObservation(validateBirthObservation(snapshot.animalBirths,ticks),3) ||
     hasLocalObservation(validateDeathObservation(snapshot.animalDeaths,ticks),DEATH_ROW_WIDTH)){
    const error=Error(tr("Local ecology records kept. Save the cloud version as a copy.",
                         "已保留本机生态记录，请把云端版本另存为副本。"));
    error.code="ecology_observation_local_only";
    throw error;
  }
}
function writeImported(meta, bytes, heat, ticks, history, asNew, random, birth, weather, animalBirths, animalDeaths, sharedBed, grassGerminations, grassSeedBirths) {
  return transact(["worlds", "snapshots"], "readwrite", (tx, done, abort) => {
    const store = tx.objectStore("worlds");
    const snapshots = tx.objectStore("snapshots");
    if (asNew) {
      store.add(meta);
      snapshots.put({ id: meta.id, format: meta.format, bytes, heat, ticks, history, ...(sharedBed===undefined?{}:{sharedBed}), ...(random===undefined?{}:{random}), ...(birth===undefined?{}:{birth}), ...(weather===undefined?{}:{weather}), ...(animalBirths===undefined?{}:{animalBirths}), ...(animalDeaths===undefined?{}:{animalDeaths}), ...(grassGerminations===undefined?{}:{grassGerminations}), ...(grassSeedBirths===undefined?{}:{grassSeedBirths}) });
      done(meta);
      return;
    }
    const req = store.get(meta.id);
    req.onsuccess = () => {
      const live = req.result;
      if (!live || live.revision !== meta.revision) {
        abort(Error(tr("World changed while importing; reload and try again.", "导入期间本机世界已变化，请重新加载后再试。")));
        return;
      }
      // The revision and existing observation are validated in the same
      // transaction so even another tab cannot race this replace operation.
      const existing=snapshots.get(meta.id);
      existing.onsuccess=()=>{
        try {protectLocalCloudObservations(existing.result);}
        catch(error){abort(error);return;}
        const next = { ...live, name:meta.name, format: CLOUD_FORMAT, revision: live.revision + 1, updatedAt: Date.now(), writer };
        store.put(next);
        snapshots.put({ id: next.id, format: next.format, bytes, heat, ticks, history, ...(random===undefined?{}:{random}), ...(birth===undefined?{}:{birth}), ...(weather===undefined?{}:{weather}), ...(animalBirths===undefined?{}:{animalBirths}), ...(animalDeaths===undefined?{}:{animalDeaths}), ...(grassGerminations===undefined?{}:{grassGerminations}), ...(grassSeedBirths===undefined?{}:{grassSeedBirths}) });
        done(next);
      };
    };
  });
}
async function cloudImportLocal(remote, { asCopy = false, expectedLocalRevision = null } = {}) {
  const incoming = remote?.snapshot;
  if (!incoming || incoming.format !== CLOUD_FORMAT || !supportedSize(incoming.size)) {
    throw Error(tr("Unsupported cloud save format.", "云端存档格式不受支持。"));
  }
  const size = incoming.size;
  readSharedBed(incoming.format,incoming.sharedBed,size);
  if (!validTicks(incoming.ticks)) throw Error(tr("Cloud save has an invalid clock.", "云端存档的模拟时钟无效。"));
  const bytes = decode(incoming.cells, size);
  const heat = decodeHeat(incoming.heat, size);
  try {validateBiology(bytes,incoming.format);}
  catch (error) {
    throw Error(tr("Cloud save has invalid biological data.", "云端存档的生物状态无效。"));
  }
  const random=incoming.random===undefined?undefined:validateRandomCheckpoint(incoming.random);
  const birth=incoming.birth===undefined?undefined:decodeBirth(incoming.birth,size);
  const weather=incoming.weather===undefined?undefined:validateWeatherCheckpoint(incoming.weather,size);
  const ticks = incoming.ticks;
  const history = cleanHistory(incoming.history, ticks);
  const base = String(remote.name || "").trim().slice(0, 60) || tr("Cloud world", "云端世界");
  const now = Date.now();
  if (asCopy) {
    const copyName = (base + tr(" (copy)", " · 副本")).slice(0, 60);
    const meta = { id: id(), name: copyName, size, format: CLOUD_FORMAT, revision: 1, createdAt: now, updatedAt: now, writer };
    const created = await writeImported(meta, bytes, heat, ticks, history, true, random, birth, weather);
    await refresh();
    return created;
  }
  const {meta:existing,snapshot:localSnapshot}=await readWorld(remote.id);
  if (!existing) {
    if (expectedLocalRevision !== null) {
      throw Error(tr("World changed on this device; reload and try again.", "本机这个世界已变化，请重新加载后再试。"));
    }
    const meta = { id: remote.id, name: base, size, format: CLOUD_FORMAT, revision: 1, createdAt: now, updatedAt: now, writer };
    const created = await writeImported(meta, bytes, heat, ticks, history, true, random, birth, weather);
    await refresh();
    return created;
  }
  if (existing.size !== size) throw Error(tr("World dimensions differ. Import a copy.", "地图尺寸不同，请导入为副本。"));
  if (existing.revision !== expectedLocalRevision) {
    throw Error(tr("World changed on this device; reload and try again.", "本机这个世界已变化，请重新加载后再试。"));
  }
  protectLocalCloudObservations(localSnapshot);
  // The open world is never patched in memory: saving is frozen for the instant
  // it takes the menu to reload this world from storage.
  const wasCurrent = existing.id === current?.id;
  if (wasCurrent) {
    if (dirty || writing || frozen || stopped || busy || current.revision !== expectedLocalRevision) {
      throw Error(tr("Local edits pending. Save or import a copy.", "本机有待保存的修改，请先保存或导入为副本。"));
    }
    frozen = true;
    clearInterval(timer);
    timer = undefined;
    window.UI?.pause();
  }
  let next;
  try {
    next = await writeImported({...existing,name:base}, bytes, heat, ticks, history, false, random, birth, weather);
  } catch (e) {
    if (wasCurrent && !stopped) {
      frozen = false;
      startAutosave();
    }
    throw e;
  }
  // From here the transaction is durable. Even a menu refresh failure
  // must never unfreeze the old memory or give it the imported revision.
  if (wasCurrent) {
    setTimeout(() => {
      if (!stopped && frozen) fail(Error(tr("Imported. Reload to open the new save.", "已导入，请刷新加载新存档。")));
    }, 8000);
  }
  await refresh();
  return next;
}
async function cloudOpenLocal(worldId) {
  const meta = await read("worlds", worldId);
  if (!meta) throw Error(tr("World not found.", "世界不存在。"));
  // Reopening the world that is already loaded must go through a real reload,
  // otherwise the imported bytes would never reach the running simulation.
  if (meta.id === current?.id) { navigate(meta); return; }
  await worlds.open(meta.id);
}
async function cloudPendingIds() {
  if (!db) return [];
  const list = await read("worlds");
  return list.filter(meta => {
    const link = cloudLink(meta.id);
    return link && meta.revision > link.localRevision;
  }).map(meta => meta.id);
}
function onLocalSave(fn) {
  savedListeners.add(fn);
  return () => savedListeners.delete(fn);
}
export const cloudAdapter = {
  readLocal: cloudReadLocal,
  getLink: cloudLink,
  setLink: setCloudLink,
  pendingIds: cloudPendingIds,
  onLocalSave,
  currentId: () => current?.id,
  openLocal: cloudOpenLocal,
  async importLocal(...args) {
    const meta = await cloudImportLocal(...args);
    return { id:meta.id, localRevision:meta.revision };
  },
};
