# Automatic follow of eligible Sandspiel releases

This is a cloud-side observation-release gate. It cannot initiate an SSH session,
start a process on UZ801, or write production refs. The existing public
.github/workflows/uz801-release.yml and uz801-dist are strictly read-only here.

## Scheduled coordinator

Start the unique existing root observation job (at most every 15 min). Use a
private 0700 **durable** cloud directory for its single ledger JSON; keep it
separate from the pilot checkpoint, public output and Git. On that job read the
running observer's independently known start-event ENGINE source and COMPAT_ID
(not a random browser save). `
python3 -B experiments/uz801-pilot/follow.py \
  --ledger /absolute/private/observer-follow.json \
  --active-source ACTIVE_ENGINE_SHA --active-compat ACTIVE_COMPAT_SHA \
  --record
`

For a source other than the active one, this verifies fresh official marker
vs the latest uz801-dist branch, exact official push/run/Browser smoke/Publish
success, and all public dist file bytes compared against the Git blob tree.
First verified source+dist memoizes its manifest in the ledger to avoid
re-fetching unchanged large files; on every attempt re-read the markers, dist
head and formal run. If marker/run/dist disagree or the site is changing, no
write happens. This does not treat branch HEAD as a public release. No synthetic
promotion or change to public workflows.

To stage the ARM-only CI workflow, add --apply via ephemeral GH_TOKEN from an
already authorized coordinator session, or add --plan-json and consume the
connector's proposed tree/commit/ref using the authorized GitHub connector; do
not save an API token, use a forwarded token, or install one on UZ801. If the
private route uses the connector, double-check the fresh live public marker
just before creating the ref. Operations:
1. Base Git tree from official exact source and overlay the supplied paths.
2. One commit with the official exact source as its only parent.
3. Create, do not update, refs/heads/dot/uz801-observer-follow-<40-character-source>.
   After a conflict/race re-read the ref and verify exact parent and the full
   tree; do not force push or create a second branch. Candidate workflow listens
   only on that branch, permissions contents: read, and has no deploy action.
4. Continue inspecting the same head. If transient GitHub failure retry this
   command; it reuses the deterministic branch. Repair a real test regression
   independently and do not install an unverified artifact. A one-time GitHub
   rerun of the same failed job is safe for an actual infrastructure failure
   once logs support that diagnosis; the controller does not run a retry loop.

When an exact successful candidate appears, get the single official Actions
ZIP with same successful workflow source/build. Use --artifact-zip if fetched by
the connector; otherwise auth is required to obtain CI ZIP bytes via GitHub.
Controller checks archive transport digest, ZIP entry safety, complete
SHA256SUMS, raw ARM64/Linux/glibc ELF, exact BUILD_SHA/ENGINE_SHA, tests and
COMPAT_ID. --export-zip can then materialize that single validated artifact
privately for root, without writing or transferring anything to UZ801.

When the report says ready_for_root_preflight only, repeat with
--record --mark-deploy-attempt to take a one-shot ledger lease for that source
(60 min minimum between device swap attempts). Running observer stays in place
until preflight verifies single unit, healthy site/resources, safe stop and
current checkpoint path, source and absolute unchanged 24h window. Keep old
executable + checkpoint together underneath dedicated rollback path, then use
new observer --check-state; require actual tick/map/seed, only then do bounded
5 TPS warm-up and resume safe pacing. On failure keep/return to last approved
pair and log exact reason, no automatic retry loop. Root alone operates the
machine or sends pause/terminate; ordinary watches are reads. User stop,
project changes, or the trial cutoff supersede pending follow.

## Compatibility of a genuinely new engine

The artifact's COMPAT_ID covers the Git crate tree, resolved dependency lock,
codec and compiler. Treat mismatches as **incompatible** even if binary
launches or looks similar. Never edit a state's header, stick a legacy
checkpoint into a new format, or discard a live world to pass a gate.

To unblock an actual engine upgrade:
- Build a source-specific converter with old+new checkpoint readers in an
  isolated experiment branch dot/uz801-observer-migrate-<exact-new-source>,
  not in public production. Include exactly one Actions artifact named
  uz801-observer-migration-<that-branch's-build-SHA> with a native
  checkpoint-migrate ELF, MIGRATION.json, and SHA256SUMS.
- The private exact Action **Verify paired observer migration** tests real
  Riverbend/supported fixture, same-tick old restore and old fields preserved,
  compatible cross-tick continuation, decode by the new observer, invalid input
  does not touch old files. Publish a tested positive tick with these boolean
  keys: old_restore_exact, old_state_fields_preserved, cross_tick_parity,
  real_fixture_round_trip, invalid_input_preserved, output_checkpoint_decodes.
  For intended simulation rule changes, require identical migrated state at
  the switch boundary and compare continued runs against the independent new
  engine replay starting from that state, not against deliberately changed
  ecological behavior. Manifest schema=1 with old_compat/new_compat, new_source,
  new_build, fixture, tested_tick, checks, and preserved list as in gate.
- --migration-artifact ID --migration-zip file --checkpoint-tick ACTUAL_TICK will
  accept only that validated, completed reference and return
  migration_candidate_only (not installed). Make a checksum-verified private
  copy of the actual old state while stopped; run tested converter against copy
  and write a **separate** proposed file in dedicated private staging. Confirm
  unchanged original SHA plus exact new --check-state tick/map/seed and all
  positive field evidence. Only after preflight and explicit device-root
  eligibility switch the binary/state pair atomically; otherwise run prior one.
  Existing world data may not be used as a publishable CI fixture.
- No converter for an unreleased future engine is preapproved; if migration is
  not available or fails, remain pinned to the last compatible world, but
  automatically keep building each eligible official source artifact.

Archived dry-runs use --archived-public CAPTURE_DIRECTORY --archived-dist EXACT_DIST
--expect-source EXACT_PUBLIC_SOURCE and are read-only, barred from applying or
recording. Known v263 also accepts --known-v263-arm --artifact-zip REAL_V263_ZIP
for an end-to-end evidence dry-run. Nothing here reinterprets cached evidence as
a current live deployment decision.
