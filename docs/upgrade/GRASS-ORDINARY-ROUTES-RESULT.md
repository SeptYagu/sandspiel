# Where naturally emitted v264 grass seeds stop on the unchanged ordinary maps

**Observation only, not a release.** Precommitted protocol `d16233ab675406f7c376ccfe95277bd596502e72`. Trace `dbd5fe4c869e59cc4baf8e81dbbbe17c175bf4f0`, [Actions 50464865360](https://github.com/SeptYagu/sandspiel/actions/runs/50464865360), **42/42 jobs successful**. [Summary JSON artifact 17300726933](https://github.com/SeptYagu/sandspiel/actions/runs/50464865360/artifacts/17300726933), archive SHA-256 `182614404dbe6980a7108377652d1dda67de26fe3c3a9ca8002eb07a1be56dfa`; 40 raw per-world artifacts under the same run. Source of baselines: [Actions 50463527766](https://github.com/SeptYagu/sandspiel/actions/runs/50463527766), exact `94c2d089418b6c33de45c53618880bd3c2c8d23a`. The earlier standalone grass upkeep buffer failed both wetland F1 and mountain consumer gates. It stays rejected.

## Design and risk sets

No terrain editing or gameplay candidate. Same F0, native events and unchanged original generator/engine; follow each identified seed emitted naturally by an original focal founder through tick 28,800, observe to 48,000. A true root is the original direct root or the same shared host and its bed, continuously verified for 9,600 ticks. Keep rooted-but-underobserved individuals separate, not counted as failed or established. Four generated terrain types x four starting seasons x two paired age clocks, plus independent mixed-basin experiments (4 x 2). Each generated terrain uses two shared geometries (300/450). These seeds cluster within founders/worlds; clocks are sensitivities, not independent replicates. Deserts have no founding grass seed, hence no F1 recruitment denominator.

The decision record alone cannot detect an unapplied germination opportunity. We tracked actual living seed identity each completed step, whether native grid or a real, exact shared-bed occupant. 'Bed' is the union of a real adjacent soil/organic substrate at these samples and a substrate seen in the native decision path. 'Evaluated' is actual botanical execution on that material after the earlier danger checks; 'eligible' passed native conditions before random roll. This is **not** a complete intra-tick collision history or a measure of nearby empty geometric slots. For all 40 worlds the original baseline report reproduced byte-for-byte against its own archived report: founders, daughters, root endpoints, climate/timing/metadata and six sampled native state/RNG/resource records. Counts below are distinct seed identities, not ticks, global plant counts or simulated deaths.

| Terrain | Clock | Focal emitted | Real bed observed | Evaluated | Eligible | Sprouted | True root ≥day | Lost root before day | Still rooted, short |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| grassland | normal | 288 | 84 | 84 | 50 | 49 | 4 | 43 | 2 |
| wetland | normal | 392 | 45 | 45 | 21 | 21 | 13 | 4 | 4 |
| mountain | normal | 95 | 44 | 43 | 21 | 21 | 1 | 18 | 2 |
| desert | normal | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| basin | normal | 88 | 13 | 12 | 5 | 5 | 3 | 1 | 1 |
| all_generated | normal | 775 | 173 | 172 | 92 | 91 | 18 | 65 | 8 |
| grassland | no age death | 288 | 84 | 84 | 50 | 49 | 4 | 43 | 2 |
| wetland | no age death | 392 | 45 | 45 | 21 | 21 | 13 | 4 | 4 |
| mountain | no age death | 95 | 43 | 42 | 20 | 20 | 1 | 17 | 2 |
| desert | no age death | 0 | 0 | 0 | 0 | 0 | 0 | 0 | 0 |
| basin | no age death | 88 | 13 | 12 | 5 | 5 | 3 | 1 | 1 |
| all_generated | no age death | 775 | 172 | 171 | 91 | 90 | 18 | 64 | 8 |

## What limits establishment?

- Among 775 emitted seeds on the generated maps (normal clock), **602/775 had no observed bed**; 173 reached a bed, 172 were natively evaluated, 92 eligible, 91 sprouted, 18 rooted for a day. Of the 173 with any bed observation, 146 had end-of-step physical support, including 54 with real shared-host support; 27 were seen only at a native bed evaluation. The disjoint full-risk-set counts are **602 / 1 / 80 / 1 / 18 / 65 / 8** (no bed / bed but not evaluated / evaluated but not eligible / eligible but did not sprout / rooted ≥day / lost root before day / still rooted, short). Age-off: 603 / 1 / 80 / 1 / 18 / 64 / 8.
- The dominant observed support directly underneath the 602 normal no-bed daughters was **Plant for 586**, Seed for 15, other/boundary for 1. Of these undelivered daughters **535 were still living as seeds** at the horizon; 66 recorded eaten, 1 detached. Thus do not equate undelivered with dead. The 586 is a within-seed most-frequent category, not necessarily a final cell or proof that moving a seed would have succeeded. In wetland specifically, 347/392 had no observed bed; for 336/347 the dominant support was Plant, and 340/347 remained seeds.
- For the 80 evaluated but never eligible normal seeds, the bed was dry in **every** native check for 76 and lacked fertility in every check for 29 (25 in both groups; 51 exclusively always-dry, four exclusively always-unfertile). These are joint within-seed patterns, not additive counts or an argument to raise every germination probability. Of already eligible seeds 91/92 sprouted.
- Retention is a **separate** issue: 91 sprouts = 18 proven + 65 observed root losses + 8 short-at-end. At emergence, 5 germinated on Soil (4 proven/0 losses/1 short; all direct roots). The other 86 germinated on Organic (14 proven/65 losses/7 short; 77 direct/9 shared roots). Soil has tiny, nonrandom exposure; this is not a causal Soil-vs-Organic survival comparison. Grassland alone had 43 organic losses and mountain 18. Age-off: Soil again 5 = 4/0/1; Organic 85 = 14/64/7 (76 direct, 9 shared). Independent basin differed: 56/75 normal no-bed seeds were eaten; do not pool its fate profile with the generator cohorts.

## One next experiment (proposed only)

Test **reachable seedbed edges in ordinary generated terrain**: redistribute a fixed share of existing surface substrate into exposed, continuous receiving edges adjoining producer patches, instead of increasing total resources, seed output, odds, or altering predators. Make this one opt-in generator-layout arm against unchanged terrain generation with the same map seeds and climates; preserve initial resource totals, founder placements/counts where paired, current worlds and saved-seed version semantics. Rationale is the measured scarcity of physical substrate exposure, particularly in wetlands, not proof that canopy causes every loss or that exposed sites will stay hydrated. Preregister endpoints: emitted-cohort bed reach **and** durable initial F1, both absolute and conditional, per terrain/age. Retain cohort censoring, founders, all community and native resource gates; reject another “more seeds but fewer rooted wetland daughters / lost mountain consumer” result. No additional candidate or tuning, device change, public build/deployment, or LIFE-120/performance claim in this round.
