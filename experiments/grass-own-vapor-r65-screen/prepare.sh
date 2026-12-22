#!/usr/bin/env bash
set -euo pipefail
LAB=experiments/grass-own-vapor-r65-screen
p=98451fc1bf50fd9da1fe1dd5ef3fd91b1cfa5d0f
test "$GITHUB_REF" = refs/heads/dot/test-grass-own-vapor-r65-screen
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$p"
test "$(git rev-parse 'HEAD^^{tree}')" = a8f059363d9e551de88c72ea687df8a8b8704c8b
test "$(git rev-list --parents -1 HEAD | wc -w)" -eq 2
{ printf '%s\n' .github/workflows/grass-own-vapor-r65-screen.yml; printf '%s\n' "$LAB"/{PREREG.md,archived.json,compare.py,guard.rs,layout.mjs,module.patch,native.rs,native-guard-check.py,prepare.sh}; } | LC_ALL=C sort > "$RUNNER_TEMP/allowed"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
check(){ test "$(git hash-object "$1")" = "$2"; }
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check crate/src/soil.rs a696b5b4fed72cf0a3914321f3e878316d02c4b6
check crate/src/climate.rs c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
check crate/src/botany.rs 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
check crate/src/shared_bed.rs 9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/ecology_work.rs c0e9439b2484a103384d6a1d847536b23a211f5f
check crate/src/lib.rs 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
check .github/workflows/uz801-release.yml c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
check js/snapshot-validation.js b1899f065e1a991a4ea8074b031afb1cebb1a027
check crate/src/species.rs e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
check crate/src/lifecycle.rs 192be81c1f22f7c60f4af4c7b94239cbb7b20a9d
check crate/src/sprout.rs faba9e5155f6ae8cb6dfc97328bee69979ff3399
check crate/src/grass_observation.rs d54a499329ab0602997ff8b2120abb5c322883bb
git apply --check "$LAB/module.patch"
git apply "$LAB/module.patch"
test ! -e crate/src/lifetime/grass_own_vapor_r65.rs
cp "$LAB/guard.rs" crate/src/lifetime/grass_own_vapor_r65.rs
test ! -e crate/src/lifetime/grass_own_vapor_r65_screen.rs
cp "$LAB/native.rs" crate/src/lifetime/grass_own_vapor_r65_screen.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/climate.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/shared_bed.rs '
git diff --exit-code -- js crate/src/soil.rs crate/src/{species,lifecycle,lib,ecology_work,weather}.rs .github/workflows/uz801-release.yml
cargo generate-lockfile --manifest-path crate/Cargo.toml
