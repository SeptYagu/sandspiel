set -euo pipefail
lab=experiments/wood-root-lifeline-r186
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-wood-root-lifeline-r186
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 61683be02216b2d00d6deaad335c28002828450e
test "$(git rev-parse 'HEAD^^{tree}')" = 47c038b7266b3138aa0d4e698d39c6ee6ceb4144
test "$(git hash-object crate/src/woodland.rs)" = 6a1d96019be32303edd528b894a3a676b4ef28e0
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
mkdir -p proof
printf '%s\n' .github/workflows/wood-root-lifeline-r186.yml "$lab"/{PREREG.md,compare.py,module.patch,native.rs,meals.patch,woodland.patch,open.mjs,setup.sh} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
if [[ ${1:-} == native ]]; then
  git apply --check "$lab/module.patch" "$lab/woodland.patch" "$lab/meals.patch"
  git apply "$lab/module.patch" "$lab/woodland.patch" "$lab/meals.patch"
  test ! -e crate/src/lifetime/wood_root_lifeline_r186.rs
  cp "$lab/native.rs" crate/src/lifetime/wood_root_lifeline_r186.rs
  cargo generate-lockfile --manifest-path crate/Cargo.toml
  cp crate/Cargo.lock proof/Cargo.lock
  rustc --version >proof/rustc.txt
  test "$(sha256sum proof/Cargo.lock | cut -d' ' -f1)" = d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff
  test "$(cat proof/rustc.txt)" = 'rustc 1.100.1 (20ddd0171 2026-11-25)'
fi
