"""Exact stock-only exposure acceptance; not treatment or delivery."""
import json,os,re,sys
from pathlib import Path
root=Path(sys.argv[1])
base='430b47be435f1df8b6cc7cd282217785ccdac9e3'
cases={'f0-0':(0,100,301,17),'f0-120':(20,100,301,17),
       'm300-n66':(0,0,300,300),'m450-n66':(20,0,450,450)}
def records(path,mark,name='run.log'):
    return [json.loads(r[len(mark)+1:]) for r in (path/name).read_text().splitlines() if r.startswith(mark+' ')]
ref=json.loads((Path(__file__).parent/'archived-f0.json').read_bytes())
assert (ref['source'],ref['run'],set(ref['cases']))==('9a77419d98c364cfc5a2a39fefd5d22fb2544f6f',50968426957,{'f0-0','f0-120'})
head=os.environ['GITHUB_SHA']
assert re.fullmatch('[a-f0-9]{40}',head)
assert {p.name for p in root.iterdir() if p.is_dir()}=={'canopy-native-guard'}|{f'canopy-{n}-{a}' for n in cases for a in ('off','on')}
g=root/'canopy-native-guard'
assert (g/'meta.txt').read_text().splitlines()==[head,base]
guard=json.loads((g/'guard.json').read_bytes())
assert guard['guard']=='NATIVE_STOCK_OBSERVER_ONLY' and len(guard['cases'])==4
results={}
for k,(season,n,w,h) in cases.items():
    paths={a:root/f'canopy-{k}-{a}' for a in ('off','on')}
    rows={}
    levels={}
    checks={}
    maps={}
    for a,p in paths.items():
        assert (p/'meta.txt').read_text().splitlines()==[head,base,k,a]
        r,=records(p,'R66_SCOUT')
        assert (r['label'],r['arm'],r['day0'],r['days'],r['initial_founders'])==(k,a,9600*season,14,n)
        rows[a]=r
        levels[a]=records(p,'R66_DAY')
        assert len(levels[a])==15
        assert all(q[:2]==[j,9600*(season+j)] and q[2:4]==levels[a][0][2:4] for j,q in enumerate(levels[a]))
        checks[a]=(p/'state.sha256').read_text().splitlines()
        assert len(checks[a])==15 and all(re.fullmatch('[a-f0-9]{64}  day-%02d.raw'%j,s) for j,s in enumerate(checks[a]))
        if n==0:
            m,=records(p,'GRF_MAP_SETUP','layout.log')
            maps[a]=m
            assert m['fresh'] and m['size']==w and m['startDay']==season and [m['water'],m['mineral']]==levels[a][0][2:4]
            assert all(re.fullmatch('[a-f0-9]{64}',m[q]) for q in ('cells','heat'))
    assert levels['on']==levels['off'] and checks['on']==checks['off'] and rows['off']['events'] is None
    if n==100:assert checks['on']==ref['cases'][k],(k,'earlier exact stock trajectory drifted')
    else:assert maps['off']==maps['on']
    events=rows['on']['events']
    assert isinstance(events,list) and len({e['seed'] for e in events})==len(events) and all(type(e['seed']) is int for e in events)
    prev=9600*season
    eligible=[]
    n_original=0
    n_any=0
    for e in events:
        i=e['top'];r=e['recorded_crop']
        assert prev<=e['tick']<=9600*(season+14) and 0<=i<w*h and e['parent']!=e['seed']
        assert len(r)==3 and 0<=r[0]<=30 and 0<=r[1]<=6 and 0<=r[2]<=14
        prev=e['tick']
        assert 0<=e['clear_plant_prefix']<=4 and len(e['sides'])<=6
        assert len({q['at'] for q in e['sides']})==len(e['sides'])
        for q in e['sides']:
            assert 2<=q['depth']<=e['clear_plant_prefix'] and q['host']==i+q['depth']
            assert abs(q['at']-q['host'])==h and q['at']%h==q['host']%h
            assert 0<=q['at']+1<w*h and q['bed'] in (22,23) and q['water']>0 and q['mineral']>0 and q['heat']>0
        if e['original_family']:
            assert (e['start_seed'] is None)==(n==100)
            n_original+=1
        if e['sides']:
            n_any+=1
        if e['original_family'] and not e['head_ready_side'] and any(q['same_plant'] and q['rooted_flag'] for q in e['sides']):
            eligible.append(e)
    mothers=len({e['parent'] for e in eligible})
    results[k]=dict(size=w,initial_founders=n,actual_paid_stock_terminal=len(events),actual_original_family_terminal=n_original,
        any_lower_layout=n_any,strict_original_family_events=len(eligible),strict_distinct_mothers=mothers,
        source=maps.get('on'),original_stock_checkpoints=checks['on'],observer_on_off_exact=True)
passes=all(results[k]['actual_original_family_terminal']>0 and results[k]['strict_distinct_mothers']>=6 and 100*results[k]['strict_original_family_events']>=15*results[k]['actual_original_family_terminal'] for k in cases if k.startswith('m')) and any(results[k]['strict_distinct_mothers']>=12 for k in cases if k.startswith('f'))
label='VALID_STOCK_LOWER_CANOPY_EXPOSURE' if passes else 'VALID_STOCK_LOWER_CANOPY_INSUFFICIENT'
summary=dict(label=label,release_authorized=False,actual_treatment_moves=0,actual_treatment_births=0,head=head,guard=guard,worlds=results)
Path(sys.argv[2]).write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print('RECEIPT_CLASS='+label)
for k,r in results.items():print(k,[(x,r[x]) for x in ('actual_paid_stock_terminal','actual_original_family_terminal','any_lower_layout','strict_original_family_events','strict_distinct_mothers')])
sys.exit(0 if passes else 3)
