#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-commit-paid-root-r61-screen
p=9bf876313e0b6ec5fbd3e0f8991bc0ec3ac313ad
test "$GITHUB_REF" = refs/heads/dot/test-grass-commit-paid-root-r61-screen
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$p"
test "$(git rev-parse 'HEAD^^{tree}')" = f027e2ed85617c0e3e5d80e35a8bf956340415c6
test "$(git rev-list --parents -1 HEAD | wc -w)" -eq 2
{ printf '%s\n' .github/workflows/grass-commit-paid-root-r61-screen.yml; printf '%s\n' "$LAB"/{PREREG.md,archived-meadow.json,compare.py,guard.rs,layout.mjs,module.patch,native.rs,prepare.sh}; } | LC_ALL=C sort > "$RUNNER_TEMP/allowed"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check crate/src/soil.rs 9742decdf2d13a6d3b8df274cb96316d6999d693
check crate/src/climate.rs ae6c77b9fca1ee30619c64be36d8608028056926
check crate/src/botany.rs 561d281fb08ed840cf434f0f5a39ff8c9f0f942a
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
check crate/src/shared_bed.rs 9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/ecology_work.rs c0e9439b2484a103384d6a1d847536b23a211f5f
check crate/src/lib.rs b65f6e63a2b075050530489eb6ceae27f2341a7b
check .github/workflows/uz801-release.yml c1797be287134329525cef861d1556c6635caeca
check js/snapshot-validation.js b1899f065e1a991a4ea8074b031afb1cebb1a027
check crate/src/species.rs e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
check crate/src/lifecycle.rs 192be81c1f22f7c60f4af4c7b94239cbb7b20a9d
check crate/src/sprout.rs c9915493f2546a2bf7a0399a17a7c9601aec20fc
check crate/src/grass_observation.rs d54a499329ab0602997ff8b2120abb5c322883bb
git apply --check "$LAB/module.patch"
git apply "$LAB/module.patch"
test ! -e crate/src/lifetime/grass_commit_paid_root_r61.rs
cp "$LAB/guard.rs" crate/src/lifetime/grass_commit_paid_root_r61.rs
test ! -e crate/src/lifetime/grass_commit_paid_root_r61_native.rs
cp "$LAB/native.rs" crate/src/lifetime/grass_commit_paid_root_r61_native.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/climate.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/shared_bed.rs '
git diff --exit-code -- js crate/src/{soil,species,lifecycle,lib,ecology_work,weather}.rs .github/workflows/uz801-release.yml
cargo generate-lockfile --manifest-path crate/Cargo.toml
