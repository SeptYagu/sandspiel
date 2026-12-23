set -euo pipefail
lab=experiments/wood-falling-ash-field-r191
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-wood-falling-ash-field-r191
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git rev-parse 'HEAD^^{tree}')" = 47c038b7266b3138aa0d4e698d39c6ee6ceb4144
test "$(git hash-object crate/src/species.rs)" = e2b9e105d1fc0e4801ba9c43b71336e6cfeb5309
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(sha256sum "$lab/mechanism.patch" | cut -d' ' -f1)" = 529adbbb143c0662d0474e207b8b7d4d2e2d88ad5b885e6e902ff6ce2934cd80
test "$(sha256sum "$lab/guard.rs" | cut -d' ' -f1)" = dfdd2729271786441ab77dd534a68d48dec6b7405f82943d5f25c9e4c69b2d8d
mkdir -p proof
printf '%s\n' .github/workflows/wood-falling-ash-field-r191.yml "$lab"/{PREREG.md,compare.py,field-bridge.rs,field.rs,guard.rs,layout.mjs,mechanism.patch,observe.patch,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
  git apply --check "$lab/mechanism.patch"
  git apply "$lab/mechanism.patch"
  git apply --check "$lab/observe.patch"
  git apply "$lab/observe.patch"
  test ! -e crate/src/lifetime/wood_falling_ash_r190.rs
  test ! -e crate/src/lifetime/wood_falling_ash_field_r191.rs
  cat "$lab/guard.rs" "$lab/field-bridge.rs" >crate/src/lifetime/wood_falling_ash_r190.rs
  cp "$lab/field.rs" crate/src/lifetime/wood_falling_ash_field_r191.rs
  cargo generate-lockfile --manifest-path crate/Cargo.toml
  cp crate/Cargo.lock proof/Cargo.lock
  rustc --version >proof/rustc.txt
  test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
  test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
fi
