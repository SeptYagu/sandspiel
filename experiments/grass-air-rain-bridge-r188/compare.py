from pathlib import Path
from hashlib import sha256
import json,os,sys

base,out=map(Path,sys.argv[1:])
cases=['g300-s','w300-u','g450-a','w450-w']
def arm(case,mode):
    d=base/f'r188-world-{case}-{mode}'
    assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
    read={}
    for line in (d/'evidence.sha256').read_text().splitlines():
        digest,n=line.split('  ./',1)
        assert n not in read and '/' not in n and sha256((d/n).read_bytes()).hexdigest()==digest
        read[n]=digest
    assert set(read)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
    assert read['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
    row=json.loads((d/'native.json').read_bytes())
    op=json.loads((d/'opening.json').read_bytes())
    assert row['opening']==op and row['case']==op['label']==case and row['arm']==mode and row['normalAge']
    assert op['n']==int(case[1:4]) and len(row['marks'])==22
    for i,m in enumerate(row['marks']):
        assert m['day']==i and m['tick']==op['openingTick']+9600*i
        assert sum(m['water'])==m['W']==op['W'] and sum(m['minerals'])==m['N']==op['N']
    return row
assert {p.name for p in base.iterdir()}=={f'r188-world-{c}-{m}' for c in cases for m in ('off','on')}
answer=[]
for case in cases:
    a,b=[arm(case,m) for m in ('off','on')]
    assert a['observation'] is None and a['marks']==b['marks'] and a['opening']==b['opening']
    e=b['observation']; n=b['opening']['n']
    assert e['stockLiquidReleaseOverDryRootRoute']<=e['stockLiquidReleaseOverPhysicalRoute']<=e['stockCloudBecameLiquid']
    raw=e['distinctDaySoilOwnerOpportunities']; rows={tuple(r) for r in raw}
    assert len(raw)==len(rows)<=e['routeFacingIdentifiedDryRootVisits']<=e['openAirRouteToActualWarmDryFertileSoilVisits']<=e['positiveAtStockDewVisits']<=e['lowOpenTaggedStockSteamVisits']
    assert all(0<=d<21 and 0<=j<n*n and k>=0 for d,j,k in rows)
    first=e['firstBlockedRoute']
    assert (first is not None)==bool(rows)
    if first:
        assert 0<first['actualAir']<=first['stockDew'] and 2<=first['gap']<=8
        assert first['source']+first['gap']==first['soil'] and first['source']//n==first['soil']//n
        assert first['source']%n>=n//3 and first['soilTemp']>0
        assert (max(0,first['tick']-a['opening']['openingTick']-1)//9600,first['soil'],first['rootOwner']) in rows
    days=len({d for d,_,_ in rows}); sites=len({j for _,j,_ in rows}); owners=len({k for _,_,k in rows})
    admitted=len(rows)>=12 and sites>=6 and owners>=4 and days>=4
    answer.append(dict(case=case,size=n,raw=e,distinct=len(rows),days=days,sites=sites,liveOwners=owners,pairUnchanged=True,exposureSupported=admitted))
sizes={x["size"] for x in answer if x['exposureSupported']}
status='R188_STOCK_EXPOSURE_ONLY_CAUSAL_GUARD_REQUIRED' if sizes=={300,450} else 'R188_AIRBORNE_ALTITUDE_EXPOSURE_TOO_SCARCE'
out.write_text(json.dumps(dict(status=status,noProduction=True,noEcologicalEfficacy=True,sizes=sorted(sizes),pairs=answer),indent=2,sort_keys=True)+"\n")
print(status)
