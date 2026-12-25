#!/usr/bin/env bash
set -euo pipefail
src=15a6ec1c2245fceb7490f677d17dd20d0ba0c722
base=12d2434678dbd2cefd65f52856a7c9ed2c05b459
tree=e6053f7268f57d2db91c0fee3fa7fd25b04eebcc
mkdir -p proof
[[ "$GITHUB_REPOSITORY" = SeptYagu/sandspiel && "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292 ]]
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r327-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r327-proof rev-parse HEAD^)" = 74cb67b6d79be47b86ef20761bcd406f54401b65
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
printf '%s\n' crate/Cargo.toml crate/src/fauna.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = 67519a6ed88326b779234dd7e04a66e6028a35b8
test "$(git hash-object crate/src/fauna.rs)" = e7e947ced9f475c5fdd54cd26e6a7c7602d859a1
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd prior-source&&sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-source/evidence.sha256|cut -d' ' -f1)" = c3b2adadcba2bdeb29c741d75c0756df3988094127c271a9d70a82f3ef801b79
test "$(sed -n '2p' prior-source/source)" = "$base"
test "$(sha256sum prior-source/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior-source/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/fauna.rs proof/
git show HEAD^:crate/src/fauna.rs >proof/base-fauna.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-source/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt prior-source/wasm-pack.txt
python3 - <<'PY'
import tomllib
x=tomllib.load(open('proof/base-Cargo.toml','rb'));y=tomllib.load(open('proof/Cargo.toml','rb'))
assert y['features']['default']==x['features']['default'] and y['features']['mite-early-detrital-mineral']==['fertile-crown-seed','mite-sated-wet-foraging']
assert {k:v for k,v in y['features'].items()if k!='mite-early-detrital-mineral'}==x['features']
PY
