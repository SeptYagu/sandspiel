# Ordinary v264 worlds: the finite grass-upkeep buffer helps founders but is not safe as a default

**Decision: keep the isolated evidence and the measured founder benefits. Do not stage or release the gameplay rule.** Three types of naturally generated terrain have better endpoint founder survival and retention. The same rule loses established natural recruitment in wetlands and loses established-at-baseline predator populations at the endpoint of three matched worlds. Passing CI confirms the measurements, not release eligibility.

## Reproduction

- Public source and generator: `f37829912585c0b737ce0f62fd0c9e63bdd4b584`. Preregistered before sampling: [fixed matrix and gates](GRASS-ORDINARY-BUFFER-PREREG.md), `3e348df1c1138ad69fcc96e9d7801718c5114c83`. Evidence-only implementation `94c2d089418b6c33de45c53618880bd3c2c8d23a`. [GitHub Actions 50463527766](https://github.com/SeptYagu/sandspiel/actions/runs/50463527766), 42/42 jobs (prepare incl. drought/controls, 40 paired, report).
- [Summary artifact 17300131289](https://github.com/SeptYagu/sandspiel/actions/runs/50463527766/artifacts/17300131289), SHA-256 `d43235c45c7cd61d439b677c6ce72ad452ff21abf7de8561f11debe66cf771e8`. Its `ordinary-summary.json` records paired site gains/losses and daily population/lineage counts per world; individual job artifacts additionally contain every accepted/emitted identity, root record, resource compartments and intervention audit. Four ordinary generator terrain types, all four starting seasons, balanced 300/450 boards, two age settings; separate established mixed-basin control. Eight distinct generated geometries reused across seasons as specified; ages are not independent repeats. 40 pairs / 80 worlds, 48,000 ticks each. No surrogate generator, N2, canopy slip, planting, funding, parameter search, post-hoc seed selection, devices or deployment.
- Single change in test mode: in the existing generous, suitable, dry mature-grass band, reserves 2–36, an ordinary one-unit charge must be paid before a subsequent matching one-unit charge can be waived. Same identity stamp and expected reserve required; band exit / invalid reserve / larger charge cancels eligibility. Reserve 1, severe/out-of-band costs and actual drought exhaustion remain real. Grants no energy, nutrient, water, seed or extra birth. Actual waivers below are **events across all qualifying grasses**, not extra surviving individuals or recruited offspring. No RNG in the rule; once a biological state actually diverges, shared simulation RNG paths may diverge. No persistence or performance claim.

## Founders and their true, naturally emitted offspring

Entries are **v264 baseline → same-world buffer**, summed over four seasons separately by age setting. F0 families have the same initial identities/sites across arms. First table: living founders and those still holding their *original* root at day 5; site-level losses are counts of individual baseline winners despite any net benefit. Daughter seeds are followed independently *within* each arm; births through tick 28,800 have follow-up through tick 48,000. Rooted F1 means continuous original support (including same host for shared beds) for at least 9,600 ticks after genuine emergence, not a brush placement, guest arrival or pending seed.

| Terrain | Age | F0 families per arm | F0 alive | F0 original root | F0 observed life, summed ticks | F0 losses (alive/root, sites) | Real waivers |
|---|---|---:|---:|---:|---:|---:|---:|
| grassland | normal | 124 | 98→100 | 84→92 | 5435384→5477752 | 10/10 | 16080 |
| wetland | normal | 88 | 86→87 | 78→79 | 4197752→4199968 | 0/2 | 53053 |
| mountain | normal | 94 | 57→65 | 53→58 | 3605144→3666664 | 4/6 | 4500 |
| desert | normal | 0 | 0→0 | 0→0 | 0→0 | 0/0 | 0 |
| basin | normal | 100 | 99→99 | 87→86 | 4752056→4752056 | 0/1 | 10 |
| grassland | off | 124 | 98→100 | 84→92 | 5435384→5477752 | 10/10 | 16080 |
| wetland | off | 88 | 86→87 | 78→79 | 4197752→4199968 | 0/2 | 53053 |
| mountain | off | 94 | 57→66 | 53→57 | 3616888→3670816 | 3/6 | 4338 |
| desert | off | 0 | 0→0 | 0→0 | 0→0 | 0/0 | 0 |
| basin | off | 100 | 99→99 | 87→86 | 4752056→4752056 | 0/1 | 10 |

| Terrain | Age | F1 seeds emitted | Evaluated over soil | Evaluated over organic | Any bed (union) | Eligible bed | Emerged | Rooted ≥1 day | Short still-rooted, censored |
|---|---|---:|---:|---:|---:|---:|---:|---:|---:|
| grassland | normal | 288→285 | 17→20 | 67→76 | 84→96 | 50→67 | 49→64 | 4→5 | 2→4 |
| wetland | normal | 392→394 | 7→11 | 39→30 | 45→39 | 21→19 | 21→19 | 13→11 | 4→4 |
| mountain | normal | 95→102 | 16→21 | 28→18 | 43→39 | 21→17 | 21→17 | 1→4 | 2→0 |
| desert | normal | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 |
| basin | normal | 88→92 | 6→5 | 6→11 | 12→16 | 5→10 | 5→10 | 3→5 | 1→2 |
| grassland | off | 288→285 | 17→20 | 67→76 | 84→96 | 50→67 | 49→64 | 4→5 | 2→4 |
| wetland | off | 392→394 | 7→11 | 39→30 | 45→39 | 21→19 | 21→19 | 13→11 | 4→4 |
| mountain | off | 95→102 | 16→20 | 27→19 | 42→39 | 20→18 | 20→18 | 1→4 | 2→1 |
| desert | off | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 |
| basin | off | 88→92 | 6→5 | 6→11 | 12→16 | 5→10 | 5→10 | 3→5 | 1→2 |

All 306 nominated founders per age mode on the three seeded generated terrain types actually emerged in both arms (124 + 88 + 94); the 100 mixed-basin founders are a separate cohort. Observed life is restricted to the five-day horizon, **not** completed lifespan. Desert had no original seed, no offspring and zero qualifying charge waivers; both arms matched at daily state checks, including simulation digests. Its zeros are not evidence of efficacy.

**Untreated need and response.** Baseline mountain lost 37 of 94 originally emerged founder plants by day five (normal and age-off) and retained only 53 original roots. The buffer increased normal mountain living F0s by eight and retained roots by five; age-off by nine and four, respectively. Grassland and wetland also benefited on net; individual winners and losers coexist. A larger grass population or more emitted seeds did not reliably translate to more recruits: wetlands emitted 392→394 yet bed contacts fell 45→39, true emergence 21→19, durable F1 13→11 (both ages). This is more than a mere decline in occasional contact. Conversely mountain bed contacts and emergence decreased (43→39 and 21→17, normal) while durable F1 rose 1→4. Lower contact is not automatically impaired recruitment. Soil/organic observations are unique seeds encountering those substrates at a botanical decision after early danger/expiry checks, *not* collision counts; a seed can encounter both. Eligibility adds cover/environment/bed checks. No attribution to e.g. physical burial or collisions follows from this table.

## Community and resource gates

Endpoint native standing counts; these are not initial-cohort or offspring-only numbers. The raw/summary files keep start and all five daily censuses, actual births, arrivals and occupancy.

| Terrain | Age | Grass | Seeds | Fungus | Mites | Predators | Baseline positive → buffer zero, by season* | Water | Minerals |
|---|---|---:|---:|---:|---:|---:|---|---:|---:|
| grassland | normal | 1728→1891 | 242→248 | 11→24 | 317→268 | 2→1 | 2: predator | 291196→291196 | 396994→396994 |
| wetland | normal | 3659→3788 | 490→481 | 0→8 | 31→71 | 1→1 | 2: predator | 497466→497466 | 520000→520000 |
| mountain | normal | 325→397 | 78→94 | 0→0 | 97→64 | 3→0 | 1: predator | 84476→84476 | 99754→99754 |
| desert | normal | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | none | 0→0 | 24992→24992 |
| basin | normal | 780→786 | 30→36 | 0→0 | 123→120 | 7→6 | none | 5792→5792 | 6900→6900 |
| grassland | off | 1728→1891 | 242→248 | 11→24 | 317→268 | 2→1 | 2: predator | 291196→291196 | 396994→396994 |
| wetland | off | 3659→3788 | 490→481 | 0→8 | 31→71 | 1→1 | 2: predator | 497466→497466 | 520000→520000 |
| mountain | off | 325→423 | 80→101 | 0→0 | 101→47 | 3→0 | 1: predator | 84476→84476 | 99754→99754 |
| desert | off | 0→0 | 0→0 | 0→0 | 0→0 | 0→0 | none | 0→0 | 24992→24992 |
| basin | off | 781→787 | 30→36 | 0→0 | 121→118 | 5→4 | none | 5792→5792 | 6900→6900 |

*Season index per preregistration (0–3). Loss means the same terrain/season/age baseline had the species at the endpoint but the candidate had none; it does **not** establish disappearance across all historical time, nor its feeding/death pathway. Example: totals for wetland predators are 1→1, masking the loss in season 2. Mountain's predator endpoint is 3→0 in both age modes; mites there fall 97→64 normal and 101→47 age-off. Grassland's standing grass increases 1728→1891 while mites fall 317→268. Basin produced more durable F1 but did not improve the already high endpoint founder survival. Both arms conserved each world's native water/minerals and the separate water-compartment sum at every sampled day, with **zero** budget mismatches. Paired seeding and exact single-rule intervention demonstrate a counterfactual under these settings, but endpoints alone cannot show whether competition, shifted spatial dynamics, RNG divergence or another downstream interaction explains a given population difference. These are native seeded gameplay experiments, not true-device/browser-wind, LIFE-120, or indefinitely persistent-world acceptance.

**Separate next direction, not started:** prioritize grass recruitment itself, not a milder or stronger upkeep coupon. Read-only stage accounting on already archived ordinary-world F1 records can identify where independently emitted seeds stop (never evaluated on a bed / bed but ineligible / emerged but failed to stay rooted). Use that to decide whether the next independently preregistered producer-first experiment should improve availability of germinable soil/organic microsites on ordinary maps or protect actual early establishment; keep feed/consumer and resource gates. Do not add predators, tune this buffer, or claim a mechanism from endpoint counts alone.
