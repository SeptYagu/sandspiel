"""Verify endpoints and group actual final in-game fungal metabolism observations."""
from collections import Counter,defaultdict
import hashlib,json,sys
from pathlib import Path
def read(file,marker):
    for line in Path(file).read_text().splitlines():
        if marker in line:
            yield json.JSONDecoder().raw_decode(line.split(marker,1)[1])[0]
def identity(r):
    return tuple(r[k] for k in ('habitat','season','seed','id','ticks','outcome','censored','parts'))
rows=list(read(sys.argv[1],'FUNGUS_METABOLISM '))
assert len(rows)==160 and len({identity(r)[:4] for r in rows})==160
digest=hashlib.sha256(json.dumps(sorted(map(identity,rows)),separators=(',',':')).encode()).hexdigest()
assert digest=='85452a16ec1594c0cb53a20aeba8bcce0da7274a356442af3b315d9477d568a8',digest
for r in rows:
    events=r['events']
    assert r['start']==r['season']*96000
    assert len(events)<=64 and all(len(e)==14 for e in events)
    assert all(r['start']<=e[0]<=r['start']+r['ticks'] for e in events)
    assert all(x[0]<=y[0] for x,y in zip(events,events[1:]))
    assert all(e[11]<=100 and e[8]<=26 and e[9]<=8 and all(e[i] in (0,1) for i in (4,5,6,7)) for e in events)
    if r['outcome']=='Exhausted':
        assert events and events[-1][0]==r['start']+r['ticks'] and events[-1][11]==0
    else:
        # Gastric predation is not evidence about availability of fungal energy.
        assert r['outcome']=='Eaten',r['outcome']
for habitat in range(2):
 for season in range(4):
    allrows=[r for r in rows if (r['habitat'],r['season'])==(habitat,season)]
    assert len(allrows)==20
    rr=[r['events'] for r in allrows if r['outcome']=='Exhausted']
    counts=Counter()
    for es in rr:
        # A founder is the unit: 64 late events may include multiple patches of the same colony.
        counts['final_with_water']+=es[-1][12]>0
        counts['final_in_suitable_temp']+=3<=es[-1][3]-32768<=42
        counts['no_late_adjacent_food']+=not any(e[4] or e[5] for e in es)
        counts['no_late_real_digestion']+=not any(e[8] or e[9] for e in es)
        counts['no_late_water_taken']+=not any(e[7] for e in es)
        counts['no_late_water_available']+=not any(e[6] for e in es)
        counts['late_adjacent_but_no_digestion']+=any(e[4] or e[5] for e in es) and not any(e[8] or e[9] for e in es)
        counts['empty_reserves_through_window']+=not any(e[2] or e[12] for e in es)
        counts['events']+=len(es)
        counts['fuel_wood']+=sum(e[8] for e in es)
        counts['fuel_litter']+=sum(e[9] for e in es)
        counts['maintenance_requested']+=sum(e[10] for e in es)
    ext=[es[-1][0]-es[0][0] for es in rr]
    print(json.dumps(dict(habitat=habitat,season=season,founders=20,exhausted=len(rr),eaten=20-len(rr),
        window_ticks=[min(ext),max(ext)],counts=dict(counts)),sort_keys=True))
