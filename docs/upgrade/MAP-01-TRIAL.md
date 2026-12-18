# MAP‑01 / first optional wet-bank meadow: preregistration, not acceptance

Candidate scope: one opt-in recipe, `version:2 / environment:grassland / variant:wet-bank-meadow`. Leaving the selector alone still makes a blank world; choosing classic Grassland still invokes the immutable v1 kernel. The 300 and 450 boards have one shallow enclosed pond with two gradual wet banks, finite moisture/fertility, organic litter, grass seeds and up to one tree seed/fungus on each shore. No initial predators, extra water source, simulation hooks or change to a saved world. The fixed Riverbend monitoring world is unrelated.

- Text seeds per size: `rw2-baseline-01..16` development, `rw2-holdout-01..08` untouched by tuning. Geometry signature before inspecting trials: one level bounded pond, wet span 15–29% of width, consecutive surface heights differ by at most one cell. Habitat signature: both dry banks have ≥4% of world width in supported moist, nutrient-bearing surface columns within the nearest 6% of width, each with at least two grass seeds and optional litter. At least one seeded substrate on each bank must actually touch liquid horizontally. Count water touching the bed versus the seed itself separately; do not infer one from the other. Name, palette and total seed count are not acceptance.
- Three paired arms: (A) unmodified classic grassland, (B) exactly its seed particles redistributed toward the same banks, with identical terrain, temperatures, water, mineral and seed budgets, (C) candidate terrain, planting and resource distribution. B isolates placement in v1. Difference C–B does not identify any single changed factor. Report all zeros/failures. Producer benefits must be repeatable on both resolutions and on held-out worlds; no planet-wide claims from one seed.
- All three share the same map text, evolution seed, starting spring phase, ordinary age/death mode, native current shared-bed behavior, and calm boundary. Run actual `Universe::tick()` 38,400 and 115,200 times. Count plant identities registered by real grass-seed germinations by day 4 (including those subsequently lost); count those **same** plant identities still alive on day 12; report seed ancestry, food counts, water and minerals separately. No unrelated replacements. This is a game ecological experiment, not true GPU/device throughput or LIFE-120 proof.
- First no-deploy Actions builds and exercises the optional UI/save path, verifies all 48 structural maps (all 192 v1 golden boards still replay) and times only development seed 01, six native runs, hard 25-minute job cap. Use that observed cost before allocating the other seeds; do not claim the pilot is the entire panel, do not swap a failed seed for a different one. No performance or ecology result yet.

## First pilot evidence, not release

[Read-only preview #50391508018](https://github.com/SeptYagu/sandspiel/actions/runs/50391508018), code `0baa91bc439391534e2d1d692b4d9b6154523621`, passed seven jobs. Both shores had real liquid horizontally touching supporting beds with actual grass seeds on 24/24 maps at both sizes (classic 0/24 and 2/24). In the development seed 01 native pilot, day-4 true germinations / those same plant IDs alive at day 12: classic 36/5, placement 21/0, meadow 37/6 at 300; classic 50/6, placement 30/0, meadow 58/14 at 450. The matched comparison identified useful substrate distribution, not broad confirmation. Initial old meadow water was ~30% below classic and minerals ~46% below, contrary to overall richness. No deployment and no expansion to 138 untested board trials for this candidate.

## Funded-uplands refinement: development phase, before unblinding v2 holdouts

Keep the preceding meadow as the lean control, preserve pond/ground heights, free water, heat and each species' exact initial positions/bytes. No new plants or hidden supply. The enriched arm invests finite water and fertility in upland topsoil and two separated wet litter patches, retains a drier crest and the original productive banks. Soil holds at most six water units per cell; litter holds its real packed water and nutrients. Compare classic/lean/enriched or use the existing placement-only control to distinguish geometry, positioning and resource budget. Quantify true surface stock separately from deep reserves: only thawed, supported, non-submerged direct soil/litter with air or grass seed above; additionally sum water and nutrition directly under actual grass seeds. State explicitly these are available on contact, not already consumed. Check existing water/mineral totals and retain all failures.

Freeze 16 development structural seeds per resolution; do not inspect new-arm holdouts during this refinement. Gate each size/seed on finite whole-world water/minerals and accessible surface-stock water/minerals no lower than classic; preserve the existing geometry/seeded-bank tests. Report how many sides have an upland grass seed actually touching the new rich litter. Ecology pilot: preselect development seed 01 (new arm only, reuse exact unchanged controls) and seed 07 (classic, lean and rich, same evolution seed), both sizes; 8 native jobs maximum. Same true day4/day12 identity endpoints. Further holdouts or deployment require separate review.

## Frozen paired panel: acceptance exercise, not a release

Before unblinding the enriched arm, the terrain, engine and optional browser recipe
are fixed at `d3759efe90950edb49bc619f52479d7be3788121` (the only follow-up files are
test/analysis and this preregistration). Compare unchanged classic and frozen
enriched meadow at 300 and 450: 16 development plus 8 held-out seeds in each size,
96 complete 12-day boards, no configuration changes, replacements or exclusions.
Only development pairs 01 and 07 were used to choose between the lean and funded
variants. The previously checked *lean* structure is not counted as an enriched
holdout. No panel result is used to select new parameters in this experiment.
Run 12 four-pair shards; alternately test classic/rich or rich/classic under the
same CI runner. A native failure is reported under its actual seed; no run goes
live. Include a fresh duplicate map-generation scan and isolated Chromium state
round trips with the exact branch.

Archive raw tick 0/9,600/38,400/115,200, per-board CSV, and separate 300/450
development/holdout means or medians, paired change direction and worst declines.
Report genuinely germinated IDs through day 4 and those same shoots alive at day
12, separately reporting shoots from tick-zero seeds and their retention per
starting seed. Expect a positive median paired day-12 retention delta and a
majority of improving held-out maps at each size for a positive producer claim.
Report day-4 decline, limited founder success, or regressions honestly even if
total grass rises. Compare fungal presence, initially placed fungi actually alive
at days 1/4/12, additional arrivals and natural reproduction (initial placement
never counts). Also report mites, predators, established trees and their relevant
births. This is not a requirement that every board contain enemies. A repeatable
fungal or other ecology loss is a disclosed review item, not hidden by grass
gains. Evaluate native time with same-runner pairs but do not imply 5×/10×
acceptance, GPU state, sustained UZ801 rate, LIFE-120 or a production deployment.
