# Z2-P result — full founder access, but not enough open habitat

**Rejected at the preregistered static gate.** [Frozen plan 5b8d244](https://github.com/SeptYagu/sandspiel/commit/5b8d244c1a6dd6668c9fb13224851cb3e84be0f5), [tested 9ffb5ed](https://github.com/SeptYagu/sandspiel/commit/9ffb5edd9c6f1ca65ed0d96396e1ec289db104cc), [Actions 50468771759](https://github.com/SeptYagu/sandspiel/actions/runs/50468771759), [all 64 per-map records and exact movements](https://github.com/SeptYagu/sandspiel/actions/runs/50468771759/artifacts/17302400417). Two fresh processes had identical z2.json SHA256 9f1b87c80376c885e30ae1c709dfb980ef7ce73f9505f700dc106d3f9d6fe3f0. Locked v1 fixtures and archive's original Z1 checksum passed. The last job step intentionally fails on disqualification; it is not a compilation or infrastructure error.

Only founder placement changed relative to Z1. Dry-supported initial seeds were moved to genuinely eligible empty surface soil, preserving each seed payload and already-supported seed. No seed creation, additional substrate, changed hydrology, game logic or live save. Every map conserved resources, all seed-neutral cell bytes and heat/geometry; original closed-lake signatures and dry refuge remained unchanged. A suitable tick-zero substrate is not an actual sprout.

|Developers' arm (16 per row)|Eligible founders, Z1 → P|Free suitable slots, Z1 → P (across 16)|Free directly adjacent shore slots, Z1 → P|Maps with ≥50% viable sites free|Worst fraction free|
|---|---:|---:|---:|---:|---:|
|300 one basin|138 → 419 / 419|926 → 645|25 → 4|12/16|33.3%|
|300 two basins|131 → 419 / 419|725 → 437|54 → 14|10/16|22.2%|
|450 one basin|195 → 624 / 624|1397 → 968|30 → 9|13/16|39.4%|
|450 two basins|186 → 624 / 624|1097 → 659|54 → 7|8/16|28.8%|

21/64 worlds independently missed the reserved-space gate; 43 passed, but the gate explicitly applied to **every map**. Seed access improved in both families at a measurable occupancy cost. No mesic (eligible but not rich) sites existed in either original optional recipe. With no additional suitable columns, all 1,436 relocated seeds occupied previously open enriched banks and vacated dry plots; wet/dry/submerged habitat counts themselves did not change. Across the 64 maps the unoccupied directly water-adjacent shore columns fell from 163 to 34. Occupied x-deciles narrowed from 7–10 to 4–7; highest adjacent seed stretch rose from 4 to 29. Actual day-4/day-12 F1 establishment, food or consumer effects are unknown.

Stop Z2-P. No changed threshold, retry, holdout, multi-day native run, production code/config, public version or device action. A distinct future prespecified **terrain-only** mesic transition at equal material budgets could test whether suitable habitat is more broadly available even at stock founder positions; it is not a result of this experiment. Keep the original dry refuge and record where its resource units come from if that different experiment is approved.