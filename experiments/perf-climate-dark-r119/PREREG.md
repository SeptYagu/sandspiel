# R119: exact zero-light climate suffix, exploratory CPU only

None of the experiment paths is used in production. The new workflow runs on
one isolated test branch with read-only contents. Its checkout hashes are
pinned and it modifies the stock file only inside the CI checkout. No published
website, save schema, light/heat/food rule or hardware setting changes.

Sunlight uses Q16. An exact zero remains zero for each material, including
test-only transmission settings. The candidate uses the unchanged physical
match and early continues, generated from checked stock. After the exact-zero
boundary it only visits climate-active materials in unchanged column order.
Empty, Gas, Soil and Ice are inactive at zero in this pass, as are the inert
default materials. Water, Steam, Cloud, all three grass/fungal roles and all
four woody roles stay active. Neighbor and temperature reads, RNG, thermal
phase and leaf observations keep stock order. No new scan, cache, board copy
or skipped simulation. We intentionally avoid the weaker rounded-zero cutoff.

**Validation first.** Candidate off must match the previous independently
verified 104 stock replay rows. The direct fixture observes real cold cloud
becoming Ice, real trapped humid vapor becoming Cloud, real Water/leaf
interception and no dark ice heating. It also tests real post-conversion
light below a warm Cloud-to-Water drop. DEPTH on/off and existing test
transmission values 0, 92, 100, 140 are eight exact paired controls. Six
boards compare cells, heat, age, wind, burns, clocks, RNG, weather, shared
bed and actual observation state on every one of 1200 ticks each. Two
unchanged current-recipe openings (fresh 300 spring meadow / 450 winter
wetland, genuine starting seeds/water/minerals, pinned raw grid within each
pair) are tested across day and night. Empty 300 and authored active 450
are mandatory counterexamples. Opening optical snapshot is not later exposure.

**Software gate.** Seven A/B pairs after equal 64 tick warmup, alternating
AB/BA, separately time 384 climate passes and 384 whole native ticks on
independently initialized matched boards. All four ordinary climate cases
must show median gain of at least 3% and 5/7 wins. Both board sizes in at
least one fixed start-phase family must show at least 2% median and 5/7 wins
of whole native tick. No case or mode may show a median regression over 3%.
Report all raw intervals. Exact parity alone is not a speedup. Browser/WASM,
physical GPU and desktop/UHD, real TPS 5×/10×, long load, and release are
separate future gates and require authorization.
