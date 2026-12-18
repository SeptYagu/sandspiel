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
3. First: sand-observe --state-dir /absolute/dedicated/state --new --seconds 86400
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
times, with no catch-up. 9600 ticks are one modeled day (~32 real minutes).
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
