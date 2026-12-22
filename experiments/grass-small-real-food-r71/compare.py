"""Report ecology against the frozen paired native baseline, not against an aspirational count."""
from pathlib import Path
import json,re,sys
def rows(p,label):
    pat=re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )'+label+r' ')
    return [json.loads(line[m.end():]) for line in p.read_text().splitlines() if (m:=pat.match(line))]
def micro(path):
    data=rows(path,'R71_MICRO')
    assert len(data)==4
    by={a['mode']:a for a in data}
    assert set(by)=={'natural_small','ordinary_first','sated','predator'}
    assert all(v['closed'] for v in data)
    assert [by[k]['small'] for k in ('natural_small','ordinary_first','sated','predator')]==[1,0,0,0]
    assert by['natural_small']['after']-by['natural_small']['before']==7
    assert by['ordinary_first']['after']-by['ordinary_first']['before']==30
    return by
if sys.argv[1]=='--micro':
    micro(Path(sys.argv[2]));print('R71_NATIVE_AUTONOMOUS_MICRO_PASS');raise SystemExit
p=Path(sys.argv[1]);frozen=json.loads(Path(__file__).with_name('frozen.json').read_bytes())
animal=micro(p/'r71-small-guard'/'animal.log')
def near(a,b):return b>=0.8*a or a-b<=1
metrics=[]
for name,ref in frozen.items():
    s,t=[rows(p/('r71-small-'+name+'-'+a)/'native.log','R71_DAYS') for a in ('stock','quarters')]
    assert len(s)==len(t)==1
    s,t=s[0],t[0]
    assert (s['case'],t['case'],s['arm'],t['arm'])==(name,name,'stock','quarters')
    assert s['initial']==t['initial']==ref['initial'] and s['initialWN']==t['initialWN']==ref['material']
    assert s['normalAge'] and t['normalAge'] and s['founders']==t['founders']==(100 if name.startswith('f0') else 0)
    sd,td=s['days'],t['days']
    assert [x['d'] for x in sd]==[x['d'] for x in td]==list(range(45))
    assert all(x['closed']==[ref['material'][0],4*ref['material'][1]] for x in sd+td)
    assert sd[35]['seeds']==ref['seeds35'] and sd[35]['miteNew']==ref['miteNew35']
    assert all(x['small']['realBirths']==x['small']['actualEaten']==0 for x in sd)
    table={k:[sd[44][k],td[44][k]] for k in ('seeds','germinated','rooted1','edible7','smallEdible7','miteNew')}
    table['founderLivingTicks']=[sum(x['cohortTicks']) for x in (s,t)]
    table['lateFoliage']=[sum(x['food'] for x in d[15:36]) for d in (sd,td)]
    table['lateFungi']=[sum(x['fungi'] for x in d[15:36]) for d in (sd,td)]
    table['lateMites']=[sum(x['mites'] for x in d[15:36]) for d in (sd,td)]
    weeks=[]
    for a,b in ((15,21),(22,28),(29,35)):
        food=[[d[b]['standardMeals'][i]-d[a-1]['standardMeals'][i] for d in (sd,td)] for i in range(4)]
        small=td[b]['small']['actualEaten']-td[a-1]['small']['actualEaten']
        weeks.append(dict(begin=a,end=b,grass=food[0],oldSeeds=food[1],fungi=food[2],other=food[3],
                          smallBites=small,scaledSeedEnergy=[30*food[1][0],30*food[1][1]+7*small]))
    earlier=[near(*pts) for k,pts in table.items() if k not in ('smallEdible7',)]
    genuine_quality=td[44]['edible7']>=sd[44]['edible7']
    late_safe=all(near(*z[k]) for z in weeks for k in ('grass','fungi','scaledSeedEnergy'))
    distinct_small=td[44]['small']['realBirths']>=8 and td[44]['small']['germination']>0
    ecology_ok=all(earlier) and genuine_quality and late_safe
    gain=table['seeds'][1]-table['seeds'][0]
    better=gain>=max(5,(table['seeds'][0]+9)//10) and table['smallEdible7'][1]>0 and distinct_small
    metrics.append(dict(case=name,absolute=table,actualSmallDay35=td[35]['small'],
                        actualSmallDay44=td[44]['small'],lateWeeks=weeks,ecologySafe=ecology_ok,
                        pairedMaterialGain=better,controlsAreFrozen=True))
proceed=all(t['ecologySafe'] for t in metrics) and sum(t['pairedMaterialGain'] for t in metrics)>=2 and any(t['pairedMaterialGain'] and t['case'].startswith('f0') for t in metrics) and any(t['actualSmallDay35']['actualEaten']>0 and t['case'].startswith('m') for t in metrics)
out=dict(label='R71_REVIEW_INDEPENDENT_EXPANDED_VALIDATION_ONLY' if proceed else 'R71_PAIRED_SCREEN_NO_ADMISSION',
         metrics=metrics,publish=False,stockControlWasPreFrozen=True,realMicroAutonomy=animal)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['label'])
for m in metrics:print(json.dumps(m,sort_keys=True))
