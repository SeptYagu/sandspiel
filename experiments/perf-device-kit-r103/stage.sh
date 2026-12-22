#!/usr/bin/env bash
set -euo pipefail
p=experiments/perf-device-kit-r103
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/preview-perf-device-kit-r103
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git -C stock-published rev-parse HEAD)" = 0764cfaa4727a269f886bb5596ca53af269c63d0
test "$(cat stock-published/build-commit.txt)" = 788618dc47eff10ae3ad34395cfde6d46741b5ac
test "$(git -C stock-published ls-tree -r --name-only HEAD | wc -l | tr -d ' ')" = 55
mkdir proof
printf '%s\n' .github/workflows/perf-device-kit-r103.yml "$p"/{DEVICE-ACCEPTANCE.md,module.patch,sparse_acceptance.rs,stage.sh,seal-assets.py} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/ecology_work.rs)" = c0e9439b2484a103384d6a1d847536b23a211f5f
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/ecology_work.rs crate/src/fauna.rs '
mkdir -p crate/src/ecology_work
cp "$p/sparse_acceptance.rs" crate/src/ecology_work/sparse_acceptance.rs
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" "$(git -C stock-published rev-parse HEAD)" >proof/source

