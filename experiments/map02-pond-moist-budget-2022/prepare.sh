#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/map02-pond-moist-budget-2022
parent=5e62d7b3daf299836c3140e0040eff2e1e09ad19
test "$GITHUB_REF" = refs/heads/dot/test-map02-pond-moist-budget-2022
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$parent"
test "$(git rev-parse 'HEAD^^{tree}')" = 32fdcf53d746c120ca0763bc09464466d419b60b
test "$(git rev-list --parents -1 HEAD | wc -w)" -eq 2
{ printf '%s\n' .github/workflows/map02-pond-moist-budget-2022.yml; printf '%s\n' "$LAB"/{PREREG.md,check.py,layout.mjs,module.patch,native.rs,prepare.sh,prototype.mjs,prewet.mjs,budget.mjs,frozen.json}; } | LC_ALL=C sort > "$RUNNER_TEMP/map02.allowlist"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/map02.allowlist"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/map02.allowlist"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check js/worldgen-recipe.mjs 8a5f27be427e256992da238cd81616625164dbb8
check crate/src/soil.rs 9742decdf2d13a6d3b8df274cb96316d6999d693
check crate/src/botany.rs ce416da4a657f29d12f95a4fff48a02260f270d6
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
check crate/src/shared_bed.rs 372edd2bc321adcaad1498e07c2be49c8f1d1bfc
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/ecology_work.rs c0e9439b2484a103384d6a1d847536b23a211f5f
check crate/src/lib.rs 6ad48169876b7a088ea2c7faaf5ae4ef982e725e
check .github/workflows/uz801-release.yml 1f57c0d5826dfca4c23da27cfdee2b96b800d317
check "$LAB/prototype.mjs" 7a35524bbe4ff7acbe1b034ce46de5af7102aa96
check "$LAB/layout.mjs" 3b5875a28768c0d357576f085370aa04ae07ade3
git apply --check "$LAB/module.patch"
git apply "$LAB/module.patch"
test ! -e crate/src/lifetime/map02_twin_1649.rs
cp "$LAB/native.rs" crate/src/lifetime/map02_twin_1649.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/fauna.rs crate/src/lifetime.rs crate/src/soil.rs '
git diff --exit-code -- js crate/src/{botany,lifecycle,lib,ecology_work,shared_bed}.rs .github/workflows/uz801-release.yml
cargo generate-lockfile --manifest-path crate/Cargo.toml
