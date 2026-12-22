#!/usr/bin/env bash
set -euo pipefail
p=experiments/perf-climate-dark-r119
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-perf-climate-dark-r119
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof opening
printf '%s\n' .github/workflows/perf-climate-dark-r119.yml "$p"/{PREREG.md,compare.py,install.py,layout.mjs,r119_acceptance.rs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/climate.rs)" = c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
node "$p/layout.mjs" opening | tee proof/opening.log
cp opening/manifest.json proof/maps.json
python3 "$p/install.py" crate/src/climate.rs
test "$(git diff --name-only)" = 'crate/src/climate.rs'
cp "$p/r119_acceptance.rs" crate/src/climate/
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock crate/src/climate.rs crate/src/climate/r119_kernel.rs; rustc --version; node --version) >>proof/source
