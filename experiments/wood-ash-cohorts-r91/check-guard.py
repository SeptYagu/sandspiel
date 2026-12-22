import json
import re
import sys
from pathlib import Path

raw = Path(sys.argv[1]).read_text()
assert len(re.findall(r"(?m)^test result: ok\. 1 passed; 0 failed;", raw)) == 1
pattern = r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R90_NATIVE (\{[^\n]+\})$"
records = [json.loads(x) for x in re.findall(pattern, raw)]
cases = [
    ("wet-depleted", 29071, 8, 6, 0, "burn", 1, True),
    ("wet-depleted-repeat", 29077, 8, 6, 0, "burn", 1, True),
    ("exact-capacity", 29083, 8, 6, 11, "burn", 1, False),
    ("dry-does-not-recover", 29087, 8, 0, 0, "burn", 1, False),
    ("not-enough-room", 29091, 8, 6, 12, "burn", 0, False),
    ("stone-footing", 29093, 8, 0, 0, "burn", 0, False),
    ("bottom-edge", 29099, 16, 0, 0, "burn", 0, False),
    ("no-ignition", 29101, 8, 6, 0, "unlit", 0, False),
    ("water-quenched", 29107, 8, 6, 0, "quench", 0, False),
]
assert len(records) == len(cases)
for r, (name, seed, y, w, n, event, transfers, recovery) in zip(records, cases):
    assert (r["case"], r["rng_fixture"]) == (name, seed)
    assert r["exact_no_new_rng_or_heat_on_burn"] is True
    assert r["before_wn"] == [w, n+4]
    ignition, end, quench = r["ignition_tick"], r["completion_tick"], r["quench_tick"]
    payment = r["payments"]
    assert len(payment) == transfers
    if event == "burn":
        assert 0 < ignition < end <= 384 and quench == 0
        assert r["after_stock_ash_wn"] == [[w,n],[w,n+4*transfers]]
        if transfers:
            assert payment == [[end-1, 8, y, 4, n, n+4, w]]
    elif event == "quench":
        assert 0 < ignition < quench <= 384 and end == 0
        assert r["after_stock_ash_wn"] == [[w+1,n+4]] * 2
    else:
        assert ignition == end == quench == 0
        assert r["after_stock_ash_wn"] == [[w,n+4]] * 2
    birth, followed, owner, vigor = r["later_germ_end_id_energy"]
    if recovery:
        assert end < birth < 1024 and followed == birth + 320 and owner > 0 and vigor >= 12
    else:
        assert [birth, followed, owner, vigor] == [0,0,0,0]

result = {
    "classification": "R90_E5_NATIVE_MECHANISM_AND_CONTROLLED_REESTABLISHMENT",
    "actual_cases": records,
    "scope": "authored simulated disturbance; not natural incidence, reproduction, ecology admission or a release",
}
Path(sys.argv[2]).write_text(json.dumps(result, sort_keys=True, indent=2)+"\n")
print(json.dumps(result, sort_keys=True))
