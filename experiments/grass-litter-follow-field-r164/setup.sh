set -euo pipefail
exp=experiments/grass-litter-follow-field-r164
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-litter-follow-field-r164b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git rev-parse 'HEAD^^{tree}')" = 47c038b7266b3138aa0d4e698d39c6ee6ceb4144
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object crate/src/species.rs)" = e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/climate.rs)" = c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/grass-litter-follow-field-r164.yml "$exp"/{PREREG.md,compare.py,field.rs,native-model.rs,candidate.patch,meal.patch,open.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
  test "$(sha256sum "$exp/candidate.patch" | cut -d' ' -f1)" = 283e8cc285b704201cf06108afe4a3d47a11d4b763025ade2fa6c8fb3d6c206f
  test "$(sha256sum "$exp/native-model.rs" | cut -d' ' -f1)" = b171ca5a2b11208b5ef43045f55635b8eea15ec7fba16201d03fb156387fa2ea
  git apply --check "$exp/candidate.patch" "$exp/meal.patch"
  git apply "$exp/candidate.patch" "$exp/meal.patch"
  test ! -e crate/src/lifetime/litter_follow_r163.rs
  cat "$exp/native-model.rs" "$exp/field.rs" >crate/src/lifetime/litter_follow_r163.rs
  head -c "$(wc -c <"$exp/native-model.rs")" crate/src/lifetime/litter_follow_r163.rs | cmp - "$exp/native-model.rs"
fi
