#!/usr/bin/env bash
set -euo pipefail
p=experiments/wood-ash-cohorts-r91
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-wood-ash-cohorts-r91
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/wood-ash-cohorts-r91.yml "$p"/{PREREG.md,module.patch,native.rs,field.rs,layout.mjs,setup.sh,check-guard.py,compare.py} | LC_ALL=C sort > proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/species.rs)" = e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/mineral_ledger.rs)" = 4aefc75aac3066f19cac93c7747dfc1a4d9e5063
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object crate/src/soil.rs)" = a696b5b4fed72cf0a3914321f3e878316d02c4b6
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" > proof/source
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/species.rs '
test ! -e crate/src/lifetime/wood_burn_ash_r90.rs
test ! -e crate/src/lifetime/wood_ash_field_r91.rs
cp "$p/native.rs" crate/src/lifetime/wood_burn_ash_r90.rs
cp "$p/field.rs" crate/src/lifetime/wood_ash_field_r91.rs
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >> proof/source
