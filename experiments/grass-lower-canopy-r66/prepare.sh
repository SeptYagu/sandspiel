#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-lower-canopy-r66
p=430b47be435f1df8b6cc7cd282217785ccdac9e3
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/audit-grass-lower-canopy-r66-0516
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$p"
test "$(git rev-parse 'HEAD^^{tree}')" = da64c199dd2e5cde2db68a563bee58922199f28a
{ printf '%s\n' .github/workflows/grass-lower-canopy-r66.yml; printf '%s\n' "$LAB"/{PREREG.md,archived-f0.json,compare.py,fixtures.rs,guard-check.py,layout.mjs,module.patch,prepare.sh,scout.rs}; } | LC_ALL=C sort > "$RUNNER_TEMP/allowed"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check crate/src/botany.rs 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
check crate/src/shared_bed.rs 9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
check crate/src/lifecycle.rs 192be81c1f22f7c60f4af4c7b94239cbb7b20a9d
check crate/src/climate.rs c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
check crate/src/lib.rs 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
check crate/src/species.rs e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/soil.rs a696b5b4fed72cf0a3914321f3e878316d02c4b6
check .github/workflows/uz801-release.yml c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
git apply --check "$LAB/module.patch"
git apply "$LAB/module.patch"
test ! -e crate/src/lifetime/grass_canopy_r66.rs
test ! -e crate/src/lifetime/grass_canopy_r66_fixtures.rs
cp "$LAB/scout.rs" crate/src/lifetime/grass_canopy_r66.rs
cp "$LAB/fixtures.rs" crate/src/lifetime/grass_canopy_r66_fixtures.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/lifetime.rs crate/src/shared_bed.rs '
cargo generate-lockfile --manifest-path crate/Cargo.toml
