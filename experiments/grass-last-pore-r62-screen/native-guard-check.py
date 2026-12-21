import json,re,sys
from pathlib import Path
source=Path(sys.argv[1]);prefix=r"(?:test lifetime::mature_deep_water_r62::grass_last_pore_r62_guard \.\.\. )?"
lines=source.read_text().splitlines()
assert any(l.startswith("test result: ok. 1 passed; 0 failed;") for l in lines)
w=[]
for l in lines:
 if 'R62_LAST_PORE_MICRO ' not in l:continue
 m=re.fullmatch(prefix+r'R62_LAST_PORE_MICRO (\{.*\})',l)
 assert m,l
 w.append(json.loads(m[1]))
assert len(w)==1
v=w[0]['witnesses']
assert [x['case'] for x in v]==list(range(15))
assert all(x['identicalOtherBytes'] and len(x['budget'])==2 and len(x['rng'])==3 for x in v)
assert v[0]['moves']==[[8*9600+99,0,18,21]] and v[0]['budget']==[1,15]
assert all(x['moves']==[] for x in v[1:])
Path(sys.argv[2]).write_text(json.dumps(w[0],indent=2,sort_keys=True)+'\n')
print('NATIVE_PHYSICS_MECHANISM_ONLY 1 actual conserved W, 14 exact negatives; no reproduction or release conclusion')
