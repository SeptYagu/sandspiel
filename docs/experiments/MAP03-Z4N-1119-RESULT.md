# Z4-N: adjacent nursery reservations restore both missing development cases (64/64)

[Preregistration 9de1501](https://github.com/SeptYagu/sandspiel/commit/9de1501b43c47a083d4de5f8b941bd9785926fda) · [exact tested SHA 174da6b](https://github.com/SeptYagu/sandspiel/commit/174da6bd036d947fe08340aa465cd575d4abadc3) · [completed GitHub Actions 50481188116](https://github.com/SeptYagu/sandspiel/actions/runs/50481188116) · [full paired geometry/64 results](https://github.com/SeptYagu/sandspiel/actions/runs/50481188116/artifacts/17307585205). Raw report SHA-256 `c85318ef995e9eff5273ef15b482803dd43364e84e0c14491cb7a97f25d06983`. The five independently frozen Z1/P/M/C/L reports match their exact digests; the second process reproduced the new report byte for byte; 192 old v1 map fixtures passed. No released file changed.

**Decision: pass the preregistered initial-layout screen, not survival or release.** All 64/64 fixed development cases passed every gate, including both formerly regressing Z3-L cases. All four size/landscape panels passed 16/16. This is the same developer panel used to design the family, not a holdout. No native world was advanced even one tick.

With the Z3-L terrain and resource budgets untouched, the constructor found 4,731 disjoint prospective two-cell nursery pairs. All 231 unsuitable founders moved to the planting endpoint of a pair with a directly adjacent protected empty eligible surface site. All 1,831 already-suitable founders with an initial vacancy within two connected steps retained their preselected actual vacancy; those without one were not moved. The 231 occupied pairs remain disjoint; a fixed founder may share a view of a companion but this is not counted as an additional site. No seed was added. For each row, see `nursery.used[].{from,plant,companion}`: both final endpoints have horizontal column and ground height; their column difference is exactly 1, height difference ≤1, and common exposed component and actual vacant occupancy are checked on the final board. The full matching and all fixed witnesses are also in the artifact.

| Measure across 64 developer worlds | Z2-C | Z3-L (predecessor) | Z4-N |
|---|---:|---:|---:|
| All strict static gates, maps passing | 53 | 62 | **64** |
| Suitable original-cohort founders | 2,086 | 2,086 | 2,086 |
| Connected to any vacant suitable site | 2,063 | 2,063 | 2,063 |
| At least one such site within two steps | 1,969 | 1,970 | **2,062** |
| At least two such sites within four steps | 1,986 | 1,995 | **2,046** |
| Actually vacant suitable / immediately shore-adjacent | 14,084 / 163 | 14,084 / 163 | 14,084 / 163 |

Smallest eligible-site free fraction stayed 78.79%; all 163 shoreline vacancy coordinates were identical within their own maps, not just equal in number. Each original occupied founder decile survived. Both dry refuges, same source material and per-column water, separated habitats, original fixed founders, and exact inverse relocation all passed. Relative to the candidate's own pre-placement baseline, near-two founders rose from 1,860 to 2,062 and never decreased in an individual map. Of 2,086 founders, 23 still lack any connected eligible vacancy; one additional founder has a connected vacancy farther than two steps. We do not misstate the measurement as universal access.

**Next evidence needed:** separately preregister a *paired* native normal-engine developmental run on the archived layouts and the same controls (equal initial ledger; no new settlement/feeding/germination rules). Count initial founder survival, actual recruitment with sustained rooting, resource depletion and independent offspring; treat fixed-seed generalization and selection bias separately. No native, unseen seeds, hardware, publication, or automatic rollout in this static result.