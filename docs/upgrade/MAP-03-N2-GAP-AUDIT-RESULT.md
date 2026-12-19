# Untreated N2 canopy-opening audit: 22 of 51 natural seeds could legally shed

**Opportunity present, not a gameplay improvement.** In each age mode 22/51 tracked offspring encountered a genuinely open, one-cell downhill diagonal through an empty adjacent side, across 11 of 12 prescribed development worlds. None of the 51 ever reached a native germination-eligible assessment or sprouted under unchanged rules. One motion step has *not* been demonstrated to lead to soil, viable germination, or a rooted daughter. No holdout or live release; no candidate in this commit.

Frozen [gate](MAP-03-N2-CANOPY-SHED-PROPOSAL.md) 16d314737e75abb92cd5197f33dd5164feb9a1b7. Test-only source [450b5508](https://github.com/SeptYagu/sandspiel/commit/450b5508451a46f5734039dce646399d3fdf826f); [Actions 50456581522](https://github.com/SeptYagu/sandspiel/actions/runs/50456581522) **26/26 success**, [aggregate 17297252542](https://github.com/SeptYagu/sandspiel/actions/runs/50456581522/artifacts/17297252542), archive SHA-256 e8f88690af7c4f585ed92b4d0fc8eb073d76c285b3e92ff47b6e845137edf4ee. Checked the test-only sandbox; public remains untouched.

## Distinct individuals first
Numerator = any qualifying opening at the live physical decision, denominator = every natural focal emission by T28800, observed to T48000 (5 days). Not the number of initial seeds, botanical checks or simulation ticks. Normal/age-off gave identical marginal rows; do not pool them to double the independent map sample. F1 IDs are local to a world and are never matched across boards/arms. A/B/C are frozen meadow geometries, not three physics treatments.

| Size / development map | A | B | C |
|---|---:|---:|---:|
|300 / 01|1/2|0/1|3/5|
|300 / 07|1/6|2/4|2/5|
|450 / 01|1/3|1/4|4/6|
|450 / 07|1/3|1/5|5/7|
|**Per-mode totals**|**4/14**|**4/14**|**14/23**|

Per age mode, 49/51 focal F1 had at least one layered-grass blocked decision. Of all 51 F1, 22 ever found a legal gap; 29 never did (including two never blocked there). 21 seeds saw at least one exactly-one-side decision, four saw a both-sides decision (overlap possible); none of the 22 had only a single eligible tick. Four focal seed identities had a recorded end before/by terminal observation; 47 were still alive (censored). Original F0, bed-contact, natural-emergence and rooting outcomes all match the previous [native report](MAP-03-N2-NATIVE-RESULT.md). Keep all denoms in later comparisons, including mothers that did not sustain an original root.

## Event scale, not extra independent seeds
Under ordinary native seed physics immediately after failed shared admission and over two stacked Plant cells, with vanilla staying, each observation reads the left and right same-row and same-side one-lower cells. Boundary counts as blocked; level and diagonal must both be Empty on the **same** side. No extra RNG draws or movement. Per age mode:
- Left only 257,903, right only 300,236, both legal 125,256: **683,395** legal observations, counted once each.
- No legal side: level only 344,336; diagonal only 472; empty level and empty diagonal on *opposite* sides 120; neither 662,307. Total blocked decisions **1,690,630**.
- No natural seed reached a germination-qualified direct/shared bed assessment; no F1 emergence, no continuously rooted F1. These data do not imply the seeds never physically touched any soil. Positive gate concerns local free space only.

Each of the 24 case artifacts contains `gap.json` (lossless chronological tick runs per seed, coordinates and four-bit mask; consecutive ticks can be expanded exactly), `route.json` (actual native event/custody classes with first/last), `outcome.json` (original family and end histories), and `case-summary.json` (maternal bank, birth, first/last blocked and legal observations with exact seed ages, extrema, terminal grid/parked position or end reason, and counts). The aggregate includes both maternal banks and zero-opportunity seeds. All **24 original outcome JSON objects** matched in full. **4,512 paired state checks** matched (188 per world): cells, temperatures, birth stamps, weather, simulation RNG/tick, shared-bed state and parked IDs, and complete native trial ledgers. The first representative alone is not used as evidence for all cases.

**Decision:** the geometric opportunity gate passes on these development worlds. Findings justify a separately preregistered 24-world paired native test of the one existing downhill rule, not an assertion of benefit. No acceptance relaxation or public/hardware action.
