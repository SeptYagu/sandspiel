set -euo pipefail
exp=experiments/litter-retention-field-r128
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-litter-retention-field-r128
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object js/worldgen-recipe.mjs)" = 1d42dd78680ad7af87993cf6077af99a4663cdfe
test "$(git hash-object crate/src/soil.rs)" = a696b5b4fed72cf0a3914321f3e878316d02c4b6
test "$(git hash-object crate/src/colonization.rs)" = fe1e4afc340211536d0ad83f1bb0b01859df5853
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/litter-retention-field-r128.yml "$exp"/{PREREG.md,compare.py,field-observer.patch,field.rs,mechanism-r127.patch,open.mjs,prior-guard.rs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
   test "$(git hash-object "$exp/mechanism-r127.patch")" = 9ad1d820cb4bb28d13ed24684cacba762c07ffc2
   test "$(git hash-object "$exp/prior-guard.rs")" = abee9f3e3734df065b9de27dfcdcf799fe24dcaf
   git apply --check "$exp/mechanism-r127.patch"
   git apply "$exp/mechanism-r127.patch"
   git apply --check "$exp/field-observer.patch"
   git apply "$exp/field-observer.patch"
   test ! -e crate/src/lifetime/litter_retention_r127.rs
   test ! -e crate/src/lifetime/litter_retention_r127
   cp "$exp/prior-guard.rs" crate/src/lifetime/litter_retention_r127.rs
   printf '\nmod field_r128;\npub(crate) use self::field_r128::{field_defer,field_meal,field_terminal};\n' >>crate/src/lifetime/litter_retention_r127.rs
   mkdir -p crate/src/lifetime/litter_retention_r127
   cp "$exp/field.rs" crate/src/lifetime/litter_retention_r127/field_r128.rs
fi
