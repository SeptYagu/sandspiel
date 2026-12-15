import { MAX_SAMPLES, validTicks } from "./observation-history.mjs";

// Stable, locale-independent field names for comparing exports.
// These are the recorded fields, not an inferred density or birth rate.
const columns = [
  "simulation_tick", "grass_cells", "mites", "predators", "fungus_cells",
  "grass_seeds", "water_units", "modeled_mineral_units"
];

export function makeEcologyCsv(rows) {
  if (!Array.isArray(rows)) return null;
  const sampleRows = [];
  let last = -1;
  for (const row of rows.slice(-MAX_SAMPLES)) {
    if (!Array.isArray(row) || row.length !== columns.length) continue;
    const fields = Array.from(row);
    if (fields.some(n => !validTicks(n)) || fields[0] <= last) continue;
    sampleRows.push(fields.join(","));
    last = fields[0];
  }
  if (!sampleRows.length) return null;
  return {
    filename: "sandspiel-ecology-t" + last + ".csv",
    text: [columns.join(","), ...sampleRows].join("\r\n") + "\r\n",
  };
}
