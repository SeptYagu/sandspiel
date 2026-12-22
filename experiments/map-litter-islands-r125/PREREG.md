# R125 MAP-01: isolated finite litter pockets, not an ecology-rule patch

Pinned source 0127a0eb063280737daaf1e87a01fd62d4c0063a, current v296.
Stock terrain makes no Organic; a stock producer arrival checks actual locally
accumulated loose material. This tests a new optional opening resource in
ordinary terrain. It neither assumes actual arrival nor changes stock rules.
No old save/recipe changes, no placed animals/plants/trees, no water/stone
replacement, no runtime replenishment. The four prospective cases are declared
in layout.mjs (300/450, grassland/wetland, spring/autumn). No replacement.
Old 192 recipe goldens remain gate 0. Each prospective open must produce two
separated three-cell surface pockets on lower existing Soil (W>=2, N>=1,
normal temperature, nonwet horizontal columns), outside four Manhattan cells of
every stock grain and near at least one. Inputs must regenerate exactly.

Each case forks independently at tick 0 or the real seasonal opening tick, same
heat and native evolution RNG. The geometry proof contains exact raw hashes for:
1. Unchanged v1 terrain / seasonal opening control.
2. Six existing Empty slots become Organic (2W+3N each).
3. Exactly the same six become Soil (2W+3N each).
Both additions explicitly enlarge the optional modeled opening inventory by
12W/18N; the Soil control matches that extra budget. No existing terrain cell,
seed or liquid changes. No synthetic refill, claim of extra free water, or
persistence of specific particles. Soil and Organic differ in several physical
behaviors, so even a pair win does not isolate a decomposition rule.

All arms run exactly 42 days of actual stock native ticks at normal age,
with the release shared-bed behavior enabled. Metrics are sampled every
9,600 ticks. This is neutral imposed wind in native tests, not GPU parity.
Every sample checks exact modeled W/N per independent arm and native identity
audit. Count actual food events at the real fauna eating transaction, separated
by consumed role. Actual arrival is not an offspring. No-output/invalid case is
not success. Raw +7 requires a fully attributed true new Seed (parent is a
tracked plant from a stock opening grain) with a different plant that germinated
from that grain, actual connected substrate and an exposed E>=46 leaf. Cap birth
time at trial day 35 and sample through day 42. Keep first roots, day4-rooted
original owners still rooted/exposed on day12, and original plant observed
durations including early deaths and censoring; this is not LIFE-120.
Actual typed meal counters differ from accessible leaf-cell proxies.

## Frozen interpretation
For each case the candidate must have no material regression versus both
unchanged v1 and equal-budget Soil: at most one fewer for control individual
counts 0–5, otherwise candidate*5 >= control*4. Guards: same-opening-owner
day12 rooted and edible, real direct seeds produced by those opening-grain
plants by d35, their independent rooted-edible true d35-born offspring at +7,
restricted observed lifetime of true opening-grain plants, day15–35 sums of
rooted edible grass cells/fungi/mites, peak largest connected real liquid body
and liquid cell-days over days1–14, and actual typed ordinary grass leaf/grass
seed/fungus meals by each week through day35. The first three food roles are
separate. Show other meals, immigration and true direct mite births separately;
don't let zero background hide baseline-positive losses. No claim of 100
founders, tenfold production, LIFE-120, hardware, or product performance.

Only eligible for a later held-out confirmation if all 4 no-harm guards pass;
at least 3 cases including both board sizes have ≥2 additional same original
rooted exposed owners at day12 and ≥1 additional genuine rooted-edible +7
descendant each compared with both controls; and real late producer-supported
leaf/seed/fungus meals increase by ≥5 in a day22–35 window in at least one case
per size versus both. Zero/tiny one-case shifts, geometry or observation alone,
arrivals without offspring and a single active food arm are not admission. A pass
is not release: larger heldouts plus normal product / public / old save checks.
