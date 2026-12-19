# Z1 — isolated tick-0 results (not a game release)
 
Preregistration [7263fc1](https://github.com/SeptYagu/sandspiel/commit/7263fc1d857df5e9fcccab4de5bbf94ab5b675fc); tested [e871865](https://github.com/SeptYagu/sandspiel/commit/e8718655d9fa1685c3e7a6f8db39321c3de735c1); [Actions #50467578332](https://github.com/SeptYagu/sandspiel/actions/runs/50467578332), [complete seed records](https://github.com/SeptYagu/sandspiel/actions/runs/50467578332/artifacts/17301602649). SHA-256 of unzipped z1.json: a34396e01910b8cb600ffa211a042d749d63f51aafe49970a9611f4a093f21d0, identical from two independent processes. 192 unmodified v1 golden inputs replayed; new recipe holdouts still untouched. Both experimental recipes' 64/64 development maps exactly matched paired stock total water, stored soil water, fertility, soil-cell and grass seed budgets. Native material identifiers and seed payloads matched the old generator. No save handling or live code changed.
 
| size | arm (16 seeds each) | basins | rich seeded banks touching water | longest rich bank (cols) | suitably supported founders / all | suitable surface (cols) |
|---|---|---:|---:|---:|---:|---:|
|300|A old grassland|1|0*|0*|419/419|156–273|
|300|B finite basin|1|2|33–40|138/419|62–71|
|300|C terraced lakes|2|4|13–17|131/419|47–58|
|450|A old grassland|1|0*|0*|624/624|231–409|
|450|B finite basin|1|2|49–60|195/624|92–105|
|450|C terraced lakes|2|4|19–26|186/624|70–87|

*The greater enrichment criterion (surface soil moisture ≥5 and mineral ≥6) intentionally does not classify stock grassland as a concentrated rich bank. Zero does not mean no living or fertile soil. Soil eligibility uses the separate wider MAP-00 proxy; neither metric demonstrates real germination.
 
All 16/16 in all four candidate size/family groups met both distinct prespecified signatures and all per-map static gates; alternate-family signatures matched zero. Each group had 16 distinct pairs of water extent/rich extent. There was no reroll, tuning or relaxed gate. Closed impoundments only, not running rivers. This is development evidence that substantial resource zoning and disjoint landscape structures at fixed budgets are possible. It is **not** yet evidence that new maps are easier for players' producers.
 
**Important separate regression revealed by the census:** all development controls had a viable startup seed substrate (1,043/1,043). Only 333/1,043 (single basin) or 317/1,043 (terraced) seeds did in the new recipes. Most non-bank topsoil was stored with zero moisture while the remaining founder budget was scattered across exposed columns independent of suitability. This is a spatial initialization cost visible at tick zero, not measured deaths or a native day-4/day-12 endpoint. Do not call Z1 an ecology improvement or general replacement. Retain the closed-basin architecture for comparison.
 
Next: preserve the Z1 results as recorded and the existing protected save/replay/holdout. Separately preregister a finite mesic transition vs founder-placement contrast on the frozen layouts with a no-regression founder-access/coverage goal and a nonzero dry refuge; prior to any production change, independently validate the chosen recipes' fixed holdouts and actual matched engine day 0/4/12 outcomes, eligibility versus germination versus retained juveniles. Old E1/N2 and seed/canopy rules stay closed. No production branch, public site, physical device, existing world, or scheduling change. No public release during the Riverbend transaction.