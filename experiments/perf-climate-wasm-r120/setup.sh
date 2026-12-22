#!/usr/bin/env bash
set -euo pipefail
p=experiments/perf-climate-wasm-r120
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-perf-climate-wasm-r120
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git hash-object crate/src/climate.rs)" = c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git -C stock-source rev-parse HEAD)" = 788618dc47eff10ae3ad34395cfde6d46741b5ac
test "$(git -C stock-published rev-parse HEAD)" = 0764cfaa4727a269f886bb5596ca53af269c63d0
test "$(cat stock-published/build-commit.txt)" = 788618dc47eff10ae3ad34395cfde6d46741b5ac
mkdir proof opening
printf '%s\n' .github/workflows/perf-climate-wasm-r120.yml "$p"/{PREREG.md,browser.cjs,check.py,fast.rs,install-kernel.py,layout.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
for dir in crate js; do diff -qr "$dir" "stock-source/$dir";done
for f in webpack.config.js package.json pnpm-lock.yaml index.html; do cmp "$f" "stock-source/$f";done
node "$p/layout.mjs" opening | tee proof/opening.log
printf '%s  %s\n' 42b5ff6ac793ffa8df1ce1749176179fade19e5575cffca7cc0628b19d1b0d3a opening/manifest.json | sha256sum -c -
cp opening/manifest.json proof/maps.json
python3 "$p/install-kernel.py" crate/src/climate.rs "$p/fast.rs"
printf '%s  %s\n' d8671bd4c1702234c4781e40126f5afbf1eafbb59f900d6fcdc3d06284aadf87 "$p/fast.rs" | sha256sum -c -
printf '%s  %s\n' 7b1098327ffe0fdf1fe06ded3b6f6bf46c562f59638150faa533b1c74f871f92 crate/src/climate/r120_kernel.rs | sha256sum -c -
test "$(git diff --name-only)" = 'crate/src/climate.rs'
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
printf '%s\n' "$(git -C stock-source rev-parse HEAD)" "$(git -C stock-published rev-parse HEAD)" >>proof/source
sha256sum "$p/fast.rs" crate/src/climate.rs crate/src/climate/r120_kernel.rs >>proof/source
