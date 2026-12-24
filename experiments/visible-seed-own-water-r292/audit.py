"""Actual original ordinary stock control and future active seed/root native results.
No fabricated candidate readout. Run without args only inspects pinned certified archives.
"""
from pathlib import Path
import json,zipfile,hashlib,collections,sys
D=9600

def audit(v,mode='historical',prior=None):
    assert v['normalAge'] and v['untreated']==(mode!='active')
    initial={x[0]:x for x in v['initialSeeds']};M={x[0]:x for x in v['originalParents']};S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']};F={x[1]:x for x in M.values()};assert len(initial)==100
    assert len(M)==len(F)==len(v['originalParents']) and len(S)==len(v['newRealDirectSeeds']) and len(G)==len(v['realGerminatedDirectChildren'])
    assert all(initial[p][2]==[b,'Germinated'] for _,p,b,_ in M.values())
    assert all(p in M and M[p][2]<=b and (M[p][3]is None or b<=M[p][3][0])for _,p,b,_ in S.values())
    assert all(S[s][3]==[g[2],'Germinated']for s,g in G.items())
    day=v['days'];assert len(day)==57
    for k,x in enumerate(day):
        assert x['day']==k and x['tick']==day[0]['tick']+k*D and x['budget']==v['budget']
        assert [sum(x['water']),sum(x['minerals'])]==v['budget']
    for s,g in G.items():
        if g[4]:assert (not g[4][1]or g[4][0]) and 7*D<=g[4][2]-g[2]<8*D
    if prior:
        for k in ('budget','opening','identicalBrushPlacementSHA'):assert v[k]==prior[k]
        assert day[0]==prior['days'][0] and [x[:2]for x in initial.values()]==[x[:2]for x in prior['initialSeeds']]
    facts=v.get('r292',{});assert (mode=='historical')==('r292'not in v)
    if mode!='historical':assert facts['mode']==mode
    first={q[1]:q for q in facts.get('firstActualEligible',[])};paid={q[1]:q for q in facts.get('paid',[])}
    assert len(first)==len(facts.get('firstActualEligible',[])) and len(paid)==len(facts.get('paid',[])) and set(paid)<=set(first)
    if mode!='active':assert not paid
    rejected={q[1]:q for q in facts.get('firstActualRejectedBroadEligible',[])}
    rejected_visits=facts.get('realBroadReadyButLastMineralRejectedVisits',0)
    assert len(rejected)==len(facts.get('firstActualRejectedBroadEligible',[])) and rejected_visits>=len(rejected)
    if 'realBroadReadyButLastMineralRejectedVisits' in facts:
        assert all(q[7]>1 and q[8]==0 and q[5]>0 and q[4]==q[3]+1 for q in rejected.values())
        assert all(q[7]==1 for q in first.values()) and all(q[7]==1 for q in paid.values())
    support=facts.get('paidRootSupport');unsupported=facts.get('firstUnsupportedLastWater',[])
    if support is not None:
        assert len(support)==len(paid) and {q[1]for q in support}==set(paid)
        assert all(q[:2]==paid[q[1]][:2] and q[2]==paid[q[1]][9] and q[3]==paid[q[1]][5] and (q[3]>1 or q[4]>0) for q in support)
        assert len({q[1]for q in unsupported})==len(unsupported) and facts['unsupportedLastWaterVisits']>=len(unsupported)
        assert all(len(q)==10 and q[4]==q[3]+1 and q[5]==q[7]==1 and q[8]==q[9]==0 for q in unsupported)
    for sid,q in first.items():
        t,s,m,i,j,w,n,bn,bw=q;assert s==sid and j==i+1 and w>0 and bn>0 and bw==0
    for sid,q in paid.items():
        t,s,m,i,j,w,n,bn,bw,c,pw,pn,after_n,after_w=q
        assert s==sid and j==i+1 and w>0 and bn>0 and bw==after_w==0 and pw==w and pn-n==min(1,14-n)==bn-after_n and first[sid][0]<=t and first[sid][2]==m and c>sid
        if s in initial:assert initial[s][2]==[t,'Germinated'] and F[s][:3]==[c,s,t]
        if s in S:assert S[s][3]==[t,'Germinated'] and G[s][:3]==[c,s,t] and S[s][1]==m
    def count(ids):return {'germs':len(ids),'rooted7':sum(bool(G[k][4]and G[k][4][0])for k in ids),'edible7':sum(bool(G[k][4]and G[k][4][1])for k in ids),'endAlive':sum(G[k][3]is None for k in ids),'detached':sum(bool(G[k][3]and G[k][3][1]=='Detached')for k in ids)}
    windows={}
    for lo,hi in ((1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)):
        a,b=day[lo-1],day[hi];meal=[p-q for p,q in zip(b['typedMeals'],a['typedMeals'])];assert min(meal)>=0
        windows[f'{lo}-{hi}']={'actualMealEventsByType':meal,'miteBirths':b['miteBirths']-a['miteBirths'],'predatorBirths':b['predatorBirths']-a['predatorBirths'],'foliageDaySum':sum(x['foliage']for x in day[lo:hi+1]),'mitesDaySum':sum(x['mites']for x in day[lo:hi+1])}
    res={'parents':len(M),'fullyObserved':sum(x[3]is not None for x in M.values()),'actualDirectSeeds':len(S),'actualLifetimeTicks':sum((x[3][0]if x[3]else day[-1]['tick'])-x[2]for x in M.values()),'allG1':count(set(G)),'actualEligibleDrySeeds':len(first),'actualOwnWaterDryPayments':len(paid),'paidDirectG1':count(set(paid)&G.keys()),'windows':windows}
    if 'realBroadReadyButLastMineralRejectedVisits' in facts:
        res.update(actualRejectedBroadEligibleVisits=rejected_visits,actualRejectedBroadEligibleSeeds=len(rejected))
    if support is not None:
        res.update(actualUnsupportedLastWaterVisits=facts['unsupportedLastWaterVisits'],actualUnsupportedLastWaterSeeds=len(unsupported),actualPaidLastWaterWithShallowSupport=sum(q[3]==1 for q in support))
    return res

if __name__=='__main__':
    if len(sys.argv)>1:
        p,mode,reference=sys.argv[1:4];v=json.loads(Path(p).read_bytes());o=json.loads(Path(reference).read_bytes());print(json.dumps(audit(v,mode,o),indent=2));sys.exit(0)
    # Four exact official standard-stock worlds in R239, no test-only packet activation.
    locks={}
    for p in sorted(Path('sand-r239-evidence-20261224').glob('*-r239-*.zip')):
        if 'summary'in p.name:continue
        with zipfile.ZipFile(p)as z:
            assert z.testzip()is None
            manifest={}
            for row in z.read('evidence.sha256').decode().splitlines():
                h,n=row.split('  ./',1);assert hashlib.sha256(z.read(n)).hexdigest()==h;manifest[n]=h
            assert set(manifest)==set(z.namelist())-{'evidence.sha256'}
            v=json.loads(z.read('base.json'));assert v['r239']['mode']=='base' and not v['r239']['packets']
            result=audit(v);key=v['case']+'-'+v['arm'];locks[key]={'id':int(p.name.split('-',1)[0]),'zipSHA':hashlib.sha256(p.read_bytes()).hexdigest(),'baseSHA':manifest['base.json'],'openingSHA':manifest['opening.json'],'sourceSHA':manifest['source']}
            print(key,result['actualDirectSeeds'],result['allG1'],result['windows']['15-56']['actualMealEventsByType'])
    print(json.dumps(locks,indent=2,sort_keys=True))
