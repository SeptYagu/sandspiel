from pathlib import Path
from hashlib import sha256
import json,os,sys
base,out=map(Path,sys.argv[1:])
def valid(path):
    p=base/path; hs={}
    assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    for row in (p/'evidence.sha256').read_text().splitlines():
        h,k=row.split('  ./',1)
        assert k not in hs and '/' not in k and sha256((p/k).read_bytes()).hexdigest()==h
        hs[k]=h
    assert set(hs)=={x.name for x in p.iterdir() if x.is_file()}-{'evidence.sha256'}
    return p,hs
p,guard_ledger=valid('r159-guard')
g=json.loads((p/'guard.json').read_bytes())
assert g['native'] and g['exactPairs']==5 and g['noPhysicsChange'] and len(g['cases'])==5
assert g['cases'][0]['trace']['sample'][0]['sameOwnerAll'] is True
assert g['cases'][1]['trace']['sample'][0]['sameOwnerAll'] is False
results=[]
for label in ['g300-s','w300-u','g450-a','w450-s']:
    halves=[]
    for arm in ['off','on']:
      path,ledger=valid(f'r159-world-{label}-{arm}')
      assert ledger['Cargo.lock']==guard_ledger['Cargo.lock']
      r=json.loads((path/'native.json').read_bytes()); assert r['case']==label and r['arm']==arm and r['normalAge'] and len(r['checks'])==43
      halves.append(r)
    a,b=halves;k={'arm','survey'}
    assert a['survey'] is None and b['survey'] is not None
    assert {n:v for n,v in a.items() if n not in k}=={n:v for n,v in b.items() if n not in k}
    assert all(x[-1]==b['checks'][0][-1] for x in b['checks'])
    ids={i for i,_,_ in b['realOpeningParents']}
    rows=[(owner,day,t) for owner,day,t in b['survey']['dayRows'] if owner in ids]
    assert len({(i,d) for i,d,_ in rows})==len(rows)
    count=lambda ix:sum(t[ix] for _,_,t in rows)
    both=lambda ix:[len({i for i,_,t in rows if t[ix]}),sum(t[ix]>0 for _,_,t in rows)]
    for _,_,t in rows:
        assert len(t)==8 and all(v>=0 for v in t)
        assert t[5]==t[6]+t[7] and t[5]<=t[4]<=t[2]
    co,e,f=count(5),count(6),count(7)
    exact,both_days=both(6);ambiguous_owners,ambiguous_days=both(7)
    coarse_days=both(5)[1]
    passed=exact>=5 and both_days>=10 and co>0 and e*100>=95*co and ambiguous_days*100<=5*coarse_days
    actual=b['realNewPlantSeeds']; assert len({x[0] for x in actual})==len(actual)
    results.append(dict(case=label,size=b['open']['n'],trueOpeningParents=len(ids),
      stockNewOpeningParentSeed=sum(t[-1] for t in actual),stockNewAllRealPlantSeed=len(actual),closedWn=b['checks'][0][-1],
      exactObserverCheckpoints=43,physicalSlotsByRoot={'belowOnly':both(2),'aboveOnly':both(1),'bothBlocked':both(3)},
      belowOnlyOneConditionAndN0=both(4),sameStampPossible=both(5),trueSameOwner=both(6),wouldMixParents=both(7),
      allStockGeometryEvents=[count(i) for i in range(8)],qualifying=passed))
n=sum(v['qualifying'] for v in results)
r=dict(status='R159_VISIBLE_SIDE_SUPPORT_WORTH_FUTURE_TREATMENT_TEST' if n>=3 else 'R159_SIDE_SUPPORTED_HEAD_NO_SCOPE',
       cases=results,qualifyingMaps=n,nativeGuard=g,noIntervention=True,noNewBirthClaim=True,noRelease=True)
out.write_text(json.dumps(r,sort_keys=True,indent=2)+'\n')
print(r['status'])
sys.exit(0 if n>=3 else 2)
