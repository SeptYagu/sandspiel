# UZ801 isolated single-world trial, phase 2

This branch has no release/publish/deployment action. The public v263 engine files
at a276f8cdd584798296f97b66662ea9539b966633 are unchanged; the driver makes exactly
one fixed synthetic 300×300 mixed shore and has no GPU, server, socket, account
data or user worlds. CPU weather still runs. The fixture is not a browser seed or
public-world replay. Tests on an ARM GitHub runner are not UZ801 capacity evidence.

Only after the 10-minute device baseline passes and its transient unit stops:
1. Install the exact checksum-verified AArch64 executable in a dedicated versioned
   directory separately from public site files. Verify available disk space.
2. Use one transient systemd unit, no boot hook or automatic restart. Run with
   its own unprivileged user and state directory (absolute, mode 0700, owned by
   that account), no network, MemoryMax=32M, MemorySwapMax=0, CPUQuota=20%,
   low CPU/IO priority, RuntimeMaxSec=86520, TimeoutStopSec=15, and use the same
   before/during/after guard and static route from phase 1. Check that limits
   actually took effect. The normal exit is in 86400s; wrapper exists for a stuck
   tick/census/disk sync. Stop that unit only if pressure or site goes bad.
3. First: sand-observe --state-dir /absolute/dedicated/state --new --preset riverbend-meadow --seconds 86400 --tps 15
   Resume, only with a verified clean checkpoint and no outstanding phase-1 or
   phase-2 process: same command with --resume, without --new. No other directory
   contents allowed on first run. No auto reset when an invalid or incompatible
   checkpoint is encountered. The configured tick cap is per run.
4. Read structured journal rows every 15 minutes without loading a world yourself:
   verify latest liveness and actual step delta/elapsed, min interval >=200ms,
   peak tick/RSS, memory pressure/swap I/O, temperature and representative public
   route. Minute samples are in transient journal; each modeled day boundary
   also reports actual recorded mite/predator births/deaths. Keep daily summaries
   separately, capped to 14 rolling days and not in public logs. Counters are
   observational, not tagged cohorts; do not infer LIFE-120.
5. Stop cleanly at 24h, capture terminal code and checkpoint tick. If long-term
   continuation is later requested, perform a real reboot/restore or stop/resume
   test and an explicit multi-day retention decision before any boot automation.

Simulation begins after initialization and is paced by actual monotonic start
times, with no catch-up. 9600 ticks are one modeled day (~11 real minutes at 15 TPS, ~32 min at 5).
Checkpoint includes lifecycle stamps, cells, temperatures, RNG and clocks,
weather, shared-bed state and both animal observation histories. Scratch caches
are derived by the next update. No editing, undo or browser fluid field.
Commit occurs via 0600 bounded file, fsync, atomic rename, directory fsync;
SHA256 verifies integrity, and format/engine/map ID plus structural validation
prevent an unsupported or malformed file being silently opened or overwritten.
One valid file plus at most one bounded pending file (<1MiB each); no unlimited
log/state file growth. A prior good checkpoint resumes after interrupted
writes. Per process: every 6h and on orderly shutdown if changed. Sudden power
loss can lose up to roughly six hours; if no completed checkpoint exists,
preserve forensic files. Low-memory/error stops intentionally do not attempt
a final checkpoint. An independently verified ARM build and final device
health remains required before saying long-term observation works.


At 15 TPS, tick starts must be at least 66,666,667ns apart. The default or
explicit --tps 5 is the compatibility fallback; rates share the snapshot codec.
Article-sized metrics samples are unchanged. A soft guard pause does not tick
the world, and consumes the same wall-time window; resume after three eligible
samples, ten seconds apart, does not pay back lost steps. Soft pause: available
memory <72MiB, observer RSS >20MiB, temperature ≥65°C, or 10s full memory PSI ≥0.25%.
Recovery: available ≥80MiB, observer RSS ≤18MiB, temperature ≤58°C and full PSI
≤0.05% if the respective interfaces exist; a lost sensor which caused the hold
does not clear it. Mandatory memory read failure, available <48MiB, RSS >24MiB,
or temperature ≥80°C hard-stop the trial; OS caps remain in place.
An external watchdog can send SIGUSR1 on site or persistent-load trouble and
SIGUSR2 after its own recovery checks. Signals pause/resume the tick loop only,
not the host and never the public process. SIGTERM remains an orderly stop.

## Separate update pipeline for future formally released versions

The monitor first confirms public build-commit marker matches a successfully
tested and published official Actions commit/dist. A new exact public commit
can trigger a guarded artifact-only Actions build on a separate pilot branch
from that commit, with exact crate diff verification. Authorize no other event
or branches for device download, never run a build or install a toolchain on
UZ801. Keep one pending candidate, at most one attempt per source SHA, and at
least 60 min between attempted device swaps; do not queue stale intermediate
releases. Fetch by exact ARM artifact/run and verify source, sha256, validation
logs and ELF ABI before making the candidate visible in an isolated versioned
directory; leave prior binary untouched. No use of write access to production
repos/branches is needed by any UZ801 process.

Compare COMPAT_ID before stopping the current service. It covers the exact
engine tree, resolved dependency lock, checkpoint codec, and Rust compiler.
Public UI-only changes with identical compatible engine lineage can upgrade
without discarding state. A changed ID is not automatically compatible: keep
the verified old workflow/instance and checkpoint; require a separately verified
migration or independent new-world trial. Do not relabel the checkpoint to
force an upgrade. Early pilot files without the compatibility-ID format also
remain read-only backups.
When there is a candidate with matching ID, stop only the observer, preserve a
checksum-verified copy of the latest prior state privately, and ensure the
candidate passes --check-state before running at 5 TPS first. If the new
version fails validation or bounded warm-up, stop it and restore the prior
program and prior checkpoint as a pair. Keep it pinned to prior until the
next distinct accepted SHA; no restart loops. Version switches must not reset
the 24-hour trial's external cutoff, start a second world, or rotate/reset any
public files or services. This workflow is a gate design, not a claim that
an automatic device rollout has yet been enabled.

Riverbend Meadow (河湾草地) is a deterministic first-start option for a new
stateful world. It has a shallow pond and wet meadow plus a connecting raised,
drier bank with organic litter, fallen wood and initial fungi/tree seeds, with
grass, grass seed and a few mites and predators. Nothing is replenished by the
observer; all subsequent changes are the exact v263 engine. The frozen
baseline fixture remains the default for original short tests. Both preset and
seed are recorded in persisted state and are never replaced on --resume.
