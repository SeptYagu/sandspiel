#!/usr/bin/env bash
set -euo pipefail
p=experiments/perf-sparse-fauna-r101
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-perf-sparse-fauna-r101
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/perf-sparse-fauna-r101.yml "$p"/{PREREG.md,module.patch,sparse_acceptance.rs,check.py,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/ecology_work.rs)" = c0e9439b2484a103384d6a1d847536b23a211f5f
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/ecology_work.rs crate/src/fauna.rs '
test ! -e crate/src/ecology_work/sparse_acceptance.rs
mkdir -p crate/src/ecology_work
cp "$p/sparse_acceptance.rs" crate/src/ecology_work/sparse_acceptance.rs
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >>proof/source
