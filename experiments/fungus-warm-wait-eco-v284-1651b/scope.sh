#!/usr/bin/env bash
set -euo pipefail
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-fungus-warm-wait-eco-v284-1651b
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$PARENT"
test "$(git rev-parse 'HEAD^^{tree}')" = "$SOURCE_TREE"
mkdir -p proof
printf '%s\n' .github/workflows/test-fungus-warm-wait-eco-v284-1651b.yml "$LAB"/{PREREG.md,fungus_wait_frozen.json,historic.json,native.rs,layout.mjs,compare.py,base-observer.patch,rate-only.patch,fauna-observer.patch,fungus.patch,guard.rs,guard-compare.py,normalize-guard-log.py,scope.sh} | LC_ALL=C sort > proof/scope.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/scope.txt
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/scope.txt
test "$(git hash-object crate/src/botany.rs)" = e5be57bbb2baf2db366082533c86f6abd315269c
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
test "$(git hash-object crate/src/ecology_work.rs)" = c0e9439b2484a103384d6a1d847536b23a211f5f
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
test "$(git hash-object .github/workflows/uz801-release.yml)" = 22d66eeca6cebf904a66828007b7eb63d8f3e3e1
cargo generate-lockfile --manifest-path crate/Cargo.toml
