#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-rooted-graze-field-r107
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-rooted-graze-field-r107b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/grass-rooted-graze-field-r107.yml "$p"/{PREREG.md,module.patch,rooted_graze_r106.rs,check.py,setup.sh,field-observer.patch,field.rs,layout.mjs,compare.py} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
git apply --check "$p/module.patch"
git apply "$p/module.patch"
git apply --check "$p/field-observer.patch"
git apply "$p/field-observer.patch"
test "$(git diff --name-only | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs '
test ! -e crate/src/lifetime/rooted_graze_r106.rs
cp "$p/rooted_graze_r106.rs" crate/src/lifetime/rooted_graze_r106.rs
test ! -e crate/src/lifetime/rooted_graze_field_r107.rs
cp "$p/field.rs" crate/src/lifetime/rooted_graze_field_r107.rs
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >>proof/source
