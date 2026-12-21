#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-seed-commit-0208
p=fc452f4837902b6ece86a35572703af6bcc15bf9
test "$GITHUB_REF" = refs/heads/dot/test-grass-seed-commit-0208
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$p"
test "$(git rev-parse 'HEAD^^{tree}')" = c567f169fa8e53dd105b589c3d34ceb3af43d9c7
test "$(git rev-list --parents -1 HEAD | wc -w)" -eq 2
{ printf '%s\n' .github/workflows/grass-seed-commit-0208.yml; printf '%s\n' "$LAB"/{PREREG.md,archived-meadow.json,codec-check.mjs,compare.py,guard.rs,layout.mjs,module.patch,native.rs,prepare.sh}; } | LC_ALL=C sort > "$RUNNER_TEMP/allowed"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check crate/src/soil.rs 9742decdf2d13a6d3b8df274cb96316d6999d693
check crate/src/climate.rs ae6c77b9fca1ee30619c64be36d8608028056926
check crate/src/botany.rs 1575f933b61e3a3196c16b69c5455f6c591393ea
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
check crate/src/shared_bed.rs 372edd2bc321adcaad1498e07c2be49c8f1d1bfc
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/ecology_work.rs c0e9439b2484a103384d6a1d847536b23a211f5f
check crate/src/lib.rs 2d748105b5dbbea25c56ef389a0c92fc8a198834
check .github/workflows/uz801-release.yml e2288e2592df1d94a30391aba7ebf7627c9e3a04
check js/snapshot-validation.js b1899f065e1a991a4ea8074b031afb1cebb1a027
check crate/src/species.rs e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
check crate/src/lifecycle.rs 192be81c1f22f7c60f4af4c7b94239cbb7b20a9d
node "$LAB/codec-check.mjs"
git apply --check "$LAB/module.patch"
git apply "$LAB/module.patch"
test ! -e crate/src/lifetime/grass_seed_commit_matrix_0208.rs
test ! -e crate/src/lifetime/grass_seed_commit_0208.rs
cp "$LAB/native.rs" crate/src/lifetime/grass_seed_commit_matrix_0208.rs
cp "$LAB/guard.rs" crate/src/lifetime/grass_seed_commit_0208.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/shared_bed.rs '
git diff --exit-code -- js crate/src/{soil,species,lifecycle,lib,ecology_work,climate}.rs .github/workflows/uz801-release.yml
cargo generate-lockfile --manifest-path crate/Cargo.toml
