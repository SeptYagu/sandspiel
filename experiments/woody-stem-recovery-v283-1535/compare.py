"""Whole 56d real stock vs separately controlled cold woody-stem intervention."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import json,os,sys,re

P=Path(__file__).parent
HEAD='7e7b5b9734f8a92121634dd1efa356bfc11af60b'
HIST=json.loads((P/'historic-exact.json').read_bytes())
FRESH=json.loads((P/'frozen-fresh.json').read_bytes())
D=9600
T=56*D
ARMS=('stock','stem')
H={(a['season'],a['seed'],a['ageOff']):a for a in HIST['known']}
HEX=re.compile('[0-9a-f]{64}')
SEASONS=['spring','summer','autumn','winter']
TAG='woody-stem-recovery-v283-1535'
ALLOW=[f'.github/workflows/test-{TAG}.yml']+[
    f'experiments/{TAG}/{x}' for x in ('PREREG.md','base-observer.patch','compare.py','fauna-observer.patch','frozen-fresh.json','historic-exact.json','native.rs','rate-only.patch')]


def markers(log,name):
    out=defaultdict(list)
    for s in log:
        if s.startswith('WOOD_RECOVER_'+name+' '):
            d=json.loads(s.split(' ',1)[1])
            assert type(d['ageOff']) is bool
            out[d['seed'],d['ageOff']].append(d)
    return out
def audit(raw,lane,batch,arm):
    d=raw/f'wood-recover-{lane}-{batch}-{arm}'
    archive_members={'meta.txt','scope.txt','run.log','evidence.sha256'}
    assert {p.name for p in d.iterdir()}==archive_members
    verified=set()
    for l in (d/'evidence.sha256').read_text().splitlines():
        dig,n=l.split('  ',1); assert n in archive_members-{'evidence.sha256'} and n not in verified
        assert not (d/n).is_symlink() and sha256((d/n).read_bytes()).hexdigest()==dig;verified.add(n)
    assert verified==archive_members-{'evidence.sha256'}
    assert (d/'scope.txt').read_text().splitlines()==ALLOW
    assert (d/'meta.txt').read_text().splitlines()[:5]==[os.environ['GITHUB_SHA'],HEAD,str(lane),str(batch),arm]
    txt=(d/'run.log').read_text().splitlines()
    assert any(l.startswith('test result: ok. 1 passed; 0 failed;') for l in txt)
    if lane<4:
        season,mixed=lane,False
        seeds=sorted({z['seed'] for z in HIST['known'] if z['season']==season})
    else:
        c=FRESH[lane-4];season,mixed=c['season'],c['mixed'];seeds=sorted(c['seeds'])
    assert batch==0
    expected_n=len(seeds)
    assert txt.count(f'WOOD_RECOVER_WITNESS {lane} {batch} {expected_n}')==1
    os_,ds,rs,cs=[markers(txt,name) for name in ('OPEN','DAILY','END','CLOSED')]
    joined={seed for seed,off in os_}
    assert len(joined)==expected_n and joined<=set(seeds)
    keys={(seed,age) for seed in joined for age in (False,True)}
    assert set(os_)==set(ds)==set(rs)==set(cs)==keys
    result={}
    for seed,age in keys:
        start,=os_[seed,age];end,=cs[seed,age];daily=ds[seed,age];people=rs[seed,age]
        t0=season*10*D
        assert len(daily)==57 and len(people)==4 and end['snapshotSamples']==449
        assert start['start']==t0 and start['horizon']==t0+T==end['ticks']
        assert start['w']==40 and start['h']==25 and start['sharedBed'] is True
        assert [r['sourceId'] for r in people]==start['sourceIds'] and [r['slot'] for r in people]==list(range(4))
        assert len(set(start['sourceIds']))==4 and start['x']==[6,16,26,36]
        assert HEX.fullmatch(start['hash']) and HEX.fullmatch(end['terminalDigest'])
        if lane<4 and arm=='stock':
            h=H[season,seed,age]
            assert (start['hash'],end['terminalDigest'],[r['tree'] for r in people])==(h['openHash'],h['finalHash'],h['endpoints'])
        for day,row in enumerate(daily):
            assert row['ticks']==t0+day*D
            assert (row['water'],row['mineral'])==(start['water'],start['mineral'])
            assert len(row['physicalWater'])==8 and sum(row['physicalWater'])==start['water']
            just=[r['tree'] for r in people if r['tree'] is not None and r['tree']['birth']<=row['ticks']]
            alive=sum(r['endpoint'] is None or r['endpoint'][0]>row['ticks'] for r in just)
            assert row['directTreesBorn']==len(just) and row['directTreesAlive']==alive
            assert row['originalSeedAlive']==sum(r['seedEnd'] is None or r['seedEnd'][0]>row['ticks'] for r in people)
            f=row['foodGuilds']
            assert f['founders']==([16,4,4,1] if mixed else [0,0,0,0])
            for k,count in enumerate(f['founders']):
                assert 0<=f['alive'][k]<=count
                assert 0<=f['observed'][k]<=count*day*D
                assert f['directBirths'][k]>=0
                if day:
                    prev=daily[day-1]['foodGuilds']
                    assert f['alive'][k]<=prev['alive'][k] and f['observed'][k]>=prev['observed'][k]
                    assert f['directBirths'][k]>=prev['directBirths'][k]
            assert len(f['typedActualMeals'])==6 and len(f['grassRootedExposure'])==2
            assert sum(f['typedActualMeals'][:5])==row['realMiteMeals'] and f['typedActualMeals'][5]==row['realPredatorMeals']
            assert 0<=f['grassRootedExposure'][1]<=f['grassRootedExposure'][0]
            if day:assert all(a>=b for a,b in zip(f['typedActualMeals'],daily[day-1]['foodGuilds']['typedActualMeals']))
        for q in people:
            assert 0<=q['paidSaved']<=q['paidOpportunities']
            if arm=='stock':assert q['paidSaved']==0
            assert q['unsupportedSamples']+q['ownRootStemSamples']==q['trackedLiveSamples']
            assert 0<=q['foliarSamples']<=q['trackedLiveSamples']
            a=q['tree']
            if a is None:
                assert not q['trackedLiveSamples'] and q['paidOpportunities']==q['plantPaidPhotos']==0
                assert q['firstRecoveryPhoto'] is None and q['actualRecovery7'] is None
                continue
            assert q['seedEnd']==[a['birth'],'Germinated'] and a['parent']==q['sourceId']
            assert a['registered']==(a['birth']<=t0+14*D)
            assert a['censored']==(a['endpoint'] is None)
            end_tick=t0+T if a['censored'] else a['endpoint'][0]
            assert a['observed']==end_tick-a['birth']
            assert a['observed']>=0 and a['birth']<=end_tick<=t0+T
            if age and not a['censored']:assert a['endpoint'][1]!='Expired'
            at=q['firstRecoveryPhoto']; check=q['actualRecovery7']
            if at is None: assert check is None
            else:
                assert a['birth']<=at<=end_tick and q['plantPaidPhotos']>0
                if at+7*D<=t0+T:
                    assert at+7*D<=check[0]<at+7*D+D//8 and type(check[1]) is bool
                    if check[1]:assert check[0]<end_tick or a['censored']
                else: assert check is None
        result[seed,age]=(start,daily,people,end)
    return result

def metric(w):
    start,days,p,end=w
    enrolled=[q['tree'] for q in p if q['tree'] is not None and q['tree']['registered']]
    return dict(early=len(enrolled),summed=sum(r['observed'] for r in enrolled),
         live56=sum(r['censored'] for r in enrolled),photo=sum(r['plantPaidPhotos'] for r in p),
         rootedRecovery7=sum(r['actualRecovery7'] is not None and r['actualRecovery7'][1] for r in p),
         paidRootedRecovery7=sum(r['paidSaved'] and r['actualRecovery7'] is not None and r['actualRecovery7'][1] for r in p),
         opportunities=sum(r['paidOpportunities'] for r in p),savings=sum(r['paidSaved'] for r in p),
         unsupported=sum(q['unsupportedSamples'] for q in p),
         endpoint=[r['endpoint'] for r in enrolled])

def harms(a,b):
    out=[]
    if a['early']>b['early']:out.append("original woody establishment declined")
    if a['summed'] and b['summed']*10<9*a['summed'] and a['summed']-b['summed']>=D:out.append("woody original time materially down")
    if a['rootedRecovery7']>b['rootedRecovery7']:out.append("rooted true post-cold recovery declined")
    return out

def web_harms(a,b):
    ar,br=a[-1]['foodGuilds'],b[-1]['foodGuilds']
    out=[]
    for i,label in enumerate(('grass','mite','fungus','predator')):
        if ar['observed'][i]-br['observed'][i]>=D and br['observed'][i]*10<9*ar['observed'][i]:
            out.append('original '+label+' observed duration')
        if ar['directBirths'][i]-br['directBirths'][i]>=3 and br['directBirths'][i]*5<4*ar['directBirths'][i]:
            out.append('direct '+label+' offspring')
    # Weekly retain separately both actual grass and all real mite meals;
    # do not replace woody leaf loss with an aggregate proxy. High-energy
    # exposed true rooted grass is a structurally validated field census.
    for d in range(7,57,7):
        for k,name in [(0,'grass actual meals'),(-1,'all actual mite meals')]:
            start,end=a[d-7]['foodGuilds']['typedActualMeals'],a[d]['foodGuilds']['typedActualMeals']
            bst,ben=b[d-7]['foodGuilds']['typedActualMeals'],b[d]['foodGuilds']['typedActualMeals']
            av=sum(end[:5])-sum(start[:5]) if k<0 else end[k]-start[k]
            bv=sum(ben[:5])-sum(bst[:5]) if k<0 else ben[k]-bst[k]
            if av-bv>=4 and bv*4<3*av:out.append(f'week {d//7} {name}')
        u=sum(row['foodGuilds']['grassRootedExposure'][1] for row in a[d-6:d+1])
        v=sum(row['foodGuilds']['grassRootedExposure'][1] for row in b[d-6:d+1])
        if u-v>=10 and v*4<3*u:out.append(f'week {d//7} exposed rooted high-energy grass')
    return out

def main(raw,out):
    assert re.fullmatch('[0-9a-f]{40}',os.environ['GITHUB_SHA'])
    expected={f'wood-recover-{lane}-{b}-{arm}' for lane in range(8) for b in (0,) for arm in ARMS}
    assert {q.name for q in raw.iterdir()}==expected
    results=[]; negatives=[];signals=defaultdict(set)
    for lane in range(8):
        all_arms={arm:{} for arm in ARMS}
        for b in (0,):
            for arm in ARMS:
                res=audit(raw,lane,b,arm)
                assert not (set(res)&set(all_arms[arm]))
                all_arms[arm].update(res)
        a,b=map(all_arms.get,ARMS)
        n=5 if lane<4 else 4
        assert set(a)==set(b) and len(a)==2*n
        for key in sorted(a):
            s,age=key;w,v=a[key],b[key]
            assert w[0]==v[0] and w[1][0]==v[1][0]
            if not age:assert a[s,True][0]['hash']==w[0]['hash']==b[s,True][0]['hash']
            p,q=map(metric,(w,v))
            flags=harms(p,q)
            if w[0]['mixed']:flags.extend(web_harms(w[1],v[1]))
            if flags:negatives.append((lane,s,age,flags))
            actual=(q['rootedRecovery7']>p['rootedRecovery7'] and q['paidRootedRecovery7']>0)
            if actual: signals[lane,age].add(s)
            results.append(dict(lane=lane,seed=s,ageOff=age,shape='mixed' if w[0]['mixed'] else 'grove',
                stock=p,stem=q,flags=flags,attributedFollowup=actual,daysStock=w[1],daysStem=v[1]))
    assert len(results)==72 # 36 independently seeded layouts, two expiry modes.
    passes_positive=all(len(signals[lane,age])>=3 for lane in (4,5) for age in (False,True))
    verdict='QUALIFIED_SCOPED_RECOVERY' if passes_positive and not negatives else 'REAL_VALID_REJECT_NOT_QUALIFIED'
    print(verdict,f'pairs={len(results)}',f'materialFlags={len(negatives)}',f'freshSignals={[(l,e,len(signals[l,e])) for l in (4,5) for e in (False,True)]}')
    out.write_text(json.dumps(dict(status=verdict,exactObserverStock=True,results=results,negatives=negatives),sort_keys=True,indent=2)+'\n')
    return 0 if verdict=='QUALIFIED_SCOPED_RECOVERY' else 3
if __name__=='__main__':sys.exit(main(*map(Path,sys.argv[1:])))
