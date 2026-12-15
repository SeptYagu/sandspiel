import collections,hashlib,json,sys
from pathlib import Path
rows={}
for l in Path(sys.argv[1]).read_text().splitlines():
    if l.startswith('SUPPLY_CLOCK '):
        r=json.loads(l.split(' ',1)[1]);k=(r['season'],r['seed'],r['age_off'],r['arm'])
        assert k not in rows
        assert len(r['founders'])==9 and len(r['contact'])==len(r['coexist'])==72
        assert r['unselected']+len(r['slots'])==4
        assert r['delivered']==(0 if r['arm']==0 else len(r['slots']))
        assert len({tuple(x) for x in r['slots']})==len(r['slots'])
        rows[k]=r
assert len(rows)==144
for k,r in rows.items():
    assert r['slots']==rows[k[:3]+(1,)]['slots']
    if k[3]==1:assert r['delivered']==rows[k[:3]+(2,)]['delivered']
control=[[k[0],k[1],k[2],f['id'],f['ticks'],f['outcome']] for k,r in rows.items() if k[3]==0 for f in r['founders'] if f['species']=='Fungus']
assert len(control)==192
observed=hashlib.sha256(json.dumps(sorted(control),separators=(',',':')).encode()).hexdigest()
assert observed==Path('tests/supply-clock-reference.sha').read_text().strip(),observed
T=9600
def means(rr):
    out={}
    for sp in ('Fungus','Mite','Predator'):
        fr=[f for d in rr for f in d['founders'] if f['species']==sp]
        out[sp]=[len(fr),round(sum(f['ticks'] for f in fr)/len(fr)/T,4),sum(f['outcome'] is None for f in fr)]
    return out
def stats(rr):
    return dict(worlds=len(rr),delivered=sum(r['delivered'] for r in rr),contact_early=sum(sum(r['contact'][:8]) for r in rr),contact_late=sum(sum(r['contact'][8:]) for r in rr),
        coexisting=[sum(all(r['coexist'][d*4-1]) for r in rr) for d in (5,10,18)],founders=means(rr))
for off in (0,1):
    for arm in (0,1,2):
        rr=[r for k,r in rows.items() if k[2:]==(off,arm)]
        print(json.dumps(dict(age_off=off,arm=arm,**stats(rr),seasons={s:stats([x for x in rr if x['season']==s]) for s in range(4)}),sort_keys=True))
    early,paced=[],[]
    for k,r in rows.items():
        if k[2:]!=(off,1):continue
        t=rows[k[:3]+(2,)]
        assert [f['id'] for f in t['founders']]==[f['id'] for f in r['founders']]
        if t['delivered']>0 and t['delivered']==r['delivered']:
            early.append(r);paced.append(t)
    if early:print(json.dumps(dict(age_off=off,positive_dose_early=stats(early),positive_dose_delayed=stats(paced),zero_dose_worlds=24-len(early)),sort_keys=True))
