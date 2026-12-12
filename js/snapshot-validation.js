import { Species } from "../crate/pkg/sandtable";

const speciesIds = new Uint8Array(256);
for (const id of Object.values(Species)) {
  if (Number.isInteger(id)) speciesIds[id] = 1;
}

export function validateCells(bytes, size) {
  if ((size !== 300 && size !== 450) ||
      !(bytes instanceof Uint8Array) || bytes.length !== size * size * 4) {
    throw Error("Invalid world size or snapshot length");
  }
  for (let i = 0; i < bytes.length; i += 4) {
    const id = bytes[i], a = bytes[i+1], b = bytes[i+2];
    if (!speciesIds[id]) throw Error("Invalid species in snapshot");
    if (id === Species.Soil && (a > 15 || b > 6)) throw Error("Invalid soil state");
    if (id>=Species.TreeSeed && id<=Species.TreeLeaf && (a>100||(b&15)>6||(b>>4)>14)) throw Error("Invalid woody reserves");
    if (id === Species.Cloner && !speciesIds[b]) throw Error("Invalid cloner target");
    if (id === Species.Rocket && b !== 100 && !speciesIds[b]) throw Error("Invalid rocket target");
  }
  return bytes;
}

// Older formats predate current animal registers and are migrated on load.
// Fauna may store six water units when eating moist prey (botany::MAX_WATER).
export function validateBiology(bytes, format) {
  if (format < 3) return;
  for (let i = 0; i < bytes.length; i += 4) {
    const id=bytes[i], a=bytes[i+1], b=bytes[i+2];
    const animal = id === Species.Mite || id === Species.Predator;
    const living = id === Species.Plant || id === Species.Seed || id === Species.Fungus;
    if ((living || (animal && format >= 4)) && (a > 100 || (b & 15) > 6 || (b >> 4) > 14)) {
      throw Error("Invalid living reserves");
    }
    // Litter uses the opposite register, includes the structural mineral
    // (15 is valid) and may be at 96 until the next soil pass.
    if (id === Species.Organic && ((a & 15) > 6 || b > 96)) {
      throw Error("Invalid litter state");
    }
  }
}
