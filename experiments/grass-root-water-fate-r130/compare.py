from pathlib import Path
from hashlib import sha256
from collections import Counter
import json,os,sys
D=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600;P=T//8;PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LOCK="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
CASES=("g300-u","w300-a","g450-a","w450-u"); ROUTES=("no_warm_soil","warm_without_payment","paid")
NAMES=("warm","wet","actualDirect","actualCapillary","actualSteam","receivedOther","donatedOther","withinOwner")
h=lambda b:sha256(b).hexdigest()
def read(p):return json.loads(p.read_bytes())
def check(d):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
    v,k=l.split('  ',1);z=d/k
    assert z.resolve().is_relative_to(d.resolve()) and not z.is_symlink()
    assert z not in m and '..' not in Path(k).parts and h(z.read_bytes())==v;m[z]=v
 assert set(m)=={q for q in d.rglob('*') if q.is_file() and q.name!='evidence.sha256'}
 c,t,p=(d/'source').read_text().splitlines()
 assert c==os.environ['GITHUB_SHA'] and p==PARENT and len(t)==40
 assert h((d/'Cargo.lock').read_bytes())==LOCK
 assert (d/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
 return (c,t,p),h((d/'evidence.sha256').read_bytes())
g=D/'r130-guard';source,proof=check(g);guard=read(g/'guard.json')
assert [x['name'] for x in guard]==['actual_direct','actual_vapor','actual_contiguous','actual_two_owners',
                                    'actual_same_owner','actual_lit_terminal_without_soil']
assert guard[0]['paid']==guard[1]['sent']==guard[2]['paid']==guard[3]['actual']==guard[4]['actual']==1
assert guard[3]['from']!=guard[3]['to']
d=guard[5]['terminal'];assert d['mature'] and d['suitable'] and d['light']>=35 and d['tissue_water']==0
assert not d['direct_soil_at_end'] and not any(d['previous_16']) and not any(d['current_partial'])
assert {p.name for p in D.iterdir()}=={'r130-guard'}|{f'r130-world-{c}-{a}' for c in CASES for a in ('off','on')}
rows=[]
for c in CASES:
 cases={};receipts={}
 for a in ('on','off'):
    x=D/f'r130-world-{c}-{a}';s,receipts[a]=check(x);assert s==source
    v=read(x/'native.json');cases[a]=v;m=v['opening']
    assert v['case']==c and v['arm']==a and v['stockNormalAges'] is True and m==read(x/'opening.json')
    assert m['label']==c and m['n']==int(c[1:4]) and m['openingTick']==(10*T if c.endswith('-u') else 20*T)
    assert len(v['points'])==43
    for i,(tick,state,rng,wn) in enumerate(v['points']):
        assert tick==m['openingTick']+i*T and len(state)==64 and len(rng)==3 and wn==[m['W'],m['N']]
 off,on=cases['off'],cases['on']
 assert off['opening']==on['opening'] and off['points']==on['points'] and off['exits'] is None
 m=on['opening'];deaths=on['exits'];assert len({r['owner'] for r in deaths})==len(deaths)
 tally=Counter();route=Counter();prior=Counter();totals=Counter()
 for r in deaths:
    b,p,l=[r[k] for k in ('previous_16','current_partial','last_events')]
    assert len(b)==len(p)==len(l)==len(NAMES)
    assert all(v in range(6) for v in [r['origin']]) and 0<=r['cell']<m['n']**2
    t=r['tick'];assert m['openingTick']<=t<=m['openingTick']+42*T
    q=[x+y for x,y in zip(b,p)]
    for j in range(len(NAMES)):
        assert type(b[j]) is int and type(p[j]) is int and b[j]>=0 and p[j]>=0
        if l[j] is not None: assert m['openingTick']<l[j]<=t
        if q[j]: assert l[j] is not None and l[j]//P>=t//P-16
        if p[j]: assert l[j]//P==t//P
    assert q[1]<=q[0] and q[2]+q[3]<=q[0]
    if r['origin']==1:
      tally['allTrueOpeningFamilyExhausted']+=1
      if r['mature']:tally['mature']+=1
      if r['mature'] and r['suitable'] and r['light']>=35 and r['tissue_water']==0:
       if r['age']<16*P:tally['tooYoungToObserveTwoDays']+=1;continue
       tally['qualified']+=1
       group='paid' if q[2]+q[3]>0 else 'warm_without_payment' if q[0] else 'no_warm_soil'
       route[group]+=1
       if group=='no_warm_soil':prior['wholeOwnerHadWarmContactEarlier' if l[0] is not None else 'neverRecorded']+=1
       if group=='paid':
         if q[4]:prior['paidAlsoActualSteam']+=1
         if q[6]:prior['paidAlsoDonatedOther']+=1
         if q[5]:prior['paidAlsoReceivedOther']+=1
       for k,v in zip(NAMES,q):totals[k]+=v
 need=tally['qualified']
 ok=[r for r in ROUTES if route[r]>=5 and 5*route[r]>=3*need]
 rows.append(dict(case=c,size=m['n'],parity=43,allMatched=len(deaths),count=dict(tally),routes=dict(route),
    earlierEvidence=dict(prior),observedCounters=dict(totals),meets=ok,rawManifest=receipts))
go=[]
for r in ROUTES:
 a=[x for x in rows if r in x['meets']]
 if len(a)>=3 and {x['size'] for x in a}=={300,450}:go.append(r)
out=dict(status='R130_REPEATABLE_ORDINARY_WATER_ROUTE_ONLY' if go else 'R130_NO_DOMINANT_STRATUM_ROUTE',
   naturalStableWinners=go,source=source,guard=proof,cases=rows)
O.write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['status'])
sys.exit(0 if go else 2)
