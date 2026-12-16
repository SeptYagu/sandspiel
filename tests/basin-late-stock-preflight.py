from collections import defaultdict,Counter
from itertools import product
from pathlib import Path
import json,sys
rows={}
seeds=[257,263,269,271,277,281]
for line in Path(sys.argv[1]).read_text().splitlines():
 if not line.startswith("LATE_STOCK_PREFLIGHT "):continue
 d=json.JSONDecoder().raw_decode(line.split(' ',1)[1])[0]
 k=(d['season'],d['off'],d['seed'],d['day'])
 assert k not in rows
 rows[k]=d
assert set(rows)==set(product(range(4),[False,True],seeds,[2,3]))
names=['alive','damp','already_edible','legacy','expand_site','expand_donor','expand_both']
sums=defaultdict(Counter)
for (season,off,seed,day),d in rows.items():
 base=rows[season,off,seed,2]
 assert d['initial']==base['initial'] and d['stock']==base['stock']
 assert len(d['founders'])==4 and len({x['id'] for x in d['founders']})==4
 assert [x['id'] for x in d['founders']]==[x['id'] for x in base['founders']]
 for f in d['founders']:
  if not f['alive']:assert not f['expand_both']
  assert not f['legacy'] or f['expand_site'] and f['expand_donor']
  assert not f['expand_site'] or f['expand_both']
  assert not f['expand_donor'] or f['expand_both']
  assert f['expand_both']==(f['site'] and f['donors']>0)
  for k in [(season,off,day),("all",off,day)]:
   b=sums[k];b['initial']+=1
   for n in names:b[n]+=int(bool(f.get(n)))
   b['eligible_with_inert']+=int(f['inert']>0)
for (s,o,d),b in sorted(sums.items(),key=lambda row:(str(row[0][0]),row[0][1:])):
 print(json.dumps({'season':s,'age_death_off':o,'day':d,**b,'coverage':b['expand_both']/b['alive'] if b['alive'] else None},sort_keys=True))
