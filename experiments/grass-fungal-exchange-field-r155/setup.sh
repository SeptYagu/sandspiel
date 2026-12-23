set -euo pipefail
exp=experiments/grass-fungal-exchange-field-r155
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-fungal-exchange-field-r155
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/climate.rs)" = c4ab6779efefaeff14f5dde7bb0521cbdb14a6e1
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/grass-fungal-exchange-field-r155.yml "$exp"/{PREREG.md,compare.py,native.rs,fixture.patch,meals.patch,field.rs,open.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
  git apply --check "$exp/fixture.patch"
  git apply "$exp/fixture.patch"
  git apply --check "$exp/meals.patch"
  git apply "$exp/meals.patch"
  test ! -e crate/src/lifetime/fungal_exchange_r154.rs
  cp "$exp/native.rs" crate/src/lifetime/fungal_exchange_r154.rs
  mkdir crate/src/lifetime/fungal_exchange_r154
  cp "$exp/field.rs" crate/src/lifetime/fungal_exchange_r154/field.rs
fi
