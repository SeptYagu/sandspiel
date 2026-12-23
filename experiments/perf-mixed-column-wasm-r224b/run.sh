set -euo pipefail
lab=experiments/perf-mixed-column-wasm-r224b
base=61683be02216b2d00d6deaad335c28002828450e
oldroot=47c038b7266b3138aa0d4e698d39c6ee6ceb4144
oldblob=f3d0e6fadacf613cf2caf3b02b35004e6cd0d088
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-perf-mixed-column-wasm-r224b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$base"
test "$(git rev-parse HEAD^^{tree})" = "$oldroot"
test "$(git -C .base rev-parse HEAD)" = "$base"
test "$(git -C .base rev-parse HEAD^{tree})" = "$oldroot"
test "$(git -C .base hash-object crate/src/dispatch.rs)" = "$oldblob"
test "$(git -C .prior151 rev-parse HEAD)" = 381b65f946bf250fb9669994cb40eafad7f9a161
test "$(git -C .prior151 hash-object experiments/perf-ground-groups-r151/layout.mjs)" = 514d9a40869c98b2482e97b9a48eaca999cf7101
python3 - <<'PY'
import subprocess
from pathlib import Path
d=subprocess.check_output(['git','diff','--name-status','HEAD^','HEAD'],text=True).splitlines()
expected=['M\tcrate/src/dispatch.rs','A\t.github/workflows/perf-mixed-column-wasm-r224b.yml']
expected+=['A\texperiments/perf-mixed-column-wasm-r224b/'+x for x in ['PREREG.md','run.sh','bench.cjs']]
assert sorted(d)==sorted(expected),(d,expected)
stock=Path('.base/crate/src/dispatch.rs').read_text()
old='''                // Two boundaries are common at a thin layer. After three
                // misses in a row, finish this column in one scalar loop.
                // Reassess at every column, including on the next tick.
                misses += 1;
                if misses == 3 { end = h; }'''
new='''                // After three misses in a row, keep evaluating the next four
                // spans cell by cell. Recheck the live classifier only after
                // this bounded interval: a mixed layer can cover settled soil
                // or another stable region lower in the same column.
                misses += 1;
                if misses >= 3 { end = (y + 4 * N).min(h); }'''
assert stock.count(old)==1 and stock.replace(old,new)==Path('crate/src/dispatch.rs').read_text()
PY
mkdir proof
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse HEAD^{tree})" "$base" 381b65f946bf250fb9669994cb40eafad7f9a161 68a106320bf2c4f4b0ac797bf1a4b0046d2e5f9f >proof/source
rustc --version | tee proof/rustc.txt
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
wasm-pack --version | tee proof/wasm-pack.txt
test "$(cat proof/wasm-pack.txt)" = 'wasm-pack 0.15.1'
node --version >proof/node.txt
pnpm --version >proof/pnpm.txt
test "$(cat proof/pnpm.txt)" = '9.15.9'
repo="$PWD"
proof="$PWD/proof"
compile() {
    local arm="$1" work="$2" sha="$3"
    (
    cd "$work"
    cargo generate-lockfile --manifest-path crate/Cargo.toml
    cp crate/Cargo.lock "$proof/$arm-Cargo.lock"
    test "$(sha256sum "$proof/$arm-Cargo.lock" | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
    pnpm install --no-frozen-lockfile
    GITHUB_SHA="$sha" pnpm run build
    cmp crate/Cargo.lock "$proof/$arm-Cargo.lock"
    test -s dist/index.html && grep -q "$sha" dist/index.html
    css=$(grep -oE '/styles\.[0-9a-f]{16}\.css' dist/index.html | head -1)
    test -n "$css" && test -s "dist$css" && cmp dist/styles.css "dist$css"
    test "$(find dist -maxdepth 1 -type f -name '*.module.wasm' | wc -l)" -eq 1
    node tests/mineral-ledger.cjs dist/*.module.wasm
    node tests/grass-stage-census.cjs dist/*.module.wasm
    node tests/straight-material.cjs dist/*.module.wasm
    cp LICENSE dist/LICENSE.txt
    printf '%s\n' "$sha" >dist/build-commit.txt
    find dist -type f -name '*.map' -delete
    printf '%s\n' "self.addEventListener('install',()=>self.skipWaiting());self.addEventListener('activate',e=>e.waitUntil(self.clients.claim().then(()=>self.registration.unregister())));" >dist/service-worker.js
    mkdir "$proof/$arm"
    cp -a dist/. "$proof/$arm/"
    )
}
compile baseline "$repo/.base" "$base" 2>&1 | tee "$proof/baseline-build.log"
compile candidate "$repo" "$GITHUB_SHA" 2>&1 | tee "$proof/candidate-build.log"
mkdir -p experiments/perf-ground-groups-r151
cp .prior151/experiments/perf-ground-groups-r151/layout.mjs experiments/perf-ground-groups-r151/layout.mjs
node experiments/perf-ground-groups-r151/layout.mjs "$proof/layout" | tee "$proof/opening.log"
printf '%s\n' '<!doctype html><meta charset="utf-8"><title>Isolated release WASM parity</title><body>Local official builds, no external network</body>' >"$proof/probe.html"
npm install --prefix "$RUNNER_TEMP/r224b-browser" --no-audit --no-fund playwright@1.57.0
"$RUNNER_TEMP/r224b-browser/node_modules/.bin/playwright" install --with-deps chromium
node -p "require('$RUNNER_TEMP/r224b-browser/node_modules/playwright/package.json').version" >"$proof/playwright.txt"
test "$(cat "$proof/playwright.txt")" = 1.57.0
python3 -m http.server 8840 --bind 127.0.0.1 --directory "$proof" >"$RUNNER_TEMP/r224b-http.log" 2>&1 &
pid=$!
trap 'kill "$pid" 2>/dev/null || true' EXIT
for i in $(seq 1 40);do if curl -fsS http://127.0.0.1:8840/probe.html >/dev/null;then break;fi;sleep 0.25;done
curl -fsS http://127.0.0.1:8840/probe.html >/dev/null
NODE_PATH="$RUNNER_TEMP/r224b-browser/node_modules" node "$lab/bench.cjs" "$proof" http://127.0.0.1:8840 2>&1 | tee "$proof/browser.log"
test -s "$proof/wasm-results.json"
for arm in baseline candidate; do (cd "$proof/$arm" && find . -type f -print0 | LC_ALL=C sort -z | xargs -0r sha256sum) > "$proof/$arm-dist.sha256"; done
(cd "$proof" && find . -type f ! -name evidence.sha256 -print0 | LC_ALL=C sort -z | xargs -0r sha256sum >evidence.sha256)
