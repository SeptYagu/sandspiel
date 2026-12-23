set -euo pipefail
exp=experiments/grass-cold-water-factorial-r150
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-cold-water-factorial-r150
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object js/worldgen-recipe.mjs)" = 1d42dd78680ad7af87993cf6077af99a4663cdfe
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/grass-cold-water-factorial-r150.yml "$exp"/{PREREG.md,cold-bridge.rs,cold-check.py,cold-model.rs,combined.patch,compare.py,field.rs,open.mjs,setup.sh,water-check.py,water-model.rs} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
sha256sum -c <<'INNER'
7332bbef38ce3c8488ffe15f429bb91a4a56a504b27551cdb39bb43d88f0ffd5  experiments/grass-cold-water-factorial-r150/cold-model.rs
1b20c50d20a657a69f30cac5c8e5880e47690a97b71768727572d3c0eabbf21c  experiments/grass-cold-water-factorial-r150/cold-check.py
58e88a527d53a754c3d934166c59ad1038217d7712c332654b93acaf823a9dad  experiments/grass-cold-water-factorial-r150/water-model.rs
8b2050c9f41e07c61dcb63319e41c1c044b71230d6b1379f1cc0ee4062e0116c  experiments/grass-cold-water-factorial-r150/water-check.py
INNER
if [[ ${1:-} == native ]]; then
    git apply --check "$exp/combined.patch"
    git apply "$exp/combined.patch"
    test ! -e crate/src/lifetime/young_cold_r146.rs
    test ! -e crate/src/lifetime/last_bed_water_r149.rs
    test ! -e crate/src/lifetime/last_bed_water_r149
    cat "$exp/cold-model.rs" "$exp/cold-bridge.rs">crate/src/lifetime/young_cold_r146.rs
    cp "$exp/water-model.rs" crate/src/lifetime/last_bed_water_r149.rs
    printf '\nmod field_r150;\npub(crate) use self::field_r150::{field_kept,field_meal,field_real_seed_debit};\n' >>crate/src/lifetime/last_bed_water_r149.rs
    mkdir -p crate/src/lifetime/last_bed_water_r149
    cp "$exp/field.rs" crate/src/lifetime/last_bed_water_r149/field_r150.rs
fi
