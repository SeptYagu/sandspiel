"""Require exact founder and cohort records from production mild-cold behavior."""
import sys, json, hashlib
from pathlib import Path
rows=[[],[]]

tokens=('FUNGUS_COLD_HOLDOUT ', 'FUNGUS_OTHER ')
keys=(('habitat', 'season', 'seed', 'arm', 'id', 'ticks', 'outcome', 'censored', 'parts'), ('habitat', 'season', 'seed', 'arm', 'offspring', 'arrivals'))
expected=['ad79aec391d1eb07b2b6ab45ed2e10125cea5065ecf8e5d9c3045cf9fcea097b', 'fd7d67299a6c7760cc41c12c4b268f1eb50408477aaed29363256bec23434788']
for line in Path(sys.argv[1]).read_text().splitlines():
    for i, tag in enumerate(tokens):
        if tag not in line:
            continue
        obj=json.JSONDecoder().raw_decode(line.split(tag,1)[1])[0]
        rows[i].append(tuple(obj[k] for k in keys[i]))
assert [len(a) for a in rows]==[384,96]
assert all(len(set(a))==len(a) for a in rows)
for values, sha in zip(rows, expected):
    actual=hashlib.sha256(json.dumps(sorted(values),separators=(',',':')).encode()).hexdigest()
    assert actual==sha, (actual, sha)
print("Production rule agrees with all 384 held-out founder and 96 lineage rows")
