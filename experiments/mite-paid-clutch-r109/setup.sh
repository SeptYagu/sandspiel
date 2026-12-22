#!/usr/bin/env bash
set -euo pipefail
p=experiments/mite-paid-clutch-r109
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-mite-paid-clutch-r109b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/mite-paid-clutch-r109.yml "$p"/{PREREG.md,module.patch,mite_paid_clutch_r109.rs,check.py,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only | tr "\n" " ")" = "crate/src/fauna.rs crate/src/lifetime.rs "
test ! -e crate/src/lifetime/mite_paid_clutch_r109.rs
cp "$p/mite_paid_clutch_r109.rs" crate/src/lifetime/mite_paid_clutch_r109.rs
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >>proof/source
