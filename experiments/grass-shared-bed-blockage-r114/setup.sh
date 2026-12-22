#!/usr/bin/env bash
set -euo pipefail
p=experiments/grass-shared-bed-blockage-r114
test "$GITHUB_REPOSITORY" = SeptYagu/sandspiel
test "$GITHUB_REF" = refs/heads/dot/audit-grass-shared-bed-blockage-r114
test "$(git rev-parse HEAD)" = "$GITHUB_SHA"
test "$(git rev-parse HEAD^)" = 0127a0eb063280737daaf1e87a01fd62d4c0063a
test "$(git rev-parse 'HEAD^^{tree}')" = 0ab3fc646f529953adfab9073f2acf53f3e4e3f9
mkdir proof
printf '%s\n' .github/workflows/grass-shared-bed-blockage-r114.yml "$p"/{PREREG.md,module.patch,native.rs,compare.py,setup.sh,layout.mjs} | LC_ALL=C sort >proof/allow
git diff --name-only HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
git diff --name-only --diff-filter=A HEAD^ HEAD | LC_ALL=C sort | diff - proof/allow
test "$(git hash-object .github/workflows/uz801-release.yml)" = c3fb1cb5bda6cf15c7593aecfd1b1c51cc7ac390
test "$(git hash-object crate/src/botany.rs)" = 80f19242f1df593c1ab6dee4c3e4494d9a40ad6d
test "$(git hash-object crate/src/shared_bed.rs)" = 9e008b0b7ceb77d3f978c7f7ee8f1b7a5165b34d
test "$(git hash-object crate/src/sprout.rs)" = faba9e5155f6ae8cb6dfc97328bee69979ff3399
test "$(git hash-object crate/src/lifetime.rs)" = 9d68925b858a6a3991485dc7b56d5455acd3f610
git apply --check "$p/module.patch"
git apply "$p/module.patch"
test "$(git diff --name-only | tr "\n" " ")" = "crate/src/botany.rs crate/src/lifetime.rs crate/src/shared_bed.rs "
test ! -e crate/src/lifetime/shared_bed_blockage_r114.rs
cp "$p/native.rs" crate/src/lifetime/shared_bed_blockage_r114.rs
printf '%s\n' "$GITHUB_SHA" "$(git rev-parse 'HEAD^{tree}')" "$(git rev-parse HEAD^)" >proof/source
cargo generate-lockfile --manifest-path crate/Cargo.toml
(sha256sum crate/Cargo.lock; rustc --version) >>proof/source
