#!/usr/bin/env bash
set -euo pipefail
p=experiments/perf-combined-wasm-r121
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-perf-combined-wasm-r121b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir proof opening
printf '%s\n' .github/workflows/perf-combined-wasm-r121.yml "$p"/{PREREG.md,browser.cjs,check.py,fast.rs,fauna.patch,install-kernel.py,layout.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
for d in stock fauna climate combo;do
 test "$(git -C "$d" rev-parse HEAD)" = 788618dc47eff10ae3ad34395cfde6d46741b5ac
 test "$(git -C "$d" hash-object crate/src/climate.rs)" = c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
 test "$(git -C "$d" hash-object crate/src/ecology_work.rs)" = c0e9439b2484a103384d6a1d847536b23a211f5f
 test "$(git -C "$d" hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
done
test "$(git -C active-dist rev-parse HEAD)" = 0764cfaa4727a269f886bb5596ca53af269c63d0
test "$(cat active-dist/build-commit.txt)" = 788618dc47eff10ae3ad34395cfde6d46741b5ac
node "$p/layout.mjs" opening | tee proof/opening.log
printf '%s  %s\n' 42b5ff6ac793ffa8df1ce1749176179fade19e5575cffca7cc0628b19d1b0d3a opening/manifest.json | sha256sum -c -
cp opening/manifest.json proof/maps.json
printf '%s  %s\n' 328b5bb4065c8da7ee2b3bf80d2210460e612ccc56352f93a94fcb8acb6f6e58 "$p/fauna.patch" \
 d8671bd4c1702234c4781e40126f5afbf1eafbb59f900d6fcdc3d06284aadf87 "$p/fast.rs" \
 cb4ae8c8726389c280d7589fc663bd9f4418ba926c4eb854a84f90b30c2c0974 "$p/install-kernel.py" | sha256sum -c -
for d in fauna combo;do
 git -C "$d" apply --check "$GITHUB_WORKSPACE/$p/fauna.patch"
 git -C "$d" apply "$GITHUB_WORKSPACE/$p/fauna.patch"
done
for d in climate combo;do
 python3 "$p/install-kernel.py" "$d/crate/src/climate.rs" "$p/fast.rs"
 printf '%s  %s\n' 7b1098327ffe0fdf1fe06ded3b6f6bf46c562f59638150faa533b1c74f871f92 "$d/crate/src/climate/r120_kernel.rs" | sha256sum -c -
done
paths(){ git -C "$1" diff --name-only | LC_ALL=C sort | tr '\n' ' '; }
test "$(paths stock)" = ''
test "$(paths fauna)" = 'crate/src/ecology_work.rs crate/src/fauna.rs '
test "$(paths climate)" = 'crate/src/climate.rs '
test "$(paths combo)" = 'crate/src/climate.rs crate/src/ecology_work.rs crate/src/fauna.rs '
for p in crate/src/ecology_work.rs crate/src/fauna.rs;do cmp "fauna/$p" "combo/$p";done
for p in crate/src/climate.rs crate/src/climate/r120_kernel.rs;do cmp "climate/$p" "combo/$p";done
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
printf '%s\n' "$(git -C stock rev-parse HEAD)" "$(git -C active-dist rev-parse HEAD)" >>proof/source
