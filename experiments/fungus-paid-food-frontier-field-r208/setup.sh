set -euo pipefail
lab=experiments/fungus-paid-food-frontier-field-r208
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-fungus-paid-food-frontier-field-r208
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git rev-parse 'HEAD^^{tree}')" = 47c038b7266b3138aa0d4e698d39c6ee6ceb4144
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/species.rs)" = e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/soil.rs)" = a696b5b4fed72cf0a3914321f3e878316d02c4b6 
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lib.rs)" = 28eb8e2a7c4b2f9fff2b55ad94d6393591e25407
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/fungus-paid-food-frontier-field-r208.yml "$lab"/{PREREG.md,guard.rs,mechanism.patch,field.rs,observation.patch,compare.py,open.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
git apply --check "$lab/mechanism.patch"
git apply "$lab/mechanism.patch"
test ! -e crate/src/lifetime/fungus_paid_food_frontier_r207.rs
cp "$lab/guard.rs" crate/src/lifetime/fungus_paid_food_frontier_r207.rs
git apply --check "$lab/observation.patch"
git apply "$lab/observation.patch"
cp "$lab/field.rs" crate/src/lifetime/fungus_food_frontier_r208.rs
cat >>crate/src/lifetime/fungus_paid_food_frontier_r207.rs <<'R208_FACADE'

pub(crate) fn r208_begin(on:bool){
    BRIDGE.with(|p|{assert!(p.borrow().is_none());*p.borrow_mut()=Some(Tape{on,..Tape::default()});});
}
pub(crate) fn r208_last_paid()->Value{
    BRIDGE.with(|p|p.borrow().as_ref().unwrap().paid.last().unwrap().clone())
}
pub(crate) fn r208_remove_tape()->usize{
    BRIDGE.with(|p|p.borrow_mut().take().unwrap().paid.len())
}
R208_FACADE
cmp -n "$(wc -c < "$lab/guard.rs")" "$lab/guard.rs" crate/src/lifetime/fungus_paid_food_frontier_r207.rs

cargo generate-lockfile --manifest-path crate/Cargo.toml
cp crate/Cargo.lock proof/Cargo.lock
rustc --version >proof/rustc.txt
test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
fi
