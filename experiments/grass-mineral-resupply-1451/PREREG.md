# R35: Recover naturally available mineral for a grass seedbed

Controlled GitHub Actions experiment, not deployed. Exact v267 stock engine
`34169fb5d793ed6dbf741dd193937aaeb153fe86`, documentation-only parent
`5e62d7b3daf299836c3140e0040eff2e1e09ad19` / tree
`32fdcf53d746c120ca0763bc09464466d419b60b`. Default worlds and all organisms
other than the potential indirect effect of soil fertility remain unchanged.
No change to habitat generation, opening resources or seeded animal/grass
counts, normal lifetimes, stock climate, direct plant intake, germination,
movement, RNG draws by the rule, or save fields. Work with ordinary game
units; do not reinterpret a transfer as a new seed, an observed meal or a
proved mature grass response.

## Single causal contrast

Stock v267 `soil::step_rows` moves mineral slowly through warm, wet **horizontal**
Soil bonds with a gradient of at least two. Downward water percolation and
upward capillary rise move existing water only. `botany::transport_at` takes
actual N directly from adjacent Soil; its reserve reach to a further soil
cell is water-only. Direct germination also takes N from its actual warm
moist bed. The single new rule applies in the ordinary existing warm wet Soil
scan to a literal Soil with N0 or N1 immediately under an actual Grass or Grass
Seed cell. If the **immediate adjacent Soil below** is independently warm
and wet and has at least two more N, debit that specific lower cell one and
credit the upper cell one. No change to water/temperature/age or thermal and
particle flow. Unlike general upward diffusion through a column, an eligible
accepting bed has a crop above, so it cannot act as the neighboring lower
donor for another vertical exchange in the same pass. A lower soil donor
always retains at least one N after this debit. Frozen, dry, void, Organic,
hard surfaces, bare topsoil, same or inverse gradient, rich beds and edge-only
outer cells do not qualify. No issue of extra nutrient or water.

Distinct from R21 (observed an unusually strict third-face water delivery, no
new uptake rule) and R15 (paid emergence by consuming living Organic-cover
opportunity). It is ongoing real neighboring Soil redistribution, not adding
or rearranging an opening supply as done in the earlier paired WORLD-02
trials. It neither allocates N to a mature seed head nor changes number of
outcomes per terminal conversion like the retired R34 route. R34b's 1816/1817
N-zero tips make such a head-only split untenable; they do not establish the
present rule will help, or that W/N access was the cause of previous effects.
Returning fertility locally is a hypothesis to compare, not a guaranteed
means to reach 1000 seeds and not a new map recipe.

One native guard job runs before any matrix jobs. The same Soil/Plant/Seed
board receives one actual `soil::step`: check exact changes of those two
N bytes only, same W/heat/marks/RNG, conserved global W/N and no stock transfer.
Actually germinate the stock physical seed using ordinary deterministic RNG
retries; record same seed→new real Plant; separately show an existing
same-owner grass drinking its ordinary stock bed takes this N only in the
treatment. No mutated treatment RNG or alternate conditions. 14 physical
negative cases and one stock-mode baseline for each positive. If guard fails,
don't launch the ecology matrix; diagnose the isolated test only. Compare
compiler/setup failures separately from measured weak effects/regressions.

## Frozen pairs and gates

14 pairs, each actual stock vs one candidate; 37/35 normal game days over
six direct-original grass founder panels and two map sizes. Four 301×17
100-F0 panels lock genuine R33b stock state/daily/fates (0,1,4,5); independent
founders 16 (same supported layout, summer mixed, simulation RNG 82627) and
17 (autumn plain, RNG 97021) are fixed before any result. Keep membership
100, actual normal life, count true independently emitted physical F0 seeds
only; no starting seeds, imported lineages, reused positions or clones.
Map pairs compare exact v1 starting board/heat, initial seed count, ordinary
watershed, RNG state and evolving season; 300/450 each include two frozen
parity controls (spring grassland h1 and wetland n2 from R32b) and two fresh
fixed seed texts `mineral-resupply-20261220-{size}-n3/n4`: autumn grassland
and summer wetland. Each member of every pair uses the exact same setup.
Ordinary maps contain initially placed seeds but do not count them as births
nor substitute them for the 100-founder requirement. Full valid read-only
28 native pair receipts, one guard, total W/N ledger at every same-age day,
and rerunnable paired analysis required; do not replace failed cases.

Report every actual soil debit receipt as move count, histograms of donor
pre-N 0..15, upper N0/1, planted Grass/GrassSeed, exact same registered
owner/birth and exposure timing. Among measured true F1 (founder panels)
or true G2 (ordinary maps), link exposure on initially depleted Soil to
actual same-lineage +7 edible state rather than any replacement at the same
coordinate. With that sample, "corroborating exposure" is not direct
uptake evidence or causal individual survival in the full world; scope for
actual uptake proof is the two mechanical native guards. Record day-7
right-censoring and absolute rooted/edible with denominator, week 4/5 actual
exposed rooted live leaf tile-days and full days without, true unmodified
mite bites and independent one-day mite offspring, founded mite lifetime
and direct offspring where actually placed, and real fungi day counts. Do
not confuse real fixed seed meals with physically persistent edible leaves.

Initial safety gate per matched pair, no pooling over material losses:
late combined edible must be at least 90%, real bites 85%, true new seeds
95%, daily two or more additional no-forage days not paired with a week
forage loss, no 3+ loss at +7 edible if original≥3, or 4+ loss at +7 rooted
if original≥5. Individual late week with ≥20 real baseline meals keeps at
least two thirds; normal founder lifespan at least 95%, unchanged-logic
placed mite lifespan at least 95%, offspring at least 85% for baseline≥5,
one-day offspring drop not both ≥4 and >25%, and do not wipe recurrent mite
or fungal late living groups or cut terminal fungi with baseline≥5 below
half. Exact six founder F0≥1000 is reported **separately**, not a claim from
safe local incremental improvement and unrelated to the separate mite target.

Overall review-only gate: no marked harm on any pair. At both sizes, both
fresh maps see ≥20 true moves each, collectively see ≥2 edible age7 same-
lineage exposures on formerly zero-mineral sites, improve +7 edible at
least two and improve its eligible fraction (baseline zero allowed),
retain root7, neither late-week aggregate rooted edible stock declines,
and at least one fresh pair has higher late foliage. Both fresh F0 panels
see ≥20 real transfers, no durable edible decrease, at least one has
more actual emitted seeds. Any other mix, inconclusive exposure or ecology
declines is not an independent release. No threshold changes or handpicking
after reading results. Even a screened increase needs formal exact source,
dist, public build and applicable independent device/functional review below
this read-only evidence lane; no device use or releases here.
