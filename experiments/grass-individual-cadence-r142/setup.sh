#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-individual-cadence-r142
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-individual-cadence-r142
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/grass-individual-cadence-r142.yml "$p"/{PREREG.md,module.patch,grains.rs,guards.rs,meal_audit.rs,micro.rs,check.py,setup.sh,occupancy-edit.py} | LC_ALL=C sort > proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" > proof/source
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git hash-object crate/src/sprout.rs)" = faba9e5155f6ae8cb6dfc97328bee69979ff3399
python3 "$p/occupancy-edit.py"
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/fauna.rs crate/src/lib.rs crate/src/lifetime.rs crate/src/sprout.rs '
test ! -e crate/src/lifetime/seed_grains_r70
mkdir crate/src/lifetime/seed_grains_r70
cp "$p/grains.rs" crate/src/lifetime/seed_grains_r70/mod.rs
cp "$p/guards.rs" crate/src/lifetime/seed_grains_r70/guards.rs
cp "$p/micro.rs" crate/src/lifetime/seed_grains_r70/micro.rs
cp "$p/meal_audit.rs" crate/src/lifetime/small_real_food_r71.rs
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >> proof/source
test "$(sha256sum crate/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(rustc --version)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
