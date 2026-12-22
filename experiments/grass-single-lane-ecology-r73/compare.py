"""Current actual frozen same-condition shorter-collision ecology screen."""
from pathlib import Path
import json,re,sys
def rows(path,key):
    a=re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )'+key+r' ')
    return [json.loads(l[m.end():]) for l in path.read_text().splitlines() if (m:=a.match(l))]
def guard(p):
    a=rows(p,'R73_MICRO')
    assert len(a)==2 and {x['kind'] for x in a}=={'closed_normal_crowd_expiry_and_heat','real_stage_order'}
    t={x['kind']:x for x in a}
    c=t['closed_normal_crowd_expiry_and_heat'];d=t['real_stage_order']
    assert c['trueExpired']==2 and c['trueOverTemperature']==1 and c['closed'] and c['newSeeds']==0
    assert d['closed'] and d['trials']==24 and d['germinatedThenLeafBite']>0 and d['didNotGerminateThenSeedMeal']>0
    assert d['germinatedThenLeafBite']+d['didNotGerminateThenSeedMeal']==24
    return t
if sys.argv[1]=='--micro':
    guard(Path(sys.argv[2]));print('R73_CROWD_NORMAL_PHASE_GUARDS_PASS');raise SystemExit
p=Path(sys.argv[1]); frozen=json.loads(Path(__file__).with_name('frozen.json').read_bytes())
g=guard(p/'r73-lanes-guard'/'life-order.log')
def near(a,b,k=.8):return b>=a*k or a-b<=1
table=[]
for name,ref in frozen.items():
    (s,),(t,)= (rows(p/f'r73-lanes-{name}-{a}'/'native.log','R73_DAYS') for a in ('stock','lanes'))
    assert (s['case'],s['arm'],t['case'],t['arm'])==(name,'stock',name,'lanes')
    assert s['initial']==t['initial']==ref['initial'] and s['initialWN']==t['initialWN']==ref['material']
    assert s['normalAge'] and t['normalAge'] and s['founders']==t['founders']==(100 if name.startswith('f0') else 0)
    sd,td=s['days'],t['days']
    assert [x['d'] for x in sd]==[x['d'] for x in td]==list(range(45))
    assert all(x['closed']==ref['material'] for x in sd+td)
    assert [sd[35]['seeds'],sd[35]['miteNew']]==[ref['seeds35'],ref['miteNew35']]
    assert sd[44]['small']['realAdoptions']==sd[44]['small']['distinctSharedPairs']==0
    actual={k:[d[44][k] for d in (sd,td)] for k in ('seeds','germinated','rooted1','edible7','miteNew')}
    actual['founderLife']=[sum(o['cohortTicks']) for o in (s,t)]
    for k in ('food','fungi','mites'):
        actual['late-'+k]=[sum(x[k] for x in d[15:36]) for d in (sd,td)]
    weeks=[]
    for a,b in ((15,21),(22,28),(29,35)):
        types={k:[d[b]['standardMeals'][i]-d[a-1]['standardMeals'][i] for d in (sd,td)]
             for i,k in enumerate(('grass','seed','fungus','other'))}
        weeks.append(dict(first=a,last=b,**types))
    ok={k:near(*r,.95 if k=='founderLife' else .9 if k=='seeds' else .8) for k,r in actual.items()}
    ok['exactAge7EdibleNoLoss']=actual['edible7'][1]>=actual['edible7'][0]
    ok['realWeeklyForage']=all(near(*w[k]) for w in weeks for k in ('grass','seed','fungus'))
    local=td[44]['small']
    ok['actualNewPassage']=local['realAdoptions']>=10 and local['actualMoves']>0 and local['distinctSharedPairs']>0
    table.append(dict(case=name,safe=all(v for k,v in ok.items() if k!='actualNewPassage'),actual=actual,
                      weeks=weeks,checks=ok,layersAtEnd=local))
good=all(x['safe'] for x in table) and sum(x['checks']['actualNewPassage'] for x in table)>=2 and any(x['case'].startswith('m') and x['checks']['actualNewPassage'] for x in table)
out=dict(label='R73_PROMOTE_ONLY_TO_INDEPENDENT_RELEASE_QUALIFICATION' if good else 'R73_SAME_BODY_SCOPE_NOT_ADMITTED',
         table=table,guard=g,hasNewSeedsByRepresentation=False,release=False)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['label'])
for i in table:print(json.dumps(i,sort_keys=True))
