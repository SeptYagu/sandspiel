# N2 development factorial: finite grass conservation helps mothers alone, not a combined rescue

**Decision: preserve the isolated mature-grass conservation result as a separate lead; reject combined holdout/release.** A real positive F0 increment was found without adding reserves: the buffer alone kept all 24 original mothers alive at day five (baseline 21) and retained 14 original roots (baseline 10), with no paired losses on either endpoint. But just 4 natural focal seeds reached real substrate (baseline 11), none established; it is **not** a confirmed default change. With canopy slip, five daughters sustained their exact original roots for >9,600 native ticks, but all were in map 01/C/bank 1; map 07 still failed, and five specific baseline-surviving mothers were lost. No map, weather, seed count or habitat was changed between factors.

- [Preregistration 406c1fd3](MAP-03-N2-GRASS-BUFFER-PREREG.md); frozen candidate/source [239b3038a67ae4445aec21a378a0836ba4ecf0a5](https://github.com/SeptYagu/sandspiel/commit/239b3038a67ae4445aec21a378a0836ba4ecf0a5); [Actions 50461085867](https://github.com/SeptYagu/sandspiel/actions/runs/50461085867), **26/26 jobs passed**. A preliminary microfixture incorrectly compared the real RNG **and generation byte** at different death times. Only that fixture was corrected before any new matrix data: the two actual RNG words agreed at the original assertion; same-time control comparisons still cover the entire state.
- [Aggregate artifact 17299057409](https://github.com/SeptYagu/sandspiel/actions/runs/50461085867/artifacts/17299057409), SHA-256 `0ae559c6748df2209a745ec793f060ec01f6df7164a36228a15535870de5d777`. All 24 case artifacts contain the four raw outcomes, route, gap, shed, actual budget counters and case summaries. Compact readout of this already-completed artifact (no new simulation) [50462602780](https://github.com/SeptYagu/sandspiel/actions/runs/50462602780). Historical none/slip outcome, route, gap and shed JSON objects matched complete archived objects from 50458064484 in **every block**. 96 measured worlds plus their independent passive twins; 188 state/identity/coupon/cost parity checkpoints per measured world (18,048).
- All four treatments in every block received identical actual board/heat/seed inputs and starting resources plus the original numerical static tests. Each has two original maternal banks and 18 actual seeds, five days, native T48000, focal emissions through T28800. Both age settings ran; **these tabulated endpoints agreed in both, not twice as many independent observations**.

## Per-age totals

|Arm|Born|Reached substrate|Eligible / germinated|Strict original-root F1|F0 alive / original root continuous|
|---|---:|---:|---:|---:|---:|
|Neither|51|11|0 / 0|0|21 / 10|
|Slip only|74|33|4 / 4|3|17 / 8|
|Buffer only|50|4|0 / 0|0|24 / 14|
|Combined|77|25|6 / 6|5|18 / 10|

Natural focal F1 are recorded by lineage **within each arm**; don’t match their numerical identity across different histories. In the combined arm all five strict F1 were in the original matched-open family, direct root, bank 1 of map 01/C. At 300 their uninterrupted intervals were 39,984, 39,896 and 39,864 ticks, alive at T48000; at 450 they were 36,008 and 19,760 ticks, no longer alive at T48000. A sixth actual sprout in 300/07/C bank 0 had a direct root for only 1,920 ticks and was no longer alive at the horizon; it is **not** a right-censored near-pass or a qualified F1. Slip-only’s 300/07/B sprout had been right-censored at 3,184 ticks; the combined arm did not reproduce that sprout in that block.

|Size/map/layout|Neither|Slip only|Buffer only|Combined|
|---|---|---|---|---|
|300/1/A|0/0/0/2/1|1/0/0/2/1|0/0/0/2/1|0/0/0/2/1|
|300/1/B|0/0/0/1/1|0/0/0/1/1|0/0/0/2/1|0/0/0/2/1|
|300/1/C|0/0/0/2/1|4/1/1/2/1|0/0/0/2/1|5/3/3/2/1|
|300/7/A|1/0/0/2/0|3/0/0/1/0|0/0/0/2/2|2/0/0/1/1|
|300/7/B|1/0/0/2/1|2/1/0/2/0|0/0/0/2/1|0/0/0/2/1|
|300/7/C|1/0/0/2/1|1/0/0/2/1|0/0/0/2/1|1/1/0/1/1|
|450/1/A|1/0/0/2/1|1/0/0/1/1|0/0/0/2/1|1/0/0/1/1|
|450/1/B|2/0/0/1/1|1/0/0/1/1|2/0/0/2/1|1/0/0/1/1|
|450/1/C|3/0/0/2/1|8/2/2/1/1|2/0/0/2/1|9/2/2/1/1|
|450/7/A|0/0/0/2/1|3/0/0/1/0|0/0/0/2/1|1/0/0/1/0|
|450/7/B|2/0/0/1/0|4/0/0/2/0|0/0/0/2/1|0/0/0/2/0|
|450/7/C|0/0/0/2/1|5/0/0/1/1|0/0/0/2/2|5/0/0/2/1|

Cells above: number of focal seeds reaching real substrate / actually germinated / strict F1 / day-five original mothers alive / original maternal roots continuously retained. In these specific worlds there were **zero buffer-only substrate contacts in every 300 block**; its four contacts occurred at 450/01/B and C (two each). No F1 shortage should be masked by improved old-mother statistics.

## Paired mother and root contrasts (banks zero-based)

* **Neither → buffer:** three previously deceased mothers now alive: 300/01/B:0, 450/01/B:0, 450/07/B:1. Four newly retained original roots: 300/07/A:0 and :1, 450/07/B:1 and 450/07/C:0. No lost living mother or previously unbroken root, at either age setting.
* **Slip → combined:** gained living mothers 300/01/B:0, 450/07/A:0, 450/07/C:0; lost 300/07/C:0 and 450/07/A:1. Gained retained original roots 300/07/A:0 and 300/07/B:1; lost none vs slip. That is a net +1 mother, **not restoration of the baseline cohort**.
* **Neither → combined:** five lost previously living mothers: 300/07/A:1, 300/07/C:0, 450/01/A:0, 450/01/C:0, 450/07/A:1. Two gained: 300/01/B:0 and 450/07/B:1. The combined arm recovered only two of the five original slip losses, 450/07/A:0 and 450/07/C:0, and lost two other mothers. The equal aggregate root count 10→10 hides a gain at 300/07/A:0 and a loss at 450/07/A:0. See the [historical slip-only paired losses](MAP-03-N2-SHED-DEV-RESULT.md).
* Difference in mother-survival count attributable to adding buffer was **+3 without slip but +1 with slip** (descriptive interaction −2). Root changes were +4 versus +2. Strict F1 changes were 0 versus +2, entirely concentrated on one seed/layout/bank. These are controlled descriptive contrasts for these fixed development maps, not universal or statistically independent population estimates.

## Cost proof, resources and collateral changes

Only the sparse per-world positive-cost bookkeeping changed; no direct RNG consumption, nutrition or photosynthetic income. Normal-mode summed eligible unit charges / actually paid / waived: buffer only **676,497 / 586,844 / 89,653** (13.3% waived); combo **657,209 / 562,007 / 95,202** (14.5%). Every discount needed a previous payment with matching site, native birth and remaining energy and was single-use. Interrupted eligibility or a changed reserve/stamp invalidated a coupon. No assertion that half of *all* events were waived. Native isolated wet, hot/hazard, young, old, expired, seed and fungus controls remained unmodified; actual bright and dark dry-stem fixtures died of exhaustion even under the buffer at a later finite time, and a final 1-energy debit could not be discounted. The microproof bounds **positive baseline charge events**, not hypothetical wall time without native charge opportunities.

Modeled whole-world water and mineral totals matched in every paired daily census (not just in a cancellation across worlds); terminal sums per arm/age were **195,870 water and 207,912 modeled mineral**. This does not mean every local patch retained the same moisture. Final summed living-grass cells in neither/slip/buffer/combo were **2,954 / 1,998 / 3,453 / 2,518**; mites **42 / 144 / 48 / 107**; fungi **20 / 1 / 27 / 0**; predator cells **1 / 0 / 0 / 0**. The unchanged fungal and predator *rules* do not imply no indirect ecosystem effect. Other stock and daily counts are archived, including downstream changed states.

**Separate future lead, not executed:** independently confirm the buffer alone against neither on different ordinary maps and substrate types, retaining full same-parent natural births, contact, germination, original-root establishment, food webs and water/mineral audits; identify or rule out a reproducible loss of substrate access before proposing a default. Do not treat this as permission to tune another threshold, start a combined holdout, or deploy. No evidence of LIFE-120, long-term population viability or real-device throughput from these five-day development cases. Master, uz801-dist, public v264 and the pinned Riverbend device observation were untouched.
