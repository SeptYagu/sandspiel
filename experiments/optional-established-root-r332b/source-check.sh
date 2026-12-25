#!/usr/bin/env bash
set -euo pipefail
src=f6f528be9814a575b52d2a64096af95e4aefc302
base=26dbb6e1b7664ad53bda84ccddbb37ea78d86c88
tree=aa0597cc8b5d1374957620e877d865a573b1de10
mkdir -p proof
[[ "$GITHUB_REPOSITORY" = SeptYagu/sandspiel && "$GITHUB_REF" = refs/heads/dot/test-visible-seed-own-water-r292 ]]
test "$(git rev-parse HEAD)" = "$src";test "$(git rev-parse HEAD^)" = "$base";test "$(git rev-parse 'HEAD^{tree}')" = "$tree"
test "$(git -C .r332b-proof rev-parse HEAD)" = "$GITHUB_SHA";test "$(git -C .r332b-proof rev-parse HEAD^)" = 010aef9d5f6c965f80e73c68ca90cdedeb602d82
test -z "$(git diff --name-only)"
printf '%s\n' "$GITHUB_SHA" "$src" "$tree" "$base" >proof/source
printf '%s\n' crate/Cargo.toml crate/src/botany.rs |diff - <(git diff --name-only HEAD^ HEAD|LC_ALL=C sort)
test "$(git hash-object crate/Cargo.toml)" = c00569c2f9df2dc22bcf9effa5133f28bb7ab142
test "$(git hash-object crate/src/botany.rs)" = 00171425c2ecd43fc5eae8c251b460c85bb1a056
test "$(git hash-object .github/workflows/uz801-release.yml)" = 26267c49aa72e5fab9d9df69f7fe6de040e46ea1
(cd prior-source&&sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-source/evidence.sha256|cut -d' ' -f1)" = efc1bbf37a7db602aa6d7ece8efb355f1421a39fb181d97671a292ce0f1832a5
test "$(sed -n '2p' prior-source/source)" = "$src"
test "$(sha256sum prior-source/Cargo.lock|cut -d' ' -f1)" = d2cf484ca87533db4a73fecd7e5991ee47d6d299df2b7cc1cd541eca33ad4adf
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
# Actual old source, not a proxy. Both exact sources use the originally sealed .108 lock.
test "$(git -C .r332-old rev-parse HEAD)" = "$base"
test "$(git -C .r332-old rev-parse 'HEAD^{tree}')" = 7ddec4b1f0d2b08586db08db2508aea3efcfafde
test -z "$(git -C .r332-old diff --name-only)"
cp proof/Cargo.lock .r332-old/crate/Cargo.lock
(cd prior-old-source && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-old-source/evidence.sha256|cut -d' ' -f1)" = dede5ba5510c3efbd8faad4f6f804e2cf50c9b0245dec7424f0983ef46ee4f6d
(cd prior-mode && sha256sum --strict --check evidence.sha256)
test "$(sha256sum prior-mode/evidence.sha256|cut -d' ' -f1)" = 0550cf311cac6fbe88c34c363f90c3ed2e43da7d99a3d75aa88091cfdb4e01b6
cmp prior-old-source/Cargo.lock prior-mode/Cargo.lock
cmp prior-source/rustc.txt prior-old-source/rustc.txt
cmp prior-source/wasm-pack.txt prior-old-source/wasm-pack.txt
cp prior-old-source/Cargo.lock proof/prior-Cargo.lock
cp prior-source/actual-dist.sha256 proof/original-candidate-actual-dist.sha256
cp prior-old-source/actual-dist.sha256 proof/prior-old-actual-dist.sha256
cp prior-mode/evidence.sha256 proof/prior-mode-evidence.sha256
cp prior-source/evidence.sha256 proof/prior-failed-checker-evidence.sha256
cp prior-old-source/evidence.sha256 proof/prior-old-evidence.sha256
