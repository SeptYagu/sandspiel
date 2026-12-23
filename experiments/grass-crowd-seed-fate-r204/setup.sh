set -euo pipefail
lab=experiments/grass-crowd-seed-fate-r204
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/audit-grass-crowd-seed-fate-r204b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git rev-parse 'HEAD^^{tree}')" = 47c038b7266b3138aa0d4e698d39c6ee6ceb4144
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/shared_bed.rs)" = 9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d
test "$(git hash-object crate/src/species.rs)" = e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/soil.rs)" = a696b5b4fed72cf0a3914321f3e878316d02c4b6
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/grass-crowd-seed-fate-r204.yml "$lab"/{PREREG.md,compare.py,observer.patch,meals.patch,native.rs,layout.py,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
git apply --check "$lab/observer.patch"
git apply "$lab/observer.patch"
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
git apply --check "$lab/meals.patch"
git apply "$lab/meals.patch"
test ! -e crate/src/lifetime/grass_crowd_seed_fate_r204.rs
cp "$lab/native.rs" crate/src/lifetime/grass_crowd_seed_fate_r204.rs

cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
fi
