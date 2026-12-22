#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-local-pioneer-r77
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-seedless-local-grass-pioneer-r77
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$PARENT"
test "$(git rev-parse 'HEAD^^{tree}')" = "$PARENT_TREE"
mkdir proof
printf '%s\n' .github/workflows/grass-local-pioneer-r77.yml "$p"/{PREREG.md,pioneer.patch,layout.mjs,native.rs,compare.py,setup.sh} | LC_ALL=C sort > proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object crate/src/colonization.rs)" = fe1e4afc340211536d0ad83f1bb0b01859df5853
test "$(git hash-object crate/src/shared_bed.rs)" = 9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object js/worldgen-recipe.mjs)" = 1d42dd78680ad7af87993cf6077af99a4663cdfe
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$PARENT" > proof/source
git apply --check "$p/pioneer.patch"
git apply "$p/pioneer.patch"
test ! -e crate/src/lifetime/r77_pioneer_lab.rs
cp "$p/native.rs" crate/src/lifetime/r77_pioneer_lab.rs
printf '\npub(crate) mod r77_pioneer_lab;\n' >> crate/src/lifetime.rs
printf '%s\n' crate/src/colonization.rs crate/src/lifetime.rs | diff - <(git diff --name-only)
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >> proof/source
