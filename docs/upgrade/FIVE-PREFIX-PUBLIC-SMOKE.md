# Five release gates: immutable bytes plus targeted real-entry smoke (read-only)

Keep this auxiliary ref out of master and uz801-dist. Neither tool builds, pushes, deploys, adjusts any service, logs into a device, reads user worlds, or authorizes a release. The scheduled rehearsal uses localhost *only*. Run the public part manually after each separately authorized official release and only when the probe's source, exclusion marker and access are approved. Never substitute a local rehearsal for live acceptance.

Official build: `.github/workflows/uz801-release.yml`, push to master (ignores docs/** and *.md); workflow_dispatch also exists and its publish step does **not** enforce master, so **never dispatch it on this or a validation-only branch**. Its concurrency group cancels in progress. Advance only after the previous stage's complete evidence. Full success includes the final non-force push of a new distribution commit whose only parent is the prior dist, subject `Build <source SHA>`. Static files live in the root of that pushed Git tree, **not** inside the Actions life-reference ZIP: that ZIP contains seven-segment native longevity traces. The official job strips source maps, writes build-commit.txt, validates the fingerprinted CSS, ships WASM and rewrites service-worker.js to retire old service workers. Neither a query-busted marker alone nor RSS/CI success proves normal entry is fresh.

|N|Exact source SHA|Isolated new-case gate|
|---|---|---|
|1|bbc2915cba0352db5eca21be1ba0c001f3d6d919|Select ecological observations, inspect actual grass germination records, clear and export CSV; EN desktop / ZH portrait / EN landscape. Official native/WASM proof is separate.|
|2|eddc2670d5ad7c0c881530bc1374ed9b15067360|Empty/malformed/oversize import messages are file-specific; active synthetic world/save/undo/revision remain intact; separately force an actual IDB write failure and exercise valid backup/recovery.|
|3|045c330529564074a740c497200d2e0da6187445|Lose a real synthetic WebGL context; with recovery panel focused, Ctrl/Meta Z/Y variants cannot modify native cells or undo/redo; recovery export and reload.|
|4|a28c74f5621bf91ab2a431c9adac3f710dcaad72|Click temperature layer and inspect actual renderer output for 20–23 °C, uniform, wide range; soil-water has no samples, turning layer off works.|
|5|2312b582c28ca5ee7554c00e101c5dfe5e79d56d|History chart coordinates match integer labels and values with no duplicates, three viewports × six input populations; actual CSV export.|
   
Once the predecessor is accepted, no other pending source is included in the new stage. First source is **two commits** ahead of f569e5b9a0734df15981a7d3704f3e516dd8a25e (includes its preview workflow); later prefixes are each one clean parent step. The previous distribution before stage 1 is ed38f6b8999ea39a64497506be145d1908e4fc86; thereafter take previous dist from the last verified receipt, never infer it from current remote state.

### Read-only post-publish command (Bash, Node 22, Python 3, git, gh, jq)
   
Set REPO to a clean temporary clone of SeptYagu/sandspiel, PROBE to this validation ref's tests/release-probe directory, SOURCE/N per above, PREVDIST to the saved verified predecessor, RUN to this exact source's official GitHub run, OUT to a fresh directory, and SAND_APPROVED_SMOKE_UA to the **already verified stats-excluded User-Agent**. If the deployment exclusion also needs an authenticated session, real-user access or headers not supported here, **stop**; don't invent a marker or proceed unmarked.
   
```bash
set -euo pipefail
: "${REPO:?}" "${PROBE:?}" "${SOURCE:?}" "${N:?}" "${PREVDIST:?}" "${RUN:?}" "${OUT:?}" "${SAND_APPROVED_SMOKE_UA:?}"
export SAND_APPROVED_SMOKE_UA
mkdir -p "$OUT"; test ! -e "$OUT/manifest.json"
R=SeptYagu/sandspiel; BASE=https://sandspiel.yagu1.us.ci
branch_head(){ gh api "repos/$R/git/ref/heads/$1" --jq .object.sha; }
gh api "repos/$R/actions/runs/$RUN" >"$OUT/official.json"
jq -e --arg s "$SOURCE" '.head_sha==$s and .head_branch=="master" and .event=="push" and .path==".github/workflows/uz801-release.yml" and .status=="completed" and .conclusion=="success"' "$OUT/official.json" >/dev/null
test "$(branch_head master)" = "$SOURCE"; DIST="$(branch_head uz801-dist)"
git -C "$REPO" fetch --no-tags --depth=2 origin "$DIST" "$SOURCE" bbc2915cba0352db5eca21be1ba0c001f3d6d919 6abd4ed221eb7c72641593398d9bdf582d602ddd 88400944297bd7aca37f7fd5285c8c4c61b56878 f50365e02243ff7ea0b85bec4a21dd6f93f1a5af 500ac3c7e5a63c1d389d4661a0e22b330a5c6343
python3 "$PROBE/verify.py" --repo "$REPO" --source "$SOURCE" --dist "$DIST" --previous-dist "$PREVDIST" --base "$BASE" --out "$OUT" | tee "$OUT/bytes.json"
jq -e '.file_count==55' "$OUT/bytes.json" >/dev/null   # If packaging changes, investigate rather than waive.
npm install --prefix "$OUT/pw" --no-audit --no-fund playwright
"$OUT/pw/node_modules/.bin/playwright" install --with-deps chromium
export NODE_PATH="$OUT/pw/node_modules"
python3 "$PROBE/ui.py" --repo "$REPO" --source "$SOURCE" --stage "$N" --base "$BASE" --manifest "$OUT/manifest.json" | tee "$OUT/feature.jsonl"
test "$(branch_head master)" = "$SOURCE"; test "$(branch_head uz801-dist)" = "$DIST"
```
   
Stale normal `/`, canonical file, query-busted marker, wrong previous dist or byte mismatch is failure, not a CDN cache pass. No purges, retries that conceal stale routes, or origin fallbacks. The interactive gate travels to the actual site with a fresh isolated profile (not users' browsers), permits only GETs to files in the exact release manifest, blocks service workers/WebSockets and third-party/telemetry paths, verifies response body hash before delivering it to Chromium. This verifies the deployed assets on the actual origin, not service-worker upgrades, general browser caches, device performance or real mobile hardware. Report only what really ran. Keep normal user-side and documented physical-device acceptance where required.
