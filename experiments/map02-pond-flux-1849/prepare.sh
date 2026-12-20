#!/usr/bin/env bash
set -euo pipefail
export LC_ALL=C
lab=experiments/map02-pond-flux-1849
base=5e62d7b3daf299836c3140e0040eff2e1e09ad19
test "$GITHUB_REF" = refs/heads/dot/test-map02-pond-flux-1849
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$base"
test "$(git rev-parse 'HEAD^^{tree}')" = 32fdcf53d746c120ca0763bc09464466d419b60b
test "$(git rev-list --parents -1 HEAD | wc -w)" -eq 2
{ printf '%s\n' .github/workflows/map02-pond-flux-1849.yml; printf '%s\n' "$lab"/{PREREG.md,check.py,driver.rs,events.rs,layout.mjs,observe.patch,prepare.sh,prototype.mjs}; } | sort > "$RUNNER_TEMP/flux-allow"
git diff --name-only HEAD^ HEAD | sort | diff - "$RUNNER_TEMP/flux-allow"
git diff --name-only --diff-filter=A HEAD^ HEAD | sort | diff - "$RUNNER_TEMP/flux-allow"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check js/worldgen-recipe.mjs 8a5f27be427e256992da238cd81616625164dbb8
check "$lab/prototype.mjs" 7a35524bbe4ff7acbe1b034ce46de5af7102aa96
check "$lab/layout.mjs" 3b5875a28768c0d357576f085370aa04ae07ade3
check crate/src/lib.rs 6ad48169876b7a088ea2c7faaf5ae4ef982e725e
check crate/src/soil.rs 9742decdf2d13a6d3b8df274cb96316d6999d693
check crate/src/porosity.rs 3864dbf3e7b773adeae2a737eb4341f9d6a507d3
check crate/src/climate.rs ae6c77b9fca1ee30619c64be36d8608028056926
check crate/src/dispatch.rs f3d0e6fadacf613cf2caf3b02b35004e6cd0d088
check .github/workflows/uz801-release.yml 1f57c0d5826dfca4c23da27cfdee2b96b800d317
git apply --check "$lab/observe.patch"
git apply "$lab/observe.patch"
test ! -e crate/src/pond_flux_1849.rs
test ! -e crate/src/pond_flux_1849
mkdir crate/src/pond_flux_1849
cp "$lab/events.rs" crate/src/pond_flux_1849.rs
cp "$lab/driver.rs" crate/src/pond_flux_1849/driver.rs
test "$(git diff --name-only | sort | tr '\n' ' ')" = 'crate/src/climate.rs crate/src/lib.rs crate/src/soil.rs '
git diff --exit-code -- js .github/workflows/uz801-release.yml crate/src/{porosity,fauna,botany,thermal,species,dispatch}.rs
cargo generate-lockfile --manifest-path crate/Cargo.toml

