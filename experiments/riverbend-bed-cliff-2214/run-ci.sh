#!/usr/bin/env bash
set -euo pipefail
base=experiments/riverbend-bed-cliff-2214
dir="$GITHUB_WORKSPACE/evidence";mkdir -p "$dir"
# Limit each leg and preserve partial evidence without calling timeout a valid result.
phase(){ local label="$1"; shift; local rc=0; "$@" >"$dir/$label.log" 2>&1 || rc=$?; printf '%s\n' "$rc" >"$dir/$label.rc"; }
export CARGO_TERM_COLOR=never
# Stage 1: replay the pinned original non-test engine and its exact original constructor.
phase gold timeout --kill-after=5s 34m env RB_CAP=403200 crate/target/release/rb-gold-ci
# Stage 2: never let missing/different physical anchors be hidden by a candidate improvement.
# The simultaneous A and B are independent game processes on CI, not two worlds on hardware.
phase A timeout --kill-after=5s 49m env RB_RNG=39976960 RB_ARM=A RB_CAP=403200 "$RB_TEST" lifetime::rb_bed_ab::rb_bed_pair --exact --ignored --nocapture --test-threads=1 &
a=$!
phase B timeout --kill-after=5s 49m env RB_RNG=39976960 RB_ARM=B RB_CAP=403200 "$RB_TEST" lifetime::rb_bed_ab::rb_bed_pair --exact --ignored --nocapture --test-threads=1 &
b=$!
wait "$a";wait "$b"
if [[ $(cat "$dir/A.rc") == 0 && $(cat "$dir/B.rc") == 0 && $(cat "$dir/gold.rc") == 0 ]]; then
 phase holdA timeout --kill-after=5s 4m env RB_RNG=39977017 RB_ARM=A RB_CAP=9600 "$RB_TEST" lifetime::rb_bed_ab::rb_bed_pair --exact --ignored --nocapture --test-threads=1 &
 a=$!
 phase holdB timeout --kill-after=5s 4m env RB_RNG=39977017 RB_ARM=B RB_CAP=9600 "$RB_TEST" lifetime::rb_bed_ab::rb_bed_pair --exact --ignored --nocapture --test-threads=1 &
 b=$!
 wait "$a";wait "$b"
fi
python3 "$base/analyze.py" "$dir"
