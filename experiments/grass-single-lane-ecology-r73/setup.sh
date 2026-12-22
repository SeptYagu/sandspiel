#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-single-lane-ecology-r73
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-single-lane-ecology-r73
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
printf '%s\n' .github/workflows/grass-single-lane-ecology-r73.yml "$p"/{PREREG.md,module.patch,lanes.rs,guards.rs,native.rs,layout.mjs,setup.sh,compare.py,frozen.json} | LC_ALL=C sort > "$RUNNER_TEMP/allowed"
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - "$RUNNER_TEMP/allowed"
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only | LC_ALL=C sort | tr '\n' ' ')" = 'crate/src/botany.rs crate/src/ecology_work.rs crate/src/fauna.rs crate/src/lib.rs crate/src/lifetime.rs crate/src/species.rs '
test ! -e crate/src/lifetime/seed_lanes_r72
mkdir crate/src/lifetime/seed_lanes_r72
cp "$p/lanes.rs" crate/src/lifetime/seed_lanes_r72/mod.rs
cp "$p/guards.rs" crate/src/lifetime/seed_lanes_r72/guards.rs
cp "$p/native.rs" crate/src/lifetime/single_lane_ecology_r73.rs
cargo generate-lockfile --manifest-path crate/Cargo.toml
printf 'R73_SOURCE %s %s %s\n' "$GITHUB_SHA" "$(git rev-parse HEAD^)" "$(git rev-parse 'HEAD^{tree}')"
