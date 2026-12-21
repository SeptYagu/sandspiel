#!/usr/bin/env bash
set -euo pipefail
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/test-dry-ridges-equal-mass-1931
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = "$PARENT"
test "$(git rev-parse 'HEAD^^{tree}')" = "$SOURCE_TREE"
mkdir -p proof
printf '%s\n' .github/workflows/test-dry-ridges-equal-mass-1931.yml \
 "$LAB/DRY-RELIEF.md" "$LAB/compare.py" "$LAB/dry-ridges.mjs" "$LAB/fauna-observer.patch" \
 "$LAB/geometry.mjs" "$LAB/native.rs" "$LAB/prepare-world.mjs" "$LAB/scope.sh" >proof/scope.txt
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/scope.txt
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/scope.txt
git diff --exit-code HEAD^ HEAD -- crate js deploy .github/workflows/uz801-release.yml
test "$(git hash-object crate/src/fauna.rs)" = 44763875895157f295fe289f690bdeb065484b89
test "$(git hash-object js/worldgen.mjs)" = f8feedfafe529603e31d99b0ed96e5418f8b8136
