#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-propagule-screen-2236
p=5e62d7b3daf299836c3140e0040eff2e1e09ad19
test "$GITHUB_REF" = refs/heads/dot/test-grass-propagule-screen-2236
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$p"
test "$(git rev-parse 'HEAD^^{tree}')" = 32fdcf53d746c120ca0763bc09464466d419b60b
test "$(git rev-list --parents -1 HEAD | wc -w)" -eq 2
{ printf '%s\n' .github/workflows/grass-propagule-screen-2236.yml; printf '%s\n' "$LAB"/{PREREG.md,archived-meadow.json,codec-check.mjs,compare.py,guard.rs,layout.mjs,module.patch,native.rs,prepare.sh}; } | LC_ALL=C sort > "$RUNNER_TEMP/allowed"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check crate/src/soil.rs 9742decdf2d13a6d3b8df274cb96316d6999d693
check crate/src/climate.rs ae6c77b9fca1ee30619c64be36d8608028056926
check crate/src/botany.rs ce416da4a657f29d12f95a4fff48a02260f270d6
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
check crate/src/shared_bed.rs 372edd2bc321adcaad1498e07c2be49c8f1d1bfc
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/ecology_work.rs c0e9439b2484a103384d6a1d847536b23a211f5f
check crate/src/lib.rs 6ad48169876b7a088ea2c7faaf5ae4ef982e725e
check .github/workflows/uz801-release.yml 1f57c0d5826dfca4c23da27cfdee2b96b800d317
check js/snapshot-validation.js b1899f065e1a991a4ea8074b031afb1cebb1a027
check crate/src/species.rs e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
check crate/src/lifecycle.rs 192be81c1f22f7c60f4af4c7b94239cbb7b20a9d
node "$LAB/codec-check.mjs"
git apply --check "$LAB/module.patch"
git apply "$LAB/module.patch"
test ! -e crate/src/lifetime/grass_propagule_screen_2236.rs
test ! -e crate/src/lifetime/grass_propagule_2211.rs
cp "$LAB/native.rs" crate/src/lifetime/grass_propagule_screen_2236.rs
cp "$LAB/guard.rs" crate/src/lifetime/grass_propagule_2211.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/climate.rs crate/src/fauna.rs crate/src/lifecycle.rs crate/src/lifetime.rs crate/src/shared_bed.rs crate/src/species.rs '
git diff --exit-code -- js crate/src/{soil,lib,ecology_work}.rs .github/workflows/uz801-release.yml
cargo generate-lockfile --manifest-path crate/Cargo.toml
