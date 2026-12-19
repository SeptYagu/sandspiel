# Z3-L: bilateral dry refuges restore the full longitude footprint, but two local vacancy gates fail

Preregistered [4d27e23](https://github.com/SeptYagu/sandspiel/commit/4d27e23a1cf9a58465748cebf4438b4a93f4f4d0), tested [9b0ca45](https://github.com/SeptYagu/sandspiel/commit/9b0ca457007c19f1bbd3a71a60688550749392a0), [Actions 50479859228](https://github.com/SeptYagu/sandspiel/actions/runs/50479859228), [64 paired records](https://github.com/SeptYagu/sandspiel/actions/runs/50479859228/artifacts/17306362718). Candidate report SHA-256: `2b94e799f4804c878debdd18da689ed69a0e101aea338fb82e51183010e32c20`. Predecessor Z2-C report reproduced as `20ebdbd081de0227b59064dd5730750f46c3feea4ccc0e69eccb2c914f3ae120`; three earlier controls matched archived digests. All 192 v1 replays passed, live files unchanged, two independent CI processes returned byte-identical new results. All these steps and artifact upload passed; **the final scientific gate failed as intended**.

The one preselected, founder-blind treatment kept the outermost 15+15 columns dry on 300-wide maps and 22+23 on 450. Per-column water stayed conserved; every moisture request was funded from its own deep soil, without changing basin geometry, old wet banks, heat, minerals, liquid or seed budget. It kept every original founder longitude band in 64/64, including all 11 formerly empty single-basin edge-band cases. There is no new water body or species.

| Initial-condition metric | Frozen Z2-C | Z3-L before relocation | Z3-L after relocation |
|---|---:|---:|---:|
| Suitable founders / 2,086 | 2,086 | 1,855 | 2,086 |
| Actually vacant eligible sites | 14,084 | 14,315 | 14,084 |
| Rich / mesic vacancies | 4,145 / 9,939 | 4,145 / 10,170 | 4,145 / 9,939 |
| Vacancies touching liquid | 163 | 163 | 163 |
| Connected to any vacancy | 2,063 | 2,063 | 2,063 |
| At least one vacancy within two steps | 1,969 | 1,860 | 1,970 |
| At least two vacancies within four steps | 1,986 | 1,860 | 1,995 |

Minimum occupied-world free fraction remained 78.79% after placement, same as the frozen comparator. The coordinates of **all** shoreline vacancies remained unchanged in each map. All separation/median/capacity/longitude gates passed. **Strict verdict: 62/64** vs 53/64 on the predecessor: recovered 11, lost 2. Group passes = 300 single basin 16/16, 300 twin terrace 15/16, 450 single basin 15/16, 450 twin terrace 16/16. All 231 unsuitable candidate founders were relocated, and previously suitable candidate founders stayed fixed.

**The two failures, verified from an independent byte-identical reconstruction of the CI artifact.** Counts below are founders with any vacancy within two connected surface steps:

| Map | Z2-C | Z3-L before | Z3-L after | Entire candidate move set (column to column) |
|---|---:|---:|---:|---|
| 300 twin terrace, rw2-baseline-09 | 39 | 39 | 38 | 290→282; 297→281 |
| 450 single basin, rw2-baseline-10 | 42 | 42 | 41 | 427→426; 448→424 |

Each fails the predeclared comparison with its own pre-placement world by one, despite full founder suitability and more near vacancies *in aggregate*. The report does not establish that all placements on these two worlds are impossible; only this frozen recipe was tested. Neither swapping winning arms post hoc nor overlooking the two regressions is acceptable. No native/day-12/holdout/hardware execution, public change, or measured establishment/lifespan gain.

**Independent next direction, not implemented:** Instead of changing terminal widths or nudging destinations, construct terrain-level nursery corridors: multiple deterministic mesic habitat patches per occupied-side landscape region, each with connected interior planting area and a separate adjoining reserve of genuine empty recruitment sites. Design the patch graph and protected shoreline before placement, without consulting founder positions or adding material. Before another expensive run, test whether reachable vacancies survive after *all* founders are assigned, rather than relying on the bare count of moist columns or independent nearest-slot matches. This calls for its own preregistration, controls, no hand-selected map exceptions and the same per-map gates.
