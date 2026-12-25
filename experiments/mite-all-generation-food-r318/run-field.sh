#!/usr/bin/env bash
set -euo pipefail
lab=.r318-proof/experiments/mite-all-generation-food-r318
src=5cb81060dec156b9c3192f00fdd579b1a1d6621c
mkdir -p proof
test "$(git rev-parse HEAD)" = "$src";test "$(git -C .r318-proof rev-parse HEAD)" = "$GITHUB_SHA"
(cd build && sha256sum --strict --check evidence.sha256)
test "$(head -1 build/source)" = "$GITHUB_SHA";test "$(sed -n '2p' build/source)" = "$src";cp build/source proof/source
(cd old && sha256sum --strict --check evidence.sha256)
case "$ARM" in
  crown-wet-litter) prior=a47d44bab8e9c718db8793e565728b8a58819b34ad15e10e1241679d80a85435; window=d164706484d5e94e56e3269393f0c32142123b0b477cb065e18ae2588d747495;;
  crown-wet-litter-demand) prior=ab55d02a56bbc165342ed6a2f2d10a4a1b027a4267e0fbb2c4945aff7439845a; window=4729bcd5cc771eebe948667771a3825a0f6433e81b507a7d1d9eb3f76d6592f1;;
  *) exit 2;;
esac
test "$(sha256sum old/evidence.sha256|cut -d' ' -f1)" = "$prior"
test "$(sha256sum old/window.json|cut -d' ' -f1)" = "$window"
test "$(sha256sum old/opening.json|cut -d' ' -f1)" = c34fed8d1ac4a150919ab148708cee84f05a5bf337600569276c8615a79a1eb5
cp old/opening.json proof/opening.json
printf '%s\n' "$prior" "$window" >proof/original-prior-digests
cp build/actual-neutral-receipt.txt proof/actual-neutral-receipt.txt
export MITE_F0_WORLD="$PWD/proof/opening.json" MITE_F0_RESULT="$PWD/proof/window.json" MITE_F0_ARM="$ARM"
bin="$PWD/build/sandtable-native";chmod u+x "$bin"
sha256sum "$bin" | cut -d' ' -f1 >proof/binary.sha256;cmp proof/binary.sha256 build/binary.sha256
"$bin" lifetime::mite_founder_window_diagnosis::measure_real_founder_brood_windows --exact --ignored --nocapture --test-threads=1 >proof/native.log 2>&1 || { tail -120 proof/native.log;exit 1; }
grep -Fq 'test result: ok. 1 passed; 0 failed' proof/native.log
python3 - "$lab" "$ARM" <<'PY'
import sys,json
from pathlib import Path
sys.path.insert(0,sys.argv[1]);from review import audit
v=audit(Path('proof'),Path('old'),sys.argv[2]=='crown-wet-litter')
Path('proof/actual-receipt-summary.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
PY
