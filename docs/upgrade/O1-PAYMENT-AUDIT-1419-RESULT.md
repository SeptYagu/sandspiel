# P1: every original and alternative legal local landing failed unchanged payment

Diagnostic only. [Preregistered scope at 0dd63f95366c16f42d7b2dbdd17d501bda142ec0](https://github.com/SeptYagu/sandspiel/blob/0dd63f95366c16f42d7b2dbdd17d501bda142ec0/docs/upgrade/O1-PAYMENT-AUDIT-1419.md); [passive observer and workflow source fdd31ad14f4d20a99d32889557e5aa68a5c79ea6](https://github.com/SeptYagu/sandspiel/commit/fdd31ad14f4d20a99d32889557e5aa68a5c79ea6); [Actions 50498379731](https://github.com/SeptYagu/sandspiel/actions/runs/50498379731): 5/5 successful. Compared to [native P1](https://github.com/SeptYagu/sandspiel/commit/2c9baa07ebd2e115b6e2eb0630b2ea6fdc915f52), [archived run](https://github.com/SeptYagu/sandspiel/actions/runs/50496986829). No changed product, resource budget, random draw, device, deployment, or holdout.

## What blocked payment?
- The twelve selected original P1 visits were all on warm and natively permitted substrate: **ten Soil, two Organic**; none on a shoot. Thus native Plant-only below-cell fallback was not available for any original visit; none was rejected due to frost, shoot energy or an invalid direct material. Under unchanged predator charge of one model water plus one mineral in the same donor, **5 lacked only water, 2 lacked only mineral, 5 lacked both**. Equivalently 10/12 had zero water; 7/12 had zero mineral (overlapping). The two moisture-bearing Organic donors had no mineral. A nearby water pixel is not an eligible direct payment source.
- Same-tick survey of distinct other landings within the original radius-4 Manhattan neighborhood (both base and landing inside). Retained native landing/support temperature/material, vacancy/hazard, candidate-centered >=3 mites and zero predators, and actual eight-neighbor meal. Seven of twelve events contained such alternatives; across them **11 event/site pairs passed non-payment checks and zero could pay**. Five visits had no other non-payment-eligible site. This is not an alternative simulation, extra visitation or changed selection probability. Repeated coordinates at different ticks count as distinct events; native patch testing does not prove long-term survival or movement through a wall.
- Conclusion: do **not** implement a local re-aim to one of these alternative legal sites. None of the twelve original sites or their eleven legal alternatives could pay. Do not infer all future maps have no affordable opportunities, reduce costs, inject resources, widen the patch, or claim the whole board lacked resources.
  
|Map|Original visits|Alternative sites passing non-payment checks|Affordable alternatives|Original grass adults alive (F0)|Seed-derived daughters proven rooted >=9600 ticks|
|---|---:|---:|---:|---:|---:|
|grassland-2|9|9|0|8|23|
|mountain-1|1|1|0|17|24|
|wetland-2|2|1|0|32|58|
|grassland-0 (negative control)|0|0|0|13|34|

These are unaltered prey-arm producer results, not improvements from observing. Across the three affected maps, 57 original adults and 105 established daughters as before. All have zero predator admissions. Material totals at each of the six checkpoints (water/mineral): grasslands 41850/56959, mountain 28999/33980, wetland 170105/179336.

|Map|Native tick|Original base x,y|Material|Water / mineral|Temperature|Other legal pre-payment sites|
|---|---:|---|---|---|---:|---:|
| mountain-1 | 118520 | 305, 265 | Soil | 0 / 3 | 19 | 1 |
| wetland-2 | 219312 | 405, 264 | Organic | 4 / 0 | 14 | 1 |
| wetland-2 | 237280 | 355, 260 | Soil | 0 / 0 | 10 | 0 |
| grassland-2 | 211368 | 253, 171 | Soil | 0 / 0 | 16 | 0 |
| grassland-2 | 219792 | 40, 174 | Soil | 0 / 3 | 16 | 1 |
| grassland-2 | 224584 | 268, 173 | Soil | 0 / 0 | 10 | 0 |
| grassland-2 | 226976 | 34, 172 | Soil | 0 / 2 | 9 | 3 |
| grassland-2 | 229368 | 253, 171 | Soil | 0 / 0 | 16 | 0 |
| grassland-2 | 229384 | 39, 173 | Soil | 0 / 1 | 17 | 2 |
| grassland-2 | 232984 | 241, 173 | Soil | 0 / 5 | 11 | 0 |
| grassland-2 | 237760 | 250, 170 | Soil | 0 / 0 | 9 | 2 |
| grassland-2 | 239008 | 210, 176 | Organic | 1 / 0 | 14 | 1 |

## Exactness and retained evidence
- One Actions binary staged exact P1 plus common read-only raw-state sampler; second staged that same source with additional read-only observer. Per board, both replays matched all four archived files byte-for-byte: world, per-seed routes, O1 events and complete P1 diagnostic. Observed vs reference raw six snapshots per board also byte-identical: cells, temperatures, births, RNG, weather, time, shared beds, animal counts, serialized trial. This is not a claim about every transient tick or RAM byte. Each replay used 48,000 normal-age steps. Positive affordable-site fixture (including organic ground fallback), diagonal meal controls, unsupported water, and source-vs-predicate debit matrix passed.
- Event/site payloads including legal alternatives, exact base and below-cell raw amounts, rejection tags, temperature and the enumerated nearby material histogram: [grassland-2](https://github.com/SeptYagu/sandspiel/actions/runs/50498379731/artifacts/17313753248), [mountain-1](https://github.com/SeptYagu/sandspiel/actions/runs/50498379731/artifacts/17314026590), [wetland-2](https://github.com/SeptYagu/sandspiel/actions/runs/50498379731/artifacts/17314415380), [grassland-0](https://github.com/SeptYagu/sandspiel/actions/runs/50498379731/artifacts/17313628795). Synthetic exact-site tests did not alter the ordinary trial simulations. No release, hardware or LIFE-120 inference.
