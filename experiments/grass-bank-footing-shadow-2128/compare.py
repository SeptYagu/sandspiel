"""Fail-closed exact stock parity and exposure, not a treatment result."""
from hashlib import sha256
from pathlib import Path
from collections import Counter
import json,re,sys
case,root,out=map(Path,sys.argv[1:])
cases=json.loads(case.read_text())
assert len(cases)==4
def rows(s,k):
    pre=k+' '
    return [json.loads(x.split(pre,1)[1]) for x in s.splitlines() if pre in x and re.fullmatch(r'(?:test [\w:]+ \.\.\. )?'+re.escape(pre)+r'\{.*\}',x)]
def evidence(d):
    h={}
    for line in (d/'evidence.sha256').read_text().splitlines():
        digest,n=re.fullmatch(r'([0-9a-f]{64})  ([\w.\-]+)',line).groups()
        assert n not in h and sha256((d/n).read_bytes()).hexdigest()==digest
        h[n]=digest
    assert set(h)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
    return (d/'native.log').read_text()
results=[]
assert {d.name for d in root.iterdir()}=={f"footing-stock-native-{c['case']}-{mode}" for c in cases for mode in ['on','off']}
for c in cases:
    pair={}
    for mode in ['off','on']:
        d=root/f"footing-stock-native-{c['case']}-{mode}"
        s=evidence(d);meta,=rows(s,'FOOTING_SHADOW_META');end,=rows(s,'FOOTING_SHADOW_CLOSED')
        daily=rows(s,'FOOTING_SHADOW_DAY')
        assert all(meta[k]==v for k,v in c.items())
        assert meta==json.loads((d/'opening.json').read_text())
        assert len(daily)==36 and [d['day'] for d in daily]==list(range(36))
        assert all(d['time']==meta['start']+d['day']*9600 and
               (d['water'],d['mineral'])==(meta['water'],meta['mineral']) and
               re.fullmatch('[0-9a-f]{64}',d['digest']) for d in daily)
        assert end['hash']==daily[-1]['digest'] and end['enabled']==(mode=='on')
        pair[mode]=(meta,daily,end,rows(s,'FOOTING_SHADOW_ROOT'))
    a,ad,ae,ar=pair['off'];b,bd,be,br=pair['on']
    assert a==b and ad==bd and ae['hash']==be['hash'] and ae['stock']==be['stock']
    assert not ar and len(br)==be['stock'] and len({r['id'] for r in br})==len(br)
    d=Counter()
    for r in br:
        i=r['id'];p=r['origin'];f=r['finish'];m=r['move']
        assert i>p['donor_seed']>p['mother']>p['opening_seed'] and p['at']+1==p['bed']
        assert bool(f is None or f[0]>=p['born'])
        d['parked' if p['parked'] else 'direct']+=1
        early=bool(f and f[1]=='Detached' and 0<f[0]-p['born']<=16)
        if early:d['parkedEarlyDetached' if p['parked'] else 'directEarlyDetached']+=1
        if m is not None:
            assert m['id']==i and m['src']==p['bed'] and m['dst']==m['src']+1 and not p['parked']
            assert p['initial_bed']==m['bed_before']['species']=='Organic'
            assert m['dest_before']['species']=='Empty'
            assert 0<m['tick']-p['born']<=16
            d['physicalFall']+=1
            if m['eligible']:d['physicalFallEligible']+=1
            if early and m['tick']<=f[0]:
                d['stockFallBeforeDirectDetach']+=1
                if m['eligible']:d['eligibleBeforeActualDetach']+=1
    result={'input':a,'stockCount':be['stock'],'final':be['hash'],
            **{k:d[k] for k in ('parked','direct','parkedEarlyDetached','directEarlyDetached','physicalFall',
                'physicalFallEligible','stockFallBeforeDirectDetach','eligibleBeforeActualDetach')}}
    results.append(result)
shapes={}
for n in [300,450]:
    rr=[r for r in results if r['input']['size']==n]
    assert len(rr)==2 and len([r for r in rr if r['input']['fresh']])==1
    exits=sum(r['directEarlyDetached'] for r in rr)
    observed=sum(r['stockFallBeforeDirectDetach'] for r in rr)
    hits=sum(r['eligibleBeforeActualDetach'] for r in rr)
    meet=exits>=20 and observed>0 and hits*100>=15*observed and all(r['eligibleBeforeActualDetach']>=4 for r in rr)
    shapes[str(n)]={'directEarlyDetached':exits,'stockFallBeforeDirectDetach':observed,
                  'eligibleBeforeActualDetach':hits,'supportPreflight':meet}
ok=all(s['supportPreflight'] for s in shapes.values())
verdict='STOCK_EXPOSURE_SUPPORTS_TRIAL_REVIEW_ONLY' if ok else 'VALID_STOCK_EXPOSURE_INSUFFICIENT'
out.mkdir(parents=True,exist_ok=True)
summary={'verdict':verdict,'cases':results,'sizes':shapes}
(out/'summary.json').write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print(json.dumps(summary,sort_keys=True,indent=2))
sys.exit(0 if ok else 3)
