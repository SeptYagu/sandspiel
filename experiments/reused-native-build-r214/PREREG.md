# R214: cold native CI repetition against one runner-local build

No production workflow, dependencies, compiler flags, actual world, environmental mechanics,
seed ordering, puzzle or GPU, user device, external binary execution, non-GitHub builds,
new caches, cross-job binary artifact, user data or deploy. Objective real bottleneck:
the four R211b official identical-source/current-lock jobs compiled independently for a
total Cargo-reported 152.40 s compared with 176.91 s actual test execution. The six R213
equivalent-scope matrix arms report 208.27 s repeated compilation compared to 263.31 s
real tests. Those numbers are measured job subtotals, not wall time saved by a candidate.
One narrowly isolated comparison for future identical native binary matrices only.

R211b test-only observer and Node fixture are copied byte-for-byte from its authenticated
public test branch. Same parent stock, exact pinned stock compiler + Cargo.lock + fixtures.
Current conventional reference uses fresh target, separate existing stock four-arm
cargo test processes and original existing real water guard per matching isolated job.
Batch on an identical runner class starts fresh, checks at least four logical CPUs, compiles
all its test code once on that very runner and selects only the own generated Cargo
test artifact under that run's fresh target directory. Execute exactly four existing
unchanged one-thread real stock field tests concurrently with separated environment/report
paths, and run its identical water-flow guard once. Measure and recheck the binary SHA
before/after on its own runner; no transfer or run of an executable from an artifact.
Other experiments with distinct per-arm compiled physics/flags are not eligible to share.

All four native JSONs and recipe JSONs must be byte-for-byte identical, counts of actual
existing guard cases equal and true observed water/physical evidence unchanged; match the
previous R211b authenticated stock snapshots separately before interpreting runtime. Record
each timed phase using monotonic local clock from before dependency lock and input creation
to after actual tests and guard. Reference sum is measured runner-step occupancy, not CPU
time or invoice minutes. Batch must be <=80% of summed reference measured steps and <=130%
of longest one reference step before it is worth adopting for this workload. Independently
report true job timestamps including setup/artifact costs and observed elapsed on this single
matched CI run; no broad wall-clock claim across scheduling or different recipe/model case.
Any speed with state or guard discrepancy is rejected. Exact use is for internal native
verification only, not ecology progress, display fps, physical GPU/hardware, product
performance, formal workflow change, cloud state or publication. Existing production path
remains untouched even on a successful experiment.
