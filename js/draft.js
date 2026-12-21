import { BANK_FORMAT, readSharedBed, captureSharedBed, restoreSharedBed } from "./shared-bed-checkpoint.mjs";
import * as wasm from "../crate/pkg/sandtable_bg.wasm";
import { validateBirthObservation, validateGrassGerminations, validateGrassSeedBirths } from "./birth-observation.mjs";
import { validateDeathObservation } from "./death-observation.mjs";
import { validateCells, validateBiology } from "./snapshot-validation";

const legacyKey = "yagu-sand-canvas-v1";
const key = (width, height) => `${legacyKey}-${width}x${height}`;
export const guardedDraftKey = (width,height) => key(width,height) + "-guarded-v1";
function rawDraft(keyName) {
  try { return { readable: true, raw: sessionStorage.getItem(keyName) }; }
  catch { return { readable: false, raw: null }; }
}
function read(keyName) {
  try { return JSON.parse(rawDraft(keyName).raw); }
  catch { return null; }
}
// These drafts predate full checkpoints. Retain the registers and clock they
// actually contain, and let the simulation initialize missing thermal data.
export function decodeDraft(saved, size) {
  const format = saved?.format ?? 1;
  if (saved?.cols !== size || saved?.rows !== size || ![1,2,3,4,5,BANK_FORMAT].includes(format) ||
      typeof saved.cells !== "string" || saved.cells.length > 2e6) throw Error("Invalid draft");
  const ticks = format >= 5 ? saved.ticks : 0;
  if (!Number.isInteger(ticks) || ticks < 0 || ticks > 0xffffffff) throw Error("Invalid draft clock");
  const bytes = validateCells(Uint8Array.from(atob(saved.cells), c => c.charCodeAt(0)), size);
  validateBiology(bytes, format);
  const animalBirths=validateBirthObservation(saved.animalBirths,ticks);
  const grassGerminations=validateGrassGerminations(saved.grassGerminations,ticks);
  const grassSeedBirths=validateGrassSeedBirths(saved.grassSeedBirths,ticks);
  const animalDeaths=validateDeathObservation(saved.animalDeaths,ticks);
  const sharedBed=readSharedBed(format,saved.sharedBed,size);
  return { bytes, format, ticks, ...(sharedBed===undefined?{}:{sharedBed}), ...(animalBirths===undefined?{}:{animalBirths}), ...(animalDeaths===undefined?{}:{animalDeaths}), ...(grassGerminations===undefined?{}:{grassGerminations}), ...(grassSeedBirths===undefined?{}:{grassSeedBirths}) };
}

export function hasClassicDraft() {
  return [key(300,300), guardedDraftKey(300,300), legacyKey].some(name => {
    const saved = read(name);
    return saved?.cols === 300 && saved?.rows === 300;
  });
}
export function installDraft(universe) {
  if (location.pathname !== "/" || location.hash) return false;
  const width = universe.width(), height = universe.height();
  let storageKey = key(width, height);
  const view = () => new Uint8Array(wasm.memory.buffer, universe.cells(), width * height * 4);
  let edited = false;
  const primary = rawDraft(storageKey);
  let expected = primary.raw, protect = !primary.readable, draft = null;
  if (expected !== null) {
    try { draft = decodeDraft(JSON.parse(expected), width); }
    catch (error) { protect = true; console.warn("Retained unreadable draft:", error); }
  }
  // A size-specific draft may belong to a newer version. Give new
  // fallback edits a separate slot instead of overwriting it or losing
  // the new edits. A damaged alternate slot stays protected as well.
  const guardedKey = guardedDraftKey(width,height);
  const guarded = rawDraft(guardedKey);
  if (protect || (expected === null && guarded.raw !== null)) {
    storageKey = guardedKey;
    expected = guarded.raw;
    protect = !guarded.readable;
    if (expected !== null) {
      try { draft = decodeDraft(JSON.parse(expected), width); }
      catch (error) { protect = true; console.warn("Retained unreadable alternate draft:", error); }
    }
  }
  // The historical independent slot remains a read-only fallback.
  if (!draft && width === 300 && height === 300) {
    const legacy = rawDraft(legacyKey);
    if (legacy.raw !== null) {
      try { draft = decodeDraft(JSON.parse(legacy.raw), width); }
      catch (error) { console.warn("Retained unreadable legacy draft:", error); }
    }
  }
  if (draft) {
    const { bytes, format, ticks, animalBirths, animalDeaths, grassGerminations, grassSeedBirths } = draft;
    for (let i = 3; i < bytes.length; i += 4) bytes[i] = 0;
    restoreSharedBed(universe,draft.sharedBed);
    view().set(bytes);
    if (format < 3) universe.migrate_legacy_biology();
    if (format < 4) universe.migrate_legacy_animals();
    universe.restore_simulation_ticks(ticks);
    if(grassGerminations)universe.restore_grass_germination_observation(Uint32Array.from(grassGerminations));
    if(grassSeedBirths)universe.restore_grass_seed_birth_observation(Uint32Array.from(grassSeedBirths));
    if(animalBirths)universe.restore_animal_birth_observation(Uint32Array.from(animalBirths));
    if(animalDeaths)universe.restore_animal_death_observation(Uint32Array.from(animalDeaths));
    universe.initialize_temperatures();
    universe.flush_undos();
    universe.push_undo();
    edited = true;
    window.stopboot = true;
    window.paused = true;
    if (window.UI) window.UI.pause();
  }
  let dirty = edited;
  function save(force = false) {
    if (protect || !edited || location.hash || (!force && !dirty)) return;
    try {
      if (sessionStorage.getItem(storageKey) !== expected) {
        protect = true;
        console.warn("A different draft is present; keeping the original bytes.");
        return;
      }
      const bytes = view();
      let binary = "";
      for (let i = 0; i < bytes.length; i += 24000) {
        binary += String.fromCharCode(...bytes.subarray(i, i + 24000));
      }
      const fields=captureSharedBed(universe,width);
      const raw = JSON.stringify({ ...fields, format: fields.sharedBed ? BANK_FORMAT : 5, ticks: universe.simulation_ticks(), cols: width, rows: height, cells: btoa(binary), animalBirths:Array.from(universe.animal_birth_observation()), animalDeaths:Array.from(universe.animal_death_observation()),grassGerminations:Array.from(universe.grass_germination_observation()),grassSeedBirths:Array.from(universe.grass_seed_birth_observation()) });
      sessionStorage.setItem(storageKey, raw);
      expected = raw;
      dirty = false;
    } catch (error) { console.warn("Draft save:", error); }
  }
  document.getElementById("sand-canvas").addEventListener("pointerdown", () => { if (!window.UI?.state.inspectMode) { edited = true; dirty = true; } }, true);
  document.addEventListener("pointerup", () => { if (dirty) setTimeout(() => save(), 80); }, true);
  document.getElementById("ui").addEventListener("click", () => { if (edited) dirty = true; }, true);
  setInterval(() => { if (!document.hidden) save(edited && !window.paused); }, 5000);
  addEventListener("pagehide", () => save(true));
  document.addEventListener("visibilitychange", () => { if (document.hidden) save(true); });
  return edited;
}
