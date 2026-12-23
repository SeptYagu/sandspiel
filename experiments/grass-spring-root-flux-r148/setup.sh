set -euo pipefail
exp=experiments/grass-spring-root-flux-r148
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/audit-grass-spring-root-flux-r148b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/grass-spring-root-flux-r148.yml "$exp"/{PREREG.md,check.py,compare.py,experiment.patch,flux.rs,model.rs,observe.patch,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
    for patch in experiment observe; do
        git apply --check "$exp/$patch.patch"
        git apply "$exp/$patch.patch"
    done
    test ! -e crate/src/lifetime/young_cold_r146.rs
    test ! -e crate/src/lifetime/young_cold_r146
    cp "$exp/model.rs" crate/src/lifetime/young_cold_r146.rs
    printf '\nmod flux_r148;\npub(crate) use self::flux_r148::record_flux;\n' >>crate/src/lifetime/young_cold_r146.rs
    mkdir -p crate/src/lifetime/young_cold_r146
    cp "$exp/flux.rs" crate/src/lifetime/young_cold_r146/flux_r148.rs
fi
