# R151: portable exact run reduction in real ecology index construction

On the exact still-stock v296 source, once every eight existing
simulation steps, ecology_work::Work::scan rebuilds the producer and
animal work list and soil dynamic vertical range. Most real ground
is persistent contiguous Soil or decomposing Organic. Old scanner
executes min/max ground span updates per cell even in an eight-cell
all-ground group. This change tests one portable exact grouping,
not caching, scheduling fewer steps or changing biology. The scalar
function is the exact original function body (renamed). In a group
of eight all physically real Soil/Organic cells, their direct union
is the same inclusive start/exclusive end range; leave all other
components and order alone. Mixed groups and any tail run original
one-cell match and original visitation order. Rust portable species
comparison, no unsafe memory type-punning, no new state, no added RNG,
no old world codecs, and no production/path change. Active growth,
germination, actual ecology/birth/death, weather and heat are unchanged
by construction but must be checked by real native evidence.

Frozen cases: deterministic 576 diverse valid small Work-input layouts,
with same two scratch objects then real edit and exact comparisons (1152
total), material numeric kinds checked and actual producer indices,
tree visitation, ground and fauna spans exact. Source stock 300 spring
grassland and 450 summer wetland independent current worldgen v1,
canonically recreated from actual bytes & initial heat/evolution seed.
Genuinely active authored 300 and 450 boards include supported Grass,
seeds, finite actual Soil/Organic moisture/minerals, fungi, water, active
mites and predators. Empty and deliberately interrupted odd-tail
450 ground are actual negative CPU controls. Six cases actual 7,200
paired native engine steps each, check every first 128 ticks and
no less often than every 64 afterwards with direct exact current
physical cells, heat, birth stamps, weather, native RNG/age, flow and
biological observation bytes. Same baseline formal native replay before
acceptance; no behavioral approximate hashing. Uses the native physics
build only in GitHub Actions, not on this computer, not a browser or a
true device run. No actual frame-rate, acceleration or ecological
improvement claim from this stage.

One runner nine actual paired measurements per case twice: actual work
index alone in already once-initialized genuine native boards and full
native simulation tick. Same canonical input and warm-up per measurement;
alternating paired order, no runner-to-runner timing comparison. Primary
protected realistic 300 and 450 both need actual standalone paired
median index ≥12% faster (≥7/9 wins) **and** full native median tick at
least 1% faster with ≥6/9 wins each. No known case can be >3% slower
by native matched median. Keep speed-negative results and no claim of
a gain from isolated time alone. Any actual suspicious codec/runtime
or physical mismatch fails regardless of timing. Evidence qualifies
additional independent WASM/software/rendered and real-device steps
where required; never public release or fulfillment of 5×/10×,
REPRO-10 or LIFE-120. This independent work does not replace the
still-open genuine producer and food-web goals.
