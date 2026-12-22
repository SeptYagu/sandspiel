#!/usr/bin/env bash
set -euo pipefail
p=experiments/perf-inert-thermal-r105
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-perf-inert-thermal-r105
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/perf-inert-thermal-r105.yml "$p"/{PREREG.md,module.patch,inert_acceptance.rs,check.py,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/thermal.rs)" = e9899ea1a8aebfcb955e044d8652ff7c89e1214a
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only)" = 'crate/src/thermal.rs'
test ! -e crate/src/thermal/inert_acceptance.rs
mkdir -p crate/src/thermal
cp "$p/inert_acceptance.rs" crate/src/thermal/inert_acceptance.rs
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >>proof/source
