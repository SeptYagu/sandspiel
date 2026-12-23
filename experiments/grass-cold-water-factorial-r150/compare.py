from pathlib import Path
from hashlib import sha256
from statistics import mean
import json,os,sys
D=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600;CUT=42;END=49
PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LOCK="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
CASES=("g300-s","w300-u","g450-a","w450-w","f0-g-s","f0-w-u","f0-g-a","f0-w-w","f0-v-w")
ARMS=("stock","water-only","cold-only","both")
SEASON={"s":0,"u":10,"a":20,"w":30}
TYPES=("leaf","grass_seed","fungus","tree_leaf","tree_seed","predator_mite")
h=lambda b:sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def check(d):
    m={}
    for l in (d/'evidence.sha256').read_text().splitlines():
        v,p=l.split('  ',1);q=d/p
        assert q.resolve().is_relative_to(d.resolve()) and not q.is_symlink() and '..' not in Path(p).parts
        assert q not in m and h(q.read_bytes())==v
        m[q]=v
    assert set(m)=={q for q in d.rglob('*') if q.is_file() and q.name!='evidence.sha256'}
    c,t,p=(d/'source').read_text().splitlines()
    assert c==os.environ['GITHUB_SHA'] and p==PARENT and len(t)==40
    assert h((d/'Cargo.lock').read_bytes())==LOCK
    assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
    return (c,t,p),h((d/'evidence.sha256').read_bytes())

def package(d,c,a):
    q=read(d/'field.json');m=q['m'];f0=c.startswith('f0-')
    assert q['label']==c==m['label'] and q['arm']==a and q['f0'] is f0 and q['normalAges'] is True
    if not f0:
        assert m==read(d/'opening.json') and m['n']==int(c[1:4]) and m['Seed']>0
    elif not m['controlled'] or m['n']!=301 or m['height']!=17:
        raise AssertionError('invalid founder environment')
    start=q['start'];assert start==SEASON[c[-1]]*T==m['openingTick']
    arr=q['days'];assert len(arr)==END+1
    direct={}; parent_ids=set();roster=q['roster'];assert len(set(roster))==len(roster)
    assert len(roster)==(100 if f0 else m['Seed'])
    assert set(q['originalSameRootEdible12'])<=set(q['originalRooted4'])
    assert len(set(q['originalRooted4']))==len(q['originalRooted4'])
    assert len(set(q['originalSameRootEdible12']))==len(q['originalSameRootEdible12'])
    life=[]; early=0
    for parent,death,why,births in q['trueParents']:
        assert parent in roster and parent not in parent_ids and start<=death<=start+CUT*T
        assert isinstance(why,str);parent_ids.add(parent);life.append(death-start);early+=death-start<=3*T
        for j,t in births:
            assert j not in direct and j>parent and start<=t<=death
            direct[j]=(parent,t)
    assert (parent_ids==set(roster)) if f0 else not parent_ids
    natural_direct={}
    for sid,grass,seed,t,born in q['trueNaturalDirect']:
        assert not f0 and sid>grass>seed and seed in roster and sid not in natural_direct
        assert start<born<=t<=start+CUT*T
        natural_direct[sid]=(grass,t)
    ids=set();n=0
    for kid,seed,birth,tick,edible,parent,paid in q['durable']:
        assert kid>seed>parent and kid not in ids and type(edible) is bool
        assert start<=paid<=birth<=start+CUT*T and 7*T<=tick-birth<8*T
        assert tick<=start+END*T and (tick-start)%T==0
        assert (parent,paid)==(direct if f0 else natural_direct)[seed]
        ids.add(kid);n+=edible
    for i,v in enumerate(arr):
        assert v['day']==i and v['tick']==start+i*T and len(v['state'])==64
        assert v['budget']==[m['W'],m['N']]
        assert sum(v['water'])==m['W'] and len(v['water'])==8
        assert sum(v['mineral'])==m['N'] and len(v['mineral'])==9
        assert v['realArrivalsNotOffspring'][:2]==[start,start+i*T]
        assert len(v['actualMeals'])==len(TYPES)
        if i:
            assert all(x>=y for x,y in zip(v['actualMeals'],arr[i-1]['actualMeals']))
        else:
            assert v['actualMeals']==[0]*len(TYPES)
    assert len(direct if f0 else natural_direct)==arr[CUT]['seed']
    evidence=q['coldDebitsByLivingOwner']; orig=0; initial_seed_grass=0; descendants=0; total=0; seasons=[0]*4
    for k,(born,parent,origin,deltas) in evidence.items():
        owner=int(k)
        assert start<=born<=start+END*T and origin in range(4) and len(deltas)==4 and min(deltas)>=0 and sum(deltas)>0
        if origin==0:
            assert f0 and owner in roster and born==start and parent is None
            orig+=1
        if origin==1:
            assert not f0 and parent in roster and owner>parent
            initial_seed_grass+=1
        if origin==2: assert parent is not None and owner>parent
        descendants+=origin==2
        total+=sum(deltas)
        seasons=[x+y for x,y in zip(seasons,deltas)]
    first=q['firstRealCostSlot']
    assert (first is None)==(total==0)
    if first is not None:
        t,id,site,temp,e,w,soil,on=first
        assert str(id) in evidence and 0<=site<m['n']*(m['height'] if f0 else m['n'])
        assert start<t<=start+END*T and t%8==0 and (t//8)%32==0 and (t//8)%300>=32
        assert -12<=temp<3 and min(e,w,soil)>0 and on is (a in ('cold-only','both'))
        assert evidence[str(id)][0]<=t<evidence[str(id)][0]+4800
    root_attempt=q['rootLastWaterQualifyingAttempts'];held=q['rootLastWaterHeldAttempts'];sites=q['distinctActualEligibleDonorSites']
    actors=q['distinctActualEligibleRootOwners'];wins=q['samePhaseHeldAndActuallyPaidOrdinarySeed']
    enabled=a in ('water-only','both')
    assert held==(root_attempt if enabled else 0)
    assert max(len(set(sites)),len(set(actors)))<=root_attempt and len(set(sites))==len(sites) and len(set(actors))==len(actors)
    assert (q['rootLastWaterFirst'] is None)==(root_attempt==0)
    if q['rootLastWaterFirst'] is not None:
        who,pos,donor,w,soil,t,active=q['rootLastWaterFirst']
        assert who in actors and donor in sites and w>=2 and soil==1 and 3<=t<=42 and active is enabled
    if not enabled:assert not wins
    for rawid,(tick,donor,w,n) in wins.items():
        assert int(rawid)>=0 and start<tick<=start+END*T and tick%8==0 and donor in sites and w==n==1
    true_paid_families=set(map(int,wins)).intersection(direct if f0 else natural_direct)
    true_held_edible=sum(1 for _,seed,_,_,food,_,_ in q['durable'] if food and str(seed) in wins)
    weeks=[]
    for i in range(1,7):
        weeks.append({k:arr[i*7]['actualMeals'][j]-arr[(i-1)*7]['actualMeals'][j] for j,k in enumerate(TYPES)})
    late=sum(weeks[i][k] for i in range(3,6) for k in TYPES[:3])
    outcome=dict(world=m,origLifeRoundTicks=round(mean(life)) if life else None,extraEarlyIndicator=early,
        realF0Seed=len(direct) if f0 else None,actualSeedCut=arr[CUT]['seed'],rootsAt7=len(ids),edibleRootsAt7=n,
        initialRootedD4=len(q['originalRooted4']),sameOriginalRootAndEdibleD12=len(q['originalSameRootEdible12']),
        foliage=sum(v['foliage'] for v in arr[15:43]),fungi=sum(v['fungi'] for v in arr[15:43]),
        mites=sum(v['mites'] for v in arr[15:43]),lateMineral=sum(v['mineral'][0] for v in arr[15:43]),
        lateWater=sum(v['water'][4] for v in arr[15:43]),lateLiquid=sum(v['water'][0] for v in arr[15:43]),
        lateWarmWetFertileSurface=sum(v['physicallyWarmWetFertileSurface'] for v in arr[15:43]),
        realMiteOffspring=arr[CUT]['miteOffspring'],realFungusOffspring=arr[CUT]['fungalOffspring'],
        weeklyMeals=weeks,lateMeal=late,arrivalsSeparately=arr[CUT]['realArrivalsNotOffspring'][2:],
        firstRealCostSlot=first,nativeDueColdDebits=total,distinctPhysicallyExposed=len(evidence),exposedTrueOriginal=orig,
        exposedOpeningSeedFamily=initial_seed_grass,exposedDirectChild=descendants,actualCostSlotsBySeason=seasons,
        actualWaterQualifiedAttempts=root_attempt,actualWaterHeldAttempts=held,uniqueWaterDonors=len(sites),uniqueWaterActors=len(actors),
        actualSamePhaseSeedPayments=len(wins),actualTrackedFamilyPayments=len(true_paid_families),
        actualHeldFamilyEdibleAge7=true_held_edible,
        initialRng=q['caseRngStart'],initial=arr[0]['state'],last=arr[-1]['state'])
    return q,outcome

def ok(a,b):
    return a>=b-1 or a*5>=b*4

guard=D/'r150-prior-guards'
ins,proof=check(guard)
assert h((guard/'cold.json').read_bytes())=='4669607ba8737760f7a4b44e9f38d644d62dba385d8ee0fc1af566a0c0f671b6'
assert h((guard/'cold-summary.json').read_bytes())=='111bbc34fdfda4e7a83a6488eec2c7466dcbaed46865c631823bdc2bb1460f25'
assert h((guard/'water.json').read_bytes())=='8113bc140d03779dbaffb0ea5f6f96e574043ab5b0dc51a89e4d9169bc74b49a'
assert h((guard/'water-summary.json').read_bytes())=='601337806ddd58994851b40f62e75975f700c986e554f1c59235226273bf06d8'
assert {p.name for p in D.iterdir()}=={'r150-prior-guards'}|{f'r150-case-{c}-{a}' for c in CASES for a in ARMS}

def regress(base,new,f0):
    fail=[]
    if new['edibleRootsAt7']<base['edibleRootsAt7']:fail+=['edibleRootsAt7']
    metric=['rootsAt7','initialRootedD4','sameOriginalRootAndEdibleD12','actualSeedCut','foliage','fungi','mites',
        'lateMineral','lateWater','lateLiquid','lateWarmWetFertileSurface','realMiteOffspring','realFungusOffspring']
    if f0:
        metric+=['origLifeRoundTicks','realF0Seed']
        if new['extraEarlyIndicator']-base['extraEarlyIndicator']>=5:fail+=['earlyF0']
    fail.extend(k for k in metric if not ok(new[k],base[k]))
    for i,(x,y) in enumerate(zip(base['weeklyMeals'],new['weeklyMeals']),1):
        fail.extend(f'week{i}:{t}' for t in TYPES if not ok(y[t],x[t]))
    return fail

results=[]
for c in CASES:
    samples={};outcomes={};receipts={}
    for a in ARMS:
        d=D/f'r150-case-{c}-{a}'
        ref,manifest=check(d);assert ref==ins
        samples[a],outcomes[a]=package(d,c,a);receipts[a]=manifest
    base=outcomes['stock']; c0=outcomes['cold-only']; w0=outcomes['water-only']; wc=outcomes['both']
    for ar,n in outcomes.items():
        assert base['world']==n['world'] and base['initial']==n['initial'] and base['initialRng']==n['initialRng']
        if not n['actualWaterHeldAttempts'] and (ar not in ('cold-only','both') or n['nativeDueColdDebits']==0):
            assert samples[ar]['days']==samples['stock']['days']
    f0=c.startswith('f0-')
    harms={a:regress(base,outcomes[a],f0) for a in ARMS if a!='stock'}
    true_field_gains={}
    if not f0:
        for ar,alt in (('water-only',w0),('both',wc)):
            true_field_gains[ar]=(alt['actualHeldFamilyEdibleAge7']>=1 and
                alt['edibleRootsAt7']>=base['edibleRootsAt7']+2 and alt['lateMeal']>=base['lateMeal']+5)
    preserved=[]
    if c in ('f0-w-w','f0-v-w'):
        if wc['actualSamePhaseSeedPayments']<2:preserved.append('no_actual_paid_seed_local_exposure')
        if wc['realF0Seed']<base['realF0Seed']+10 or not ok(wc['realF0Seed'],c0['realF0Seed']):
            preserved.append('did_not_keep_true_founder_seeds')
        if wc['edibleRootsAt7']< max(c0['edibleRootsAt7'],base['edibleRootsAt7']+2):
            preserved.append('did_not_keep_true_week_age_food')
        if not ok(wc['origLifeRoundTicks'],c0['origLifeRoundTicks']):
            preserved.append('did_not_keep_original_survival')
        if wc['lateWater']<=c0['lateWater'] or wc['lateWarmWetFertileSurface']<=c0['lateWarmWetFertileSurface']:
            preserved.append('did_not_restore_both_occupied_resource_endpoints')
    results.append(dict(case=c,measure=outcomes,rawManifest=receipts,failure=harms,
        trueFieldGains=true_field_gains,keepWinterColdBenefit=preserved,
        absoluteGrass1000={a:q['realF0Seed']>=1000 for a,q in outcomes.items()} if f0 else None))
sizes=lambda key:{r['measure']['stock']['world']['n'] for r in results if r['trueFieldGains'].get(key,False)}
water_gate=all(not r['failure']['water-only'] for r in results) and sizes('water-only')=={300,450}
joint_gate=all(not r['failure']['both'] and not r['keepWinterColdBenefit'] for r in results) and sizes('both')=={300,450}
summary=dict(status='R150_ELIGIBLE_FOR_INDEPENDENT_HOLDOUT_ONLY' if water_gate or joint_gate else 'R150_REJECT_NO_RELEASE',
    nativeSource=ins,guard=proof,genuinePositiveOrdinarySizes={a:sorted(sizes(a)) for a in ('water-only','both')},
    waterOnlyQualified=water_gate,coldAndWaterQualified=joint_gate,cases=results)
O.write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print(summary['status']);sys.exit(0 if water_gate or joint_gate else 2)
