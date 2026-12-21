"""Direct two-arm young meadow comparison, with one explicitly paid opening community factor."""
from pathlib import Path
from hashlib import sha256
import collections,json,re,sys
p=Path(sys.argv[1]);dest=Path(sys.argv[2])
H=lambda b:sha256(b).hexdigest()
read=lambda f:json.loads(f.read_bytes())
shape=read(p/'young-meadow-geometry'/'geometry.json')
assert shape['classification']=='ACTUAL_OPENING_ONLY_NO_BIOLOGICAL_PASS'
assert len(shape['cases'])==48
labels={(r['size'],r['environment'],r['season']) for r in shape['cases']}
assert labels=={(s,e,w) for s in [300,450] for e in ['grassland','wetland'] for w in ['spring','autumn']}
assert shape['explicitOpeningPlantsNotBirths']
def events(lines,mark):
    return [json.loads(l[len(mark)+1:]) for l in lines if l.startswith(mark+' ')]
def load(i,arm):
    q=p/f'young-meadow-native-{i}-{arm}'
    layout=read(q/'layout/meta.json')
    assert H((q/'layout/cells.bin').read_bytes())==layout['cells']
    assert H((q/'layout/heat.bin').read_bytes())==layout['temperature']
    assert (layout['caseNumber'],layout['arm'])==(i,arm)
    lines=(q/'run.log').read_text().splitlines()
    head,=events(lines,'YOUNG_MEADOW_NATIVE_OPEN')
    tail,=events(lines,'YOUNG_MEADOW_NATIVE_CLOSED')
    fates,=events(lines,'YOUNG_MEADOW_NATIVE_FATES')
    rows=events(lines,'YOUNG_MEADOW_NATIVE_DAY')
    assert head['meta']==layout and layout['identicalWaterTerrain']
    assert len(rows)==43 and [r['day'] for r in rows]==list(range(43))
    assert head['start']==layout['start'] and tail['end']==rows[-1]['time']==layout['start']+42*9600
    assert head['fundedSeeds']==list(range(layout['stock']['grass']))
    assert all(re.fullmatch('[a-f0-9]{64}',v) for v in [head['initialState'],tail['finalState']])
    budget=[layout['stock']['water'],layout['stock']['mineral']]
    assert all(r['caseNumber']==i and r['arm']==arm and r['time']==layout['start']+r['day']*9600 and r['budget']==budget and sum(r['waterPhases'])==budget[0] for r in rows)
    assert all(r['waterPhases'][0]>=r['liquidInOriginalPondColumns'] for r in rows)
    assert rows[0]['liquidInOriginalPondColumns']==layout['stock']['liquid'] and rows[0]['totalTrueGrassSeeds']==0
    assert all(all(next_>=previous for previous,next_ in zip(b['meals'],a['meals'])) for b,a in zip(rows,rows[1:]))
    all_fates=fates['openingPlants']
    assert len(all_fates)==len({r['id'] for r in all_fates})==len({r['openingOrigin'] for r in all_fates})==rows[-1]['openingGrassEstablished']
    assert all(r['openingOrigin'] in head['fundedSeeds'] and r['born']>=layout['start'] for r in all_fates)
    assert sum(r['assignedYoung'] for r in all_fates)==layout['stock']['young']
    assert len(all_fates)-layout['stock']['young']==rows[-1]['openingGrassGerminated']
    cutoff=layout['start']+35*9600
    # Count real parents rooted through a +7 observed checkpoint, not tissue pixels or standing seed.
    planted=[r for r in all_fates if r['born']<=cutoff]
    early,status={},collections.Counter()
    average_window_duration = [min(cutoff,(r['finish'] or [cutoff])[0])-r['born'] for r in planted]
    for r in planted:
        if not r['finish'] or r['finish'][0]>cutoff:status['RightCensoredAtDay35']+=1
        else:status[str(r['finish'][1])]+=1
    def week(l,r):
        days=rows[l+1:r+1]
        meal=[b-a for a,b in zip(rows[l]['meals'],rows[r]['meals'])]
        return dict(days=[l+1,r],
            foliage=sum(s['rootedFood'][0] for s in days),
            highEnergyFoliage=sum(s['rootedFood'][1] for s in days),
            bites=meal,
            totalMiteBites=sum(meal[:5]),
            fungalDays=sum(s['liveGuild'][2]>0 for s in days),
            waterShallow=sum(s['waterPhases'][4] for s in days),
            airPeak=max(s['waterPhases'][2]+s['waterPhases'][3] for s in days),
            oldPondLiquidSum=sum(s['liquidInOriginalPondColumns'] for s in days),
            oldPondSubstantialDays=sum(s['liquidInOriginalPondColumns']>=10 for s in days))
    return dict(layout=layout,start=head['initialState'],end=tail['finalState'],
        days35=dict(actualSeeds=rows[35]['totalTrueGrassSeeds'],plantedDaughterSeeds=rows[35]['actualOpeningGrassDaughterSeeds'],
                    originalGerminated=rows[35]['openingGrassGerminated'],openingEstablished=rows[35]['openingGrassEstablished'],
                    beginningYoung=layout['stock']['young'],openingAliveEdible7=rows[35]['age7OpeningEdibleGrass'],
                    actualG2Edible7=rows[35]['trueGrassG2Age7'],sumOriginalGerminatedLifeTicks=sum(average_window_duration),
                    originalGerminatedEndpoints=dict(status)),
        followup=dict(actualKnownG2Edible7=rows[-1]['trueGrassG2Age7']),
        weekly=[week(i*7,(i+1)*7) for i in range(5)])
def compare(a,b):
    out=[]
    a35=a['days35'];b35=b['days35']
    def floor(k,x,y,n,pct):
        if x>=n and y*100<x*pct:out.append(k)
    def drop(k,x,y,n,absolute):
        if x>=n and x-y>=absolute:out.append(k)
    floor('actual_seed_decline',a35['actualSeeds'],b35['actualSeeds'],20,95)
    floor('original_derived_seed_decline',a35['plantedDaughterSeeds'],b35['plantedDaughterSeeds'],20,95)
    drop('opening_establishment_decline',a35['openingEstablished'],b35['openingEstablished'],5,4)
    drop('opening_edible_day7_decline',a35['openingAliveEdible7'],b35['openingAliveEdible7'],3,3)
    drop('true_g2_edible_day7_decline',a['followup']['actualKnownG2Edible7'],b['followup']['actualKnownG2Edible7'],3,3)
    for i,(a0,b0) in enumerate(zip(a['weekly'],b['weekly']),start=1):
        name=f'week_{i}'
        floor(name+'_real_foliage',a0['foliage'],b0['foliage'],12,75)
        floor(name+'_mite_meals',a0['totalMiteBites'],b0['totalMiteBites'],20,67)
        for k,key in enumerate(('grass','seed','tree_leaves','tree_seeds','fungus','predator_mite')):
            floor(name+'_actual_'+key+'_meals',a0['bites'][k],b0['bites'][k],20,72)
        if a0['fungalDays']>=4 and not b0['fungalDays']:out.append(name+'_fungal_disappearance')
        if i>=3:floor(name+'_shallow_water',a0['waterShallow'],b0['waterShallow'],50,85)
        x,y=a0['airPeak'],b0['airPeak']
        if i>=3 and y-x>=35 and y>max(2*x,60):out.append(name+'_excess_air_water')
        floor(name+'_old_pond_actual_liquid',a0['oldPondLiquidSum'],b0['oldPondLiquidSum'],50,85)
    for name,span in [('early',slice(0,2)),('late',slice(2,5))]:
        for key,m,pct in [('foliage',12,90),('totalMiteBites',30,85)]:
            floor(name+'_'+key,sum(x[key] for x in a['weekly'][span]),sum(x[key] for x in b['weekly'][span]),m,pct)
        a0=sum(x['oldPondSubstantialDays'] for x in a['weekly'][span])
        b0=sum(x['oldPondSubstantialDays'] for x in b['weekly'][span])
        drop(name+'_loss_of_actual_pond_days',a0,b0,7,2)
    return out
rows=[];gains={300:0,450:0}
for i in range(4):
    a,b=load(i,'stock'),load(i,'young')
    p0,p1=a['layout'],b['layout']
    for k in ['caseNumber','size','seed','environment','season','start','rngSeed','temperature','paidPatch','selectedCount','eligibleCount','lakeColumns','prototypeId']:
        assert p0[k]==p1[k],k
    assert p0['cells']!=p1['cells'] and a['start']!=b['start']
    assert [(s['x'],s['y']) for s in p0['list']]==[(s['x'],s['y']) for s in p1['list']]
    c0,c1=p0['stock'],p1['stock']
    for k in ['grass','tree','water','mineral','liquid']:
        assert c0[k]==c1[k],k
    assert c0['young']==0 and c0['seed']==c0['grass']
    assert c1['young']==p0['selectedCount'] and c1['seed']+c1['young']==c1['grass']
    assert all((v['bedBefore'][1]-v['bedAfter'][1],v['bedBefore'][2]-v['bedAfter'][2])==(1,1) for v in p0['paidPatch'])
    gain=b['days35']['openingAliveEdible7']-a['days35']['openingAliveEdible7']
    gains[p0['size']]=max(gains[p0['size']],gain)
    h=compare(a,b)
    meaningful=(b['days35']['openingAliveEdible7']>0 and sum(x['foliage'] for x in b['weekly'][2:])>0 and
                b['followup']['actualKnownG2Edible7']>=a['followup']['actualKnownG2Edible7'])
    rows.append(dict(case=i,stock=a,young=b,materialRegression=h,observedEdibleGain=gain,meaningful=meaningful))
if any(r['materialRegression'] for r in rows):label='VALID_YOUNG_MEADOW_MATERIAL_REGRESSION'
elif any(gains[size]<2 for size in [300,450]) or not all(r['meaningful'] for r in rows):label='VALID_YOUNG_MEADOW_NO_DURABLE_REPLICATED_GAIN'
else:label='QUALIFIED_ONLY_AS_OPTIONAL_YOUNG_COMMUNITY_NATIVE_PILOT'
summary=dict(classification=label,paired=rows,nativeMeaning='intentional young opening community only; not a seed reproduction rule or ecology improvement',
    geometryTrials=len(shape['cases']),positiveEdibleByBothSizes=gains,publication=False)
dest.write_text(json.dumps(summary,indent=2,sort_keys=True)+'\\n')
for r in rows:
    a,b=r['stock'],r['young']; print(r['case'],a['layout']['size'],a['days35']['actualSeeds'],'->',b['days35']['actualSeeds'],
        'established edible gain',r['observedEdibleGain'],'actual known G2',a['followup']['actualKnownG2Edible7'],'->',b['followup']['actualKnownG2Edible7'],
        'harms',','.join(r['materialRegression']) or 'none')
print(label)
sys.exit(0 if label.startswith('QUALIFIED_') else 3)
