#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-demand-mineral-r75
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-grass-demand-mineral-r75
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$PARENT"
test "$(git rev-parse 'HEAD^^{tree}')" = "$PARENT_TREE"
mkdir proof
printf '%s\n' .github/workflows/grass-demand-mineral-r75.yml "$p"/{PREREG.md,observer.patch,layout.mjs,native.rs,compare.py,setup.sh} | LC_ALL=C sort > proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$PARENT" > proof/source
git apply --check "$p/observer.patch"
git apply "$p/observer.patch"
test ! -e crate/src/lifetime/r75_demand_mineral.rs
cp "$p/native.rs" crate/src/lifetime/r75_demand_mineral.rs
printf '\npub(crate) mod r75_demand_mineral;\n' >> crate/src/lifetime.rs
printf '%s\n' crate/src/botany.rs crate/src/fauna.rs crate/src/lifetime.rs | diff - <(git diff --name-only)
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >> proof/source
