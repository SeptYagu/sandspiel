# REPRO-10 mite founder evidence package

Runtime base: public v267 Sandspiel `34169fb5d793ed6dbf741dd193937aaeb153fe86`.
Read-only requirement pin: `5e62d7b3daf299836c3140e0040eff2e1e09ad19`;
none of its doc-only successors are used as runtime code.
Branch (root approval/push only): `dot/test-repro10-mite-2232-r2`.
Exactly one child of v267; the sole workflow listens to this exact push on SeptYagu/sandspiel.
It gets no repository token permissions; cloning uses anonymous immutable SHA reads.
No reused existing preview branch, Code/Work session, deployment, user data, or host write.
No package cache, release, UZ801 service access, preview handoff, ARM build, credentials or secrets.

Screens: grassland/f0-meadow-01 and wetland/f0-meadow-02, 300² vanilla generator maps,
same deterministic simulator seed and four-day standard warm-up. Public one-cell Mite placement
on consistently sampled naturally supported empty cells; exactly 100 founders, no resource gift
other than the ordinary structural mineral already held by each mite. Native calm-fluid world,
all age-dependent modes intact, explicitly production shared beds enabled, no new input after placing F0.
Track distinct real parent IDs and single-cell birth endpoints; natural immigration/other parents/F2 are
not F1. Deaths and sterile individuals remain in all 100. Observe eight game days from F0 placement
with quarter-day resource conservation and parent audit. 8 days exceed max normal age of 63/8 days;
mortality recorded by identity and reason. Tracker-neutrality includes actual public brush and trajectories.
Mite F1 ingestion and 24h survival, maturity, direct F2, grass stock, edible grass and plant-derived seed
germination, predator/fungal stock are evidence, not substitute numerators. Count true births vs census.

Only experiment differs: additional 400-tick Mite brood opportunities between 1200-tick legacy slots,
under same maturity, 3–42°C, food mineral and real supported vacancy, with extra windows requiring at
least 88 energy and two stored water. Normal RNG gate, 36 energy debit (newborn gets 35), one conserved
mineral, one transferred water when funded. Do not force a 10-fold burst: 10 same-tick births under
legacy costs are impossible (36×10 > 100 energy and <10 adjacent vacancies); retained inputs avoid
starvation created by debt. No predator, climate, terrain or grass changes.

`dependency.lock` equals SHA-256 eeaf4db0f8dafb78646ed943f8d9b68b1c4d154206855e318c3337e1c03a40a9
from a previously archived, checksum-verified GitHub Actions v264 engine artifact. The Cargo manifest at
v264 source a276f8cdd584798296f97b66662ea9539b966633 and v267 is the same blob
4bfda35c274d3db48be9f62e002091c1bea04746. Compiler 1.100.1 and versions locked; no regeneration/fallback.
Repo build under stock Actions Ubuntu 24.04 Node 22.16.0. Small isolated evidence is uploaded even when
build/sim/assertions do not complete. `phase=screen-complete-not-release` plus authentic numerical logs
means the experiment finished; it does not mean 10× passed. Review optional `--require-10x` independently
against both finished pairs. Require all preregistered worlds, no pooling or hiding ordinary failing seeds.
Anything destructive to the food web must remain off production, even with a positive direct increase.
Nonproduction screen only; follow up with mixed food-web regression, WASM/browser and real public
release verification if separately authorized with a validated gain.

Revision r2 retains r1 (CI 50549222683, commit 44cf0f539e6067a5091ed6514861fea20142c319) as a failed compile receipt. The sole source delta is a typed `(usize,u32)` tuple in the same production-default assertion; no changed rules, seeds, thresholds, placement, horizon, metrics, toolchain or dependencies.
