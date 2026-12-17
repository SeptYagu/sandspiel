import sys, json, collections
from pathlib import Path
rows=[json.loads(l[12:]) for l in Path(sys.argv[1]).read_text().splitlines() if l.startswith('FUNGUS_GATE ')]
assert len(rows)==96 and len({(r['habitat'],r['season'],r['seed'],r['arm']) for r in rows})==96
for r in rows:assert len(r['hist'])==64 and r['arm'] in (2,3)
fields={'all_old':lambda m:True,'active_odd':lambda m:m&33==33,'eligible':lambda m:m&55==55,
 'remove_water':lambda m:m&53==53,'remove_wood':lambda m:m&51==51,'remove_low':lambda m:m&39==39,
 'ignore_phase':lambda m:m&23==23,'allow_litter':lambda m:m&51==51 and bool(m&12),
 'low_with_water_only':lambda m:m&51==51,'low_with_litter_only':lambda m:m&59==59}
for h in range(2):
 for a in (2,3):
  ss=[r for r in rows if r['habitat']==h and r['arm']==a]
  d={name:sum(v for r in ss for m,v in enumerate(r['hist']) if f(m)) for name,f in fields.items()}
  assert d['all_old']>0
  print(json.dumps({'habitat':h,'arm':a,'pulses':d}))
