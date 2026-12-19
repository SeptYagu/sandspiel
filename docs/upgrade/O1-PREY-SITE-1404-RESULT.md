# P1 — a real adjacent meal was not sufficient at the originally drawn site

**Decision: archive this diagnosed negative result, not this selection rule as the default.** For the three affected ordinary boards there were twelve selected landing opportunities with food in actual attack range that passed the non-payment checks; the existing base/fallback payment admitted **none**. This is separate from O1's large increment in seed-derived grass establishment. No probability, pre-existing resource cost, offspring rate, production, hardware, protected seeds, or observer was changed.

## Reproduction

- Preregistration [2c81b6dc75698c95dd666636070fb9c7e9d2fe4a](https://github.com/SeptYagu/sandspiel/blob/2c81b6dc75698c95dd666636070fb9c7e9d2fe4a/docs/upgrade/O1-PREY-SITE-1404.md). Source [2c9baa07ebd2e115b6e2eb0630b2ea6fdc915f52](https://github.com/SeptYagu/sandspiel/commit/2c9baa07ebd2e115b6e2eb0630b2ea6fdc915f52), [Actions 50496986829](https://github.com/SeptYagu/sandspiel/actions/runs/50496986829) all 18 jobs passed. Single-slot payment/stencil fixture (including diagonal, blocked non-neighbor, density, temp/material payment by unchanged native rules, vacancy, no selector draw and no second admission), four existing colonization tests, archived grass geometry test. Sixteen 48,000-tick normal-age runs with four fixed generator cases and four arms. On each of eight reference runs the archive's world report, seed-route ledger and O1 events compared byte-for-byte. No claim to compare every RAM byte.
- [Combined summary](https://github.com/SeptYagu/sandspiel/actions/runs/50496986829/artifacts/17313885114), ZIP digest reported by GitHub: `87448ae0c206999a97acdd6999c6278b686b1f84e26297c2867285757ff2d74b`. Per-arm downloadable artifacts in the run include original world reports, seed routes, consumer identities (cause/time, meals, first-meal age), O1 events and logs.
- 0 = v264 original grass and woody predator site; long = O1 radius 4 + woody; prey = O1 radius 4 + ≥3 mites in the **already sampled** base patch plus one attackable mite contiguous to the original landing; both = O1 radius 4 + both woody and prey conditions. In this engine immediate attack uses eight neighbors including diagonals. No alternative landing was searched.

## Three affected worlds: no predator benefit

|Aggregate|v264|long|prey|both|
|---|---:|---:|---:|---:|
|Passed through hazard/density checks to payment|18|9|12|0|
|Paid arrivals / immigrants ever fed|9 / 3|5 / 0|0 / 0|0 / 0|
|Actual mite meals, including offspring|15|0|0|0|
|Independent offspring / still alive at cutoff (all IDs)|2 / 6|0 / 0|0 / 0|0 / 0|
|Focal emitted grass seeds / established daughters ≥9,600 consecutive rooted ticks|275 / 11|708 / 110|690 / 105|690 / 105|
|Original grass adults alive / retaining first root|61 / 53|60 / 54|57 / 53|57 / 53|
|Living native fungus IDs / mite IDs|1 / 128|1 / 319|2 / 315|2 / 315|

Each cell below is **v264 → long → prey → both**; counts specify actual outcomes, not just initial conditions.

|Board|Eligible at payment|Admitted|Meals|Predators alive|Established grass daughters|F0 alive|Fungal IDs alive|Mites alive|
|---|---|---|---|---|---|---|---|---|
|grassland-2|10 → 7 → 9 → 0|3 → 4 → 0 → 0|7 → 0 → 0 → 0|2 → 0 → 0 → 0|0 → 28 → 23 → 23|14 → 9 → 8 → 8|1 → 0 → 1 → 1|88 → 219 → 204 → 204|
|mountain-1|2 → 2 → 1 → 0|1 → 1 → 0 → 0|8 → 0 → 0 → 0|3 → 0 → 0 → 0|0 → 24 → 24 → 24|15 → 19 → 17 → 17|0 → 1 → 1 → 1|19 → 10 → 21 → 21|
|wetland-2|6 → 0 → 2 → 0|5 → 0 → 0 → 0|0 → 0 → 0 → 0|1 → 0 → 0 → 0|11 → 58 → 58 → 58|32 → 32 → 32 → 32|0 → 0 → 0 → 0|21 → 90 → 90 → 90|
|grassland-0 (comparison)|3 → 1 → 0 → 0|0 → 0 → 0 → 0|0 → 0 → 0 → 0|0 → 0 → 0 → 0|1 → 34 → 34 → 34|13 → 13 → 13 → 13|0 → 0 → 0 → 0|43 → 140 → 140 → 140|

- The twelve screened prey visits are 9/1/2 by grassland-2/mountain-1/wetland-2. All reached the native material debit, none was paid. The native debit attempts the original base, with its existing one-cell ground fallback when the base is a plant. This pass distinguishes debit failure from a missing meal, but does **not** assign individual failures to insufficient moisture, minerals, shoot reserves or fallback geometry. The woody+prey control had zero eligible visits, not twelve unpaid visits. Equal terminal species counts do not imply equal opportunity counters.
- The original mountain immigrant ate first at age 496 ticks and produced two offspring surviving to the cutoff (eight meals including offspring). Two v264 grassland-2 immigrants first ate at ages 48 and 4,232; seven meals total there. No actual meal was recorded in long, prey or both across these four boards. A live un-fed ID at the cutoff is not proof of long-term viability.
- Versus long, prey lost five proven grass daughters and three living F0 on the three affected maps; grassland-2 lost five daughters and one F0, mountain-1 lost two F0. Grassland-2 regained one living fungus ID (not evidence of independent reproduction) but lost 15 mites; mountain-1 gained 11 mites. Wetland-2 and the additional grassland-0 control show equal listed population outcomes across long/prey/both. No robust ecosystem improvement or LIFE-120 acceptance.
- Water/mineral remained exact at all six sampling times, every arm, matching initial paired world totals: 41,850 / 56,959 in grassland, 28,999 / 33,980 in mountain, 170,105 / 179,336 in wetland. No evidence that the **whole board** ran out of these resources. Nothing was injected.

**Possible next work, not done here:** identify which existing debit prerequisite failed at each of the twelve actual opportunities and whether a distinct legal landing in that same local patch can pay from its own eligible substrate and still touch an actual mite. A nearby wet cell or high total mineral stock is not proof of an affordable landing. Distinguish this read-only survey from a new selection attempt; do not reroll for extra attempts, relax conservation, or make expansion/publication claims from these four development boards.
