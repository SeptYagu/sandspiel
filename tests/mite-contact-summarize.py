import json,sys
from pathlib import Path
from collections import Counter
rows=[json.loads(l) for l in Path(sys.argv[1]).read_text().splitlines()]
oracle=json.loads(Path('tests/mite-contact-v254-oracle.json').read_text())
assert len(rows)==5
deltas=Counter()
for r in rows:
    ref,c=r['arms']
    k=f"{r['season']}-{r['seed']}-{int(r['ageOff'])}"
    assert [ref['initial'],ref['final']]==oracle[k],k
    assert ref['ledger']==c['ledger']
    assert ref['candidate'] is False and c['candidate'] is True
    changed=c['changed'];deltas['changedTie']+=changed
    deltas["baselineAttempts"]+=ref["attempts"];deltas["baselineReachable"]+=ref["reachable"]
    deltas["candidateAttempts"]+=c["attempts"]
    if not changed:assert ref['final']==c['final']
    for species,want in [('Mite',4),('Predator',1),('Plant',25)]:
        obs=lambda t:{x['id']:x for x in t['rows'] if x['species']==species and x['founder']}
        old,new=obs(ref),obs(c);assert len(old)==len(new)==want and old.keys()==new.keys()
        delta=[new[i]['age']-old[i]['age'] for i in old]
        deltas[species+'Better']+=sum(d>0 for d in delta);deltas[species+'Worse']+=sum(d<0 for d in delta)
        deltas[species+'Ticks']+=sum(delta)
        deltas[species+'AliveChange']+=sum(new[i]['alive']-old[i]['alive'] for i in old)
        deltas[species+'BroodChange']+=sum(x['species']==species and not x['founder'] for x in c['rows'])-sum(x['species']==species and not x['founder'] for x in ref['rows'])
print(json.dumps(deltas,sort_keys=True))
