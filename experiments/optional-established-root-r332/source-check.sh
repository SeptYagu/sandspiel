#!/usr/bin/env bash
set -euo pipefail
src=f6f528be9814a575b52d2a64096af95e4aefc302
base=26dbb6e1b7664ad53bda84ccddbb37ea78d86c88
tree=aa0597cc8b5d1374957620e877d865a573b1de10
mkdir -p proof
[[ "$GITHUB_REPOSITORY" = SeptYagu/sandspiel && "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292 ]]
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r332-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r332-proof rev-parse HEAD^)" = 444cf5ff2acffa9b0518407fdf28fd0f1efa2e57
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
printf '%s\n' crate/Cargo.toml crate/src/botany.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = c00569c2f9df2dc22bcf9effa5133f28bb7ab142
test "$(git hash-object crate/src/botany.rs)" = 00171425c2ecd43fc5eae8c251b460c85bb1a056
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd prior-source&&sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-source/evidence.sha256|cut -d' ' -f1)" = dede5ba5510c3efbd8faad4f6f804e2cf50c9b0245dec7424f0983ef46ee4f6d
test "$(sed -n '2p' prior-source/source)" = "$base"
test "$(sha256sum prior-source/Cargo.lock|cut -d' ' -f1)" = c7a2ba89d39d6dbcae7c84d3338554f8f1a0dba7e05ab94288f90f8b4058da88
cp prior-source/Cargo.lock crate/Cargo.lock;cp crate/Cargo.lock crate/Cargo.toml crate/src/botany.rs proof/
git show HEAD^:crate/src/botany.rs >proof/base-botany.rs;git show HEAD^:crate/Cargo.toml >proof/base-Cargo.toml
rustc --version >proof/rustc.txt;cmp proof/rustc.txt prior-source/rustc.txt
wasm-pack --version >proof/wasm-pack.txt;cmp proof/wasm-pack.txt prior-source/wasm-pack.txt
python3 - <<'PY'
import tomllib
x=tomllib.load(open('proof/base-Cargo.toml','rb'));y=tomllib.load(open('proof/Cargo.toml','rb'))
assert y['features']['default']==x['features']['default'] and y['features']['established-root-secondary-mineral']==[]
assert {k:v for k,v in y['features'].items()if k!='established-root-secondary-mineral'}==x['features']
PY
