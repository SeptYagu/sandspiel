// A portable opening recipe is deliberately separate from world snapshots.
const KIND = "sandspiel-map-recipe";
const PRESETS = new Set(["grassland", "wetland", "mountain", "desert"]);
const FIELDS = ["kind", "version", "size", "environment", "seed", "simulationSeed"];
export const MAX_MAP_RECIPE_LENGTH = 1024;

function normalize(r) {
  if (!r || r.kind !== KIND || r.version !== 1 || (r.size !== 300 && r.size !== 450) ||
      !PRESETS.has(r.environment) || typeof r.seed !== "string" || !r.seed.trim() ||
      r.seed.length > 80 || !Number.isInteger(r.simulationSeed) ||
      r.simulationSeed < 0 || r.simulationSeed > 0xffffffff) return null;
  return Object.fromEntries(FIELDS.map(key => [key, r[key]]));
}

export function mapRecipeText(size, terrain) {
  const recipe = normalize({ kind: KIND, size, version: terrain?.version,
    environment: terrain?.environment, seed: terrain?.seed, simulationSeed: terrain?.simulationSeed });
  return recipe ? JSON.stringify(recipe) : "";
}

export function parseMapRecipe(text) {
  if (typeof text !== "string" || !text.trim() || text.length > MAX_MAP_RECIPE_LENGTH)
    throw new RangeError("Invalid map recipe");
  const input = JSON.parse(text);
  if (!input || typeof input !== "object" || Array.isArray(input) ||
      Object.keys(input).length !== FIELDS.length || !FIELDS.every(key => Object.hasOwn(input, key)))
    throw new RangeError("Invalid map recipe fields");
  const recipe = normalize(input);
  if (!recipe) throw new RangeError("Invalid or unsupported map recipe");
  return recipe;
}
