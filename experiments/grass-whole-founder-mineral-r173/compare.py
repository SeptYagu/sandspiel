from pathlib import Path
from hashlib import sha256
from collections import Counter
import json,os,sys
B,O=map(Path,sys.argv[1:])
D=9600
END=22
NAMES=['no-warm-own-soil','own-soil-no-current-N','positive-N-dry-gate',
       'positive-N-other-or-mixed','current-paid-N-stored-other-tissue',
       'other-post-transport-N-without-new-soil-payment','unknown-phase']
CASES=['g300-s','m300-a','g450-u','w450-w','f0-g-s','f0-g-a']
digest=lambda z:sha256(z).hexdigest()
def load(case,arm):
    p=B/f'r173-world-{case}-{arm}'; hs={}
    for line in (p/'evidence.sha256').read_text().splitlines():
        h,k=line.split('  ./',1)
        assert k not in hs and '/' not in k and digest((p/k).read_bytes())==h
        hs[k]=h
    assert set(hs)=={k.name for k in p.iterdir() if k.is_file()}-{'evidence.sha256'}
    assert hs['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    z=json.loads((p/'native.json').read_bytes())
    assert z['normalAge'] and z['arm']==arm and z['case']==case
    if not case.startswith('f0-'):assert z['opening']==json.loads((p/'opening.json').read_bytes())
    return z
report=[]
for c in CASES:
    a,b=[load(c,q) for q in ('off','on')]
    assert a['observer'] is None and b['observer'] is not None
    assert {k:v for k,v in a.items() if k not in ('arm','observer')}=={k:v for k,v in b.items() if k not in ('arm','observer')}
    start=b['opening']['openingTick']
    assert len(b['states'])==END+1 and all(v['day']==i and v['tick']==start+i*D and
      [sum(v['water']),sum(v['minerals'])]==b['budget'] for i,v in enumerate(b['states']))
    init=b['initial'];roster=b['trueFounders'];real=b['first5PhysicalNewSeeds']
    controlled=c.startswith('f0-')
    assert len(set(init))==len(init)==(100 if controlled else b['opening']['Seed'])
    if controlled:assert sorted(map(int,roster))==sorted(init)
    complete={int(k) for k,(birth,_end) in roster.items() if birth+5*D<=start+END*D or _end is not None}
    for kid,(m,t,stop) in real.items():
        p=str(m);assert p in roster and int(kid)>m
        bth,dth=roster[p];assert bth<=t<bth+5*D and (dth is None or t<=dth[0])
        if stop:assert t<=stop[0]
    observed=b['observer']
    total=Counter();mothers={k:set() for k in NAMES};score=Counter()
    admissions=set();ready=0;ndays=0;ownership=set()
    for o,ds in observed['ownerRows'].items():
        assert o in roster and len({q['ownerDay'] for q in ds})==len(ds)
        birth,end=roster[o]
        for row in ds:
            day=row['ownerDay'];aa=row['n0Classes'];wf=row['firstExamples']
            assert 0<=day<5 and len(aa)==7 and all(x>=0 for x in aa)
            assert {int(k) for k in wf}=={i for i,n in enumerate(aa) if n>0}
            for k,z in wf.items():
                t=z['tick'];assert birth+day*D<=t<birth+(day+1)*D and (end is None or t<=end[0])
                assert z['actualN']==0 and z['actualE']>=77
                p=z['lastCompleteTransportOfSameTick']
                if p:
                    assert p['positiveSites']<=p['warmSites'] and p['postTransportOwnN']>=0
                    if int(k)==2:assert p['positiveSites'] and p['dryGateContacts'] and not p['soilDebits']
                    if int(k)==4:assert p['soilDebits']>0 and p['postTransportOwnN']>0
            if int(o) not in complete:continue
            ready+=row['positiveBranchN'];score['paidClone']+=row['actualPaidClones'];score['paidSeedBranches']+=row['actualPaidBranchSeeds']
            if not any(aa):continue
            ndays+=1;ownership.add(int(o))
            for k,n in enumerate(aa):total[NAMES[k]]+=n
            # To qualify, every day is still in the denominator including mixed or unmatched chronology.
            winners=[i for i,f in enumerate(aa) if f*2>sum(aa)]
            if winners:
                k=NAMES[winners[0]]
                score[k]+=1;mothers[k].add(int(o))
    fixes={'no-warm-own-soil','own-soil-no-current-N','positive-N-dry-gate','current-paid-N-stored-other-tissue',
           'other-post-transport-N-without-new-soil-payment'}
    for q,n in score.items():
        if q in fixes and n>=12 and n*2>ndays and len(mothers[q])>=5:admissions.add(q)
    report.append(dict(case=c,board=b['opening']['n'],controlled=controlled,completeTrueOwners=len(complete),knownTrueOwners=len(roster),
      trueInitialGrainsOrF0=len(init),actualDirectNewSeeds=len(real),verifiedDeniedDonorDays=ndays,
      actualOpenWithMineral=ready,trackedDistinctActualOwners=len(ownership),dominantOwnerDays=dict(score),contactCounts=dict(total),
      distinctMothersBySource={k:len(v) for k,v in mothers.items()},wellSupportedGroups=sorted(admissions)))
compact={}
for name in NAMES:
    maps=[r for r in report if not r['controlled'] and name in r['wellSupportedGroups']]
    f0=[r for r in report if r['controlled'] and name in r['wellSupportedGroups']]
    if len(maps)>=3 and {r['board'] for r in maps}=={300,450} and f0:
        compact[name]=[r['case'] for r in maps+f0]
out=dict(status='R173_SUPPLY_CATEGORY_REQUIRES_CAUSAL_SCREEN' if compact else 'R173_NO_BROAD_REPEATED_EARLY_FOUNDER_SOURCE',
         observerExact=True,notLostSeeds=True,notCausal=True,noTreatment=True,report=report,warrantedGroups=compact)
O.write_text(json.dumps(out,indent=2,sort_keys=True)+chr(10))
print(out['status'])
sys.exit(0 if compact else 2)
