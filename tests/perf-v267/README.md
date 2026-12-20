# v267 exact-archive admission: not a speed benchmark

Source `34169fb5d793ed6dbf741dd193937aaeb153fe86`, [formal GitHub Actions build
50540227244](https://github.com/SeptYagu/sandspiel/actions/runs/50540227244),
`uz801-dist` `9ec76e1b7155b82fb6a67d31f3776e1885496458`, tree
`56ad44c7fe969e5cc0891ee1e99de6ccd4518c20`. The lock identifies every one
of the 55 accepted published paths by size, Git blob and SHA-256. It
includes the exact worker and both full fragment shader strings from
the emitted browser solver bundle, not a guessed driver/renderer
profile. Extract that Git tree into a fresh directory; no `.git`,
extra files, cache or replacements. This addition makes no change to
the game, renderer choice, lifespan or release workflow.

## Gate A: fixed-step deterministic state (not timed)

The checkout and the capture tool never install or build the game. Each
leg serves just the exact archive via an ephemeral loopback HTTP
server, runs the original app and worker with a fresh browser context
(service worker disabled), ignores non-loopback requests, and uses the
original app's pause/reset/undo/wind path. A step is the engine's real
`u.tick`, not a deadline or screen frame. The fixture is a fixed
reconstruction of fire and gas at both sides, separate water (488) and
minerals (9), and seeded RNG. The trackable fire/gas centres are renewed
every 120 steps. The full pair stops with 1,200 completed CPU steps,
1,200 real ordered exchanges, and 1,199 applied wind replies; the
last reply is deliberately pending behind an engine step that did not
run. One outstanding difference explains this; it is not packet loss.
No hidden tabs, retry, context loss, a fallback solver or incomplete
proof are admitted. Corrupt/missing receipts exit nonzero.

| Adapter/backend | Default must be | Control | Supplemental control |
|---|---|---|---|
| Intel UHD 630 D3D11 in headed Edge | no wind parameter at all, active packed clamp shader | `wind=worker`, active packed legacy | `wind=worker-packed-clamp`, active packed clamp; not a substitute for default |
| GTX 1070 Ti D3D11 in headed Edge | no wind parameter at all, active packed legacy | `wind=worker`, active packed legacy | none |
| GitHub software Chromium | no wind parameter at all, active packed legacy | `wind=worker`, active packed legacy | none; only 24 steps on 300 world |

`wind=` is not the default, just as `wind=worker` is not the default.
Main and worker must both report the same real unmasked renderer. The
active shader is identified from the fragment source of actually drawn
programs; a worker marker or a linked but never drawn shader alone does
not count.

Each run emits losslessly compressed NDJSON files containing raw
ordered species/burn input bytes, the valid received GL rectangles,
and the full actually applied RGBA8 state reconstructed only from
real WASM writes after checking previous inactive bytes. May require
scratch storage; no timed data is produced. Read-only snapshots keep
cells, temperature, birth stamps, actual RNG, weather, shared bed and
statistics before the subsequent wind application. No extra call to
`u.winds()` (the getter is stateful). The GL witness uses actual
`RGBA/UNSIGNED_BYTE` read calls plus the normalized 8-bit RGBA
attachment, checks byte offset or crop geometry, and validates the
worker transfers and the WASM application independently. Compressor
padding and pool remnants are never compared as valid readbacks.
Compare the full bytes, not 32-bit digests. A failed comparison prints
the first logical boundary, step, field, byte offset and small raw
neighbourhood, without destroying raw receipts. Logical producer order
is not an inference about asynchronous callback wall-clock order.

On an approved target, with Edge and Playwright 1.52.0 independently
available (not permission to touch a device), examples:

```sh
node tests/perf-v267/admission.cjs archive ./v267-dist
node tests/perf-v267/admission.cjs plan uhd 450 10
node tests/perf-v267/admission.cjs capture ./v267-dist UHD-default-off uhd default 450 10 fixed-steps-not-timing
node tests/perf-v267/admission.cjs capture-probe ./v267-dist UHD-default-on uhd default 450 10 fixed-steps-not-timing
node tests/perf-v267/admission.cjs compare-aa UHD-default-off UHD-default-on
# Perform matching off/on A/A for each declared true arm and repeat for both
# world sizes and 1/5/10×. Compare on-run pairs for each size/rate.
node tests/perf-v267/admission.cjs compare-arms UHD-default-on UHD-forced-on
node tests/perf-v267/admission.cjs compare-arms UHD-default-on UHD-legacy-on
```

GPU-probe A/A means the same mandatory engine/wire trace in both fresh
contexts, with extra GL queries absent vs present. This is a
non-perturbation test for those queries, not a claim that either
instrumented browser has production timing or that its throughput
is comparable. Cross-arm comparisons require a genuine active-program
receipt on both; compare every A/A explicitly before interpreting any
cross-arm result. Different reference/candidate hashes in a pressure
shader are expected; differences in canonical state are not accepted.

### Optional independent R32UI observation

Stock v267's recorded wind is **RGBA8**, not R32UI. The archived GTX
integer anomaly is not a valid substitute for the canonical stream,
and neither an inactive/fabricated attachment nor a re-encoded RGBA
hash counts as integer evidence. `capture-r32-observe` is opt-in,
physical-only and observes existing native integer read calls only.
It records actual bound unsigned single-component 32-bit attachment,
format/type, coordinates, pack invariants and raw bytes. It never
makes an extra read, rebinds an attachment, or claims it reproduced
the earlier separate diagnostic. Run with identical arguments and
fresh context after an ordinary `capture-probe`. Use
`compare-r32-aa <ordinary> <integer-observer>`: canonical first
difference is a veto, and zero real integer reads is
`NO_NATIVE_R32UI_READS_NOT_REPRODUCED`, not a solved GTX discrepancy.
If reproducing the historical separate probe needs different
instrumentation or an extra read, freeze that separate experiment
first and require a new canonical probe-off/probe-on A/A. Never run
it in timing, conflate its separate data, or add alternate attachments
to the accepted solver.

## Gate B: distinct uninstrumented 5×/10× timing

This artifact does **not** run it, even if a physical fixed-step
receipt eventually passes. Requirements and hardware acceptance remain
open. Only after physical workload and device reservation are approved:
run original bytes with a clean headed browser and correct adapter,
never this instrumented executable, no read probes or forced
presentation/pipeline switches, default URL with wind omitted. Lock
driver/browser/refresh/power state/viewport/seed or save/camera/visibility
and the same actual input; measure 1× control and each staged 5×/10×
arm. Run **15 s actual warm-up**, **60 s of sampling each, old/new
alternated three times**, and a separate **15 min** high-pressure
sustained test, for both 300 and 450. No 300/450 substitution or
real-device replacement by cloud. Keep desktop, old iGPU, Android and
iPhone cohorts distinct. Unsupported worker/backend goes into its
compatibility and actual-speed cohort, not the above ANGLE GPU
differential. Maintain true active ecology fixtures with connected
grass, mites and predators in the separate ecology scenario. The
fire reconstruction in Gate A is only a deterministic wind fixture,
not the full performance workload.

Use the workload list in `docs/UPGRADE-PLAN.md` §2.3: empty, static,
dense sand, dense water, fire/smoke, live meadow, wetland hunt,
temperature layer and continuous brush plus autosave. Keep native
tick count and independent monotonic time, meaningful displayed FPS,
frame P50/P95/P99 and >50 ms share, input-to-visible-response,
wind lag, memory peak, conserved water/minerals, visibility recovery,
no skipped work and no degradation from prolonged load. Verify 5× ≈
300 and 10× ≈ 600 true steps/s against the documented tiers; a
software headless result or timing on the explicit legacy URL cannot
certify the public default. Document the actual SHA, states,
readbacks and artifacts and any unattained tier. No device or new
timing evidence has been collected to stage this protocol.
