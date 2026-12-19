# Z2-C static feasibility certificate: 53 feasible, 11 physically empty bands

Applies only to the 64 fixed development maps and frozen Z2-M terrain in [the Z2-C archive](https://github.com/SeptYagu/sandspiel/commit/cce0556e28b1f46a793a24d03c4788ad086e525d). No new map, holdout, native simulation, device, build, gameplay change or deployment.

The rejected maps did **not** fail because of a greedy choice. In each of the eleven, **one originally occupied longitude decile has no eligible site, empty or occupied**. The band is completely exposed (30 or 45 columns), but unsuitable. No rearrangement of seeds, even one ignoring travel distance, can simultaneously retain that original band and place all founders on eligible surfaces. Forty-three original seeds collectively occupied those bands. The other 53 already have fully validated witnesses.

| Size, single-basin seed suffix | Missing decile (0–9) | Original seeds in that decile |
|---|---:|---:|
| 300: 02, 04, 08, 11 | 9 | 6, 4, 3, 2 |
| 300: 13, 15 | 0 | 3, 3 |
| 450: 04, 08, 11 | 9 | 5, 3, 2 |
| 450: 13, 15 | 0 | 8, 4 |

**Method.** Reconstructed the archived four initial-condition reports offline; all four SHA-256 digests reproduced exactly (`z2c.json`: `20ebdbd081de0227b59064dd5730750f46c3feea4ccc0e69eccb2c914f3ae120`). An independent lower-bound circulation check, without the original cost weights, tested all 64. Every unsuitable founder supplies exactly one unit; edges go only to initially empty, mesic, non-shore sites in the same surface component and at most one longitude decile away. A site has capacity one, each originally occupied decile without a fixed suitable founder has a lower bound of one. The circulation was feasible on 53, and infeasible with a deficit of one on each of the eleven. Suitable founders (1,867) remain fixed and, for any complete placement, the global number of free eligible sites is independent of which qualifying sites are used. The published 53 witnesses meet the extra connected-vacancy and separation gates too; a newly found assignment would not by itself establish those gates.

**Short independent proof from the original artifact alone.** Download [artifact 17302623654](https://github.com/SeptYagu/sandspiel/actions/runs/50471656398/artifacts/17302623654) and extract `z2c.json`. The following reads it without generating or simulating a map:

```javascript
// node certificate.cjs z2c.json
const fs = require("node:fs"), assert = require("node:assert/strict");
const bytes = fs.readFileSync(process.argv[2]);
assert.equal(require("node:crypto").createHash("sha256").update(bytes).digest("hex"),
  "20ebdbd081de0227b59064dd5730750f46c3feea4ccc0e69eccb2c914f3ae120");
const {rows} = JSON.parse(bytes); let bands = 0, seedCount = 0;
for (const r of rows) {
  const moved = new Set(r.moves.map(([x]) => x)), bin = x => Math.floor(10*x/r.N);
  assert.equal(r.unmoved.length, 0);
  const fixed = r.M.routes.filter(({x}) => !moved.has(x));
  assert.equal(fixed.length, r.M.eligible);
  for (const b of r.M.bins.filter(b => !r.C.bins.includes(b))) {
    assert(!r.M.freeBins.includes(b));                // zero eligible empty cells
    assert(!fixed.some(({x}) => bin(x) === b));       // zero eligible occupied cells
    const n = r.M.routes.filter(({x}) => bin(x) === b).length;
    console.log(r.N, r.arm, r.seed, b, n); bands++; seedCount += n;
  }
}
assert.equal(rows.length, 64); assert.equal(rows.filter(r => r.pass).length, 53);
assert.equal(bands, 11); assert.equal(seedCount, 43);
```

**Next direction, not a result.** Keep Z2-C rejected. Pre-register a separate, seed-blind terrain treatment with a different *spatial distribution* of dry refuges (e.g. reserve humidity pockets at both ends while maintaining the same total dry fraction and per-column conserved water); preserve both landscape signatures, original founders/bands, and free shoreline/capacity gates. Yardstick: per originally occupied band at least one reachable, permitted cell, not merely a higher total of wet sites. Test all fixed worlds before opening any holdout; this certificate says nothing about actual germination, F1 or lifespan.
