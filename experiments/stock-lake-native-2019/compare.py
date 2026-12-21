from hashlib import sha256
from pathlib import Path
import json,sys
p=Path(sys.argv[1]);source_out=Path(sys.argv[2]);prior=json.loads(Path(sys.argv[3]).read_bytes())
h=lambda b:sha256(b).hexdigest()
r=prior['priorCandidateNative'];assert (r['run'],r['source'])==(50882168971,'2d0c576c62c917c77ab7ed541c83a7e30c4ddcb2')
geo=prior['priorGeometry'];assert geo['run']==50889687294
positions=['shallows','lake']
def kind(lines,name):
    mark='LAKE_STOCK_NATIVE_'+name+' '
    return [json.loads(x[len(mark):]) for x in lines if x.startswith(mark)]
def case(arm,opening):
    d=p/f'stock-lake-native-{arm}'
    m=json.loads((d/'layout/meta.json').read_bytes())
    assert (m['arm'],m['seed'],m['size'],m['start'],m['season'])==(arm,opening['seed'],450,0,'spring')
    assert h((d/'layout/cells.bin').read_bytes())==m['cells']==opening['cells']
    assert h((d/'layout/heat.bin').read_bytes())==m['temperature']==opening['heat']
    assert m['rngSeed']==opening['terrain']['simulationSeed']
    budget=[m['stock']['water'],m['stock']['mineral']]
    lines=(d/'run.log').read_text().splitlines()
    o,=kind(lines,'OPEN');c,=kind(lines,'CLOSED');f,=kind(lines,'FATES');rows=kind(lines,'DAY')
    assert o['meta']==m and o['nativeBudget']==budget and o['fundedSeeds']==list(range(m['stock']['grass']))
    assert [v['day'] for v in rows]==list(range(43)) and c['end']==42*9600
    assert rows[0]['physicalBasin']==[opening['dominantComponent'],opening['ledger']['liquid'],1]
    assert all(row['time']==row['day']*9600 and row['budget']==budget and row['arm']==arm for row in rows)
    assert all(0<=r0['physicalBasin'][0]<=r0['physicalBasin'][1]<=r0['waterPhases'][0] and sum(r0['waterPhases'])==budget[0] for r0 in rows)
    assert all(a<=b for u,v in zip(rows,rows[1:]) for a,b in zip(u['meals'],v['meals']))
    assert len({e['id'] for e in f['openingPlants']})==len({e['openingSeed'] for e in f['openingPlants']})==len(f['openingPlants'])
    assert all(e['openingSeed'] in o['fundedSeeds'] for e in f['openingPlants'])
    assert len(f['openingPlants'])==rows[-1]['openingGrassGerminated']
    if arm=='lake':
        # Actual precursor archive was a true stock witness on this exact map.
        # Comparing unchanged native facts is not a claim about other lakes.
        old=r['state']
        assert o['initialState']==old['OPEN'][0]['initialState']
        assert c['finalState']==old['CLOSED'][0]['finalState']
        assert f==old['FATES'][0]
        for new,known in zip(rows,old['DAY']):
            for name in new.keys()-{'physicalBasin','arm'}:
                assert new[name]==known[name],(name,new['day'],new[name],known[name])
    stock_largest=rows[0]['physicalBasin'][0]
    floor=(stock_largest+3)//4
    late=rows[15:36];tip=rows[35]
    return dict(arm=arm,budget=budget,opening=opening,physicalBasin=m['frozenBasin'],
                minimumRemainingConnectedCells=floor,firstTwoWeeksMin=min(z['physicalBasin'][0] for z in rows[1:15]),
                firstTwoWeeksCount=sum(z['physicalBasin'][0]>=floor for z in rows[1:15]),
                remainderDaysCount=sum(z['physicalBasin'][0]>=floor for z in late),day35Connected=tip['physicalBasin'][0],
                day35SeedDirect=tip['actualOpeningGrassDaughterSeeds'],day35AllNewSeeds=tip['totalTrueGrassSeeds'],
                day35AllGrassGerminated=tip['openingGrassGerminated'],confirmedEdibleLaterG2=rows[42]['trueGrassG2Age7'],
                laterEdibleFoliageDays=sum(z['rootedFood'][1]>0 for z in rows[15:36]),
                actualLateMealByType=[x-y for x,y in zip(tip['meals'],rows[14]['meals'])],
                fungiObservedDays=sum(z['liveGuild'][2]>0 for z in rows[1:36]),
                lateWeeklyWindows=[[sum(s['rootedFood'][0] for s in rows[start+1:start+8]),
                  sum(s['rootedFood'][1] for s in rows[start+1:start+8]),
                  [x-y for x,y in zip(rows[start+7]['meals'],rows[start]['meals'])]] for start in (14,21,28)],
                dailyConnected=[z['physicalBasin'] for z in rows],day35WaterPhases=tip['waterPhases'],
                earlierNatureReplayExact=arm=='lake')
data=[case('shallows',geo['witness']['old']),case('lake',geo['witness']['proposed'])]
b=data[1]
guard=dict(earlyConnected=b['firstTwoWeeksCount']==14,continuingConnected=b['remainderDaysCount']>=18 and b['day35Connected']>=b['minimumRemainingConnectedCells'],
           realProducer=b['day35SeedDirect']>0 and b['confirmedEdibleLaterG2']>=2 and b['laterEdibleFoliageDays']>=12,
           realFood=b['actualLateMealByType'][0]>0 and b['fungiObservedDays']>0)
qualified=all(guard.values())
out=dict(classification="NATIVE_OPTIONAL_STOCK_LAKE_RECIPE_QUALIFIED" if qualified else "VALID_STOCK_LAKE_HABITAT_GATE_NOT_MET",
         cases=data,gates=guard,publication=False,referenceGeometry=geo['run'],referenceCandidateNative=r['run'],
         note="These are different stock v1 recipes with their real default evolution seeds, not proof of an effect of a new terrain or wildlife algorithm.")
source_out.write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
print("STOCK_LAKE_NATIVE_VERDICT",out['classification'],json.dumps(guard,sort_keys=True))
for d in data:
    print(d['arm'],d['firstTwoWeeksMin'],d['firstTwoWeeksCount'],d['remainderDaysCount'],d['day35Connected'],
          d['day35SeedDirect'],d['confirmedEdibleLaterG2'],d['actualLateMealByType'])
sys.exit(0 if qualified else 3)
