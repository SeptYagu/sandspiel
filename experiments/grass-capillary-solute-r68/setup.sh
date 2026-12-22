#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-capillary-solute-r68
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-capillary-solute-r68
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
printf '%s\n' .github/workflows/grass-capillary-solute-r68.yml "$p"/{PREREG.md,layout.mjs,native.rs,setup.sh,module.patch,compare.py} | LC_ALL=C sort > "$RUNNER_TEMP/allowlist"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowlist"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowlist"
check(){ test "$(git hash-object "$1")" = "$2"; }
check .github/workflows/uz801-release.yml c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
check js/worldgen.mjs f8feedfafe529603e31d99b0ed96e5418f8b8136
check crate/src/soil.rs a696b5b4fed72cf0a3914321f3e878316d02c4b6
check crate/src/botany.rs 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
check crate/src/fauna.rs 44763875895157f295fe289f690bdeb065484b89
check crate/src/lifetime.rs 9d68925b858a6a3991485dc7b56d5455acd3f610
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test ! -e crate/src/lifetime/grass_capillary_r68.rs
cp "$p/native.rs" crate/src/lifetime/grass_capillary_r68.rs
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs crate/src/soil.rs '
cargo generate-lockfile --manifest-path crate/Cargo.toml
printf 'R68_SOURCE %s %s %s\n' "$GITHUB_SHA" "$(git rev-parse HEAD^)" "$(git rev-parse 'HEAD^{tree}')"
