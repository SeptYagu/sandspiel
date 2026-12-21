"""Prospective optional natural lake chooser, no broad ecology or release claim."""
from pathlib import Path
from hashlib import sha256
import json,re,sys
raw=Path(sys.argv[1]);out=Path(sys.argv[2]);prep=raw/'random-lake-prospective-evidence'
def read(d):
    verified={}
    for line in (d/'evidence.sha256').read_text().splitlines():
        h,n=re.fullmatch(r'([0-9a-f]{64})  ([\w.\-]+)',line).groups()
        assert n not in verified and sha256((d/n).read_bytes()).hexdigest()==h
        verified[n]=h
    assert set(verified)=={p.name for p in d.iterdir() if p.is_file()}-{'evidence.sha256'}
    return verified
read(prep)
selection=json.loads((prep/'selection.json').read_text())
assert selection['label']=='PROSPECTIVE_RESCUES_PINNED_FOR_NATIVE' and selection['nkeys']==32
picked=[(s['n'],v)for s in selection['sizes'] for v in s['chosen']]
assert [k['key'] for _,k in picked]==['300-1','300-2','450-1','450-2']
assert {p.name for p in raw.iterdir()}=={'random-lake-prospective-evidence'}|{f"random-lake-native-{v['key']}-{arm}" for _,v in picked for arm in ('baseline','selected')}
def mark(s,k):
    p=k+' '
    return [json.loads(l.split(p,1)[1]) for l in s.splitlines() if re.fullmatch(r'(?:test [\w:]+ \.\.\. )?'+p+r'\{.*\}',l)]
def arm(n,v,a):
    d=raw/f"random-lake-native-{v['key']}-{a}"
    read(d)
    origin=(d/'parent.txt').read_text().splitlines()
    assert origin==[(prep/'parent.txt').read_text().splitlines()[0],'a3104a287d2fbb19a3cfc22de6814cbf7bfdd4a0',v['key'],a]
    log=(d/'native.log').read_text()
    assert 'test result: ok. 1 passed; 0 failed' in log
    setup,=mark(log,'LAKE_STOCK_NATIVE_OPEN');close,=mark(log,'LAKE_STOCK_NATIVE_CLOSED')
    days=mark(log,'LAKE_STOCK_NATIVE_DAY')
    assert len(days)==43 and close['end']==42*9600
    old=v['old'] if a=='baseline' else v['selected'];m=setup['meta']
    assert old['accepted']==(a=='selected') and v['attempt']>0
    assert (m['size'],m['seed'],m['parentInput'],m['derivedAttempt'],m['rngSeed'],m['arm'],m['start'])==(n,old['seed'],v['base'],v['attempt'],v['evolution'],a,0)
    assert m['outputRecipe']=={**old['recipe'],'simulationSeed':v['evolution']}
    assert (m['cells'],m['temperature'])==(old['cells'],old['heat'])
    assert all(z['caseNumber']==v['key'] and z['arm']==a and
       (z['day'],z['time'])==(i,i*9600) and z['budget']==setup['nativeBudget'] and
       sum(z['waterPhases'])==z['budget'][0] and z['physicalBasin'][1]>=z['physicalBasin'][0]>=0 for i,z in enumerate(days))
    opening=days[0]['physicalBasin']
    assert (opening[0],opening[1],opening[3])==(old['dims']['dominant'],old['dims']['water'],old['dims']['maxDepth'])
    depth=[v['physicalBasin'][3] for v in days]
    def basin(v):
        area,_,_,depth=v
        return area*2>=opening[0] and area>=n*n//300 and depth*1000>=40*n
    kept14=sum(basin(x['physicalBasin']) for x in days[:15])
    kept35=sum(basin(x['physicalBasin']) for x in days[:36])
    wk_food=[sum(days[i]['rootedFood'][1] for i in range(lo+1,hi+1))for lo,hi in [(7,14),(14,21),(21,28),(28,35)]]
    wk_meals=[[j-i for i,j in zip(days[lo]['meals'],days[hi]['meals'])]for lo,hi in [(7,14),(14,21),(21,28),(28,35)]]
    return dict(n=n,case=v['key'],arm=a,start=m['stock'],depth=depth,area=[v['physicalBasin'][0] for v in days],
       survived14=kept14,survived35=kept35,realWaterDay35=basin(days[35]['physicalBasin']),
       directOpeningDaughters=days[35]['actualOpeningGrassDaughterSeeds'],allRealGrassSeeds=days[35]['totalTrueGrassSeeds'],
       trueAge7G2=days[42]['trueGrassG2Age7'],trueAge7G1=days[42]['age7OpeningEdibleGrass'],
       typedWeekly=wk_meals,lateFood=wk_food,lateFungus=sum(x['liveGuild'][2]>0 for x in days[15:36]),
       totalDay20Mites=days[20]['liveGuild'][3],totalDay35Mites=days[35]['liveGuild'][3],
       source=m['outputRecipe'],finalHash=close['finalState'])
rows=[]
for n,v in picked:
 s=arm(n,v,'baseline');a=arm(n,v,'selected')
 errors=[]
 if a['survived14']!=15 or a['survived35']<30 or not a['realWaterDay35']:errors.append('actual_late_lake_persistence')
 distinct=sum(a['depth'][i]>=s['depth'][i]+3 for i in range(1,15))
 if distinct<10:errors.append('no_material_sustained_geometry_gain')
 if a['trueAge7G2']<1:errors.append('no_actual_independent_edible_grass_descendant')
 if s['trueAge7G2']>=3 and a['trueAge7G2']+2<s['trueAge7G2']:errors.append('durable_real_descendants')
 if s['directOpeningDaughters']>=20 and a['directOpeningDaughters']*100<s['directOpeningDaughters']*85:
    errors.append('direct_family_seed_regression')
 for i,(l,r) in enumerate(zip(s['lateFood'][1:],a['lateFood'][1:]),3):
    if l>=14 and r*100<l*75:errors.append(f'week{i}_edible_producer')
 for i,(l,r) in enumerate(zip(s['typedWeekly'][1:],a['typedWeekly'][1:]),3):
    if sum(l[:5])>=20 and sum(r[:5])*100<sum(l[:5])*70:errors.append(f'week{i}_actual_mite_food')
    if l[0]>=15 and r[0]*100<l[0]*70:errors.append(f'week{i}_actual_grass_bites')
 if s['lateFungus']>=4 and a['lateFungus']==0:errors.append('fungal_late_presence_disappears')
 if s['totalDay35Mites']>=8 and a['totalDay35Mites']*2<s['totalDay35Mites']:errors.append('late_mite_activity_lost')
 rows.append(dict(n=n,case=v['key'],distinctRealDepthDays1to14=distinct,issue=errors,original=s,selected=a))
out.mkdir(parents=True,exist_ok=True)
label='VALID_PROSPECTIVE_LAKE_BEHAVIOR_REVIEW' if all(not x['issue'] for x in rows) else 'VALID_PROSPECTIVE_LAKE_GATE_NOT_MET'
value={'label':label,'pairs':rows,'doesNotAuthorizeRelease':True,'notGlobalEcologyClaim':True}
(out/'summary.json').write_text(json.dumps(value,indent=2,sort_keys=True)+'\n')
print(json.dumps(value,sort_keys=True,indent=2))
sys.exit(0 if label=='VALID_PROSPECTIVE_LAKE_BEHAVIOR_REVIEW' else 3)
