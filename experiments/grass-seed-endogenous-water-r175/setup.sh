set -euo pipefail
exp=experiments/grass-seed-endogenous-water-r175
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-seed-endogenous-water-r175
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git rev-parse 'HEAD^^{tree}')" = 47c038b7266b3138aa0d4e698d39c6ee6ceb4144
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/climate.rs)" = c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/grass-seed-endogenous-water-r175.yml "$exp"/{PREREG.md,compare.py,native-field.rs,native-gate.rs,module.patch,meal.patch,seed.patch,open.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
  git apply --check "$exp/module.patch" "$exp/meal.patch" "$exp/seed.patch"
  git apply "$exp/module.patch" "$exp/meal.patch" "$exp/seed.patch"
  test ! -e crate/src/lifetime/seed_endogenous_water_r175.rs
  cat "$exp/native-field.rs" "$exp/native-gate.rs" >crate/src/lifetime/seed_endogenous_water_r175.rs
  head -c "$(wc -c <"$exp/native-field.rs")" crate/src/lifetime/seed_endogenous_water_r175.rs | cmp - "$exp/native-field.rs"
fi
