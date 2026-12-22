from pathlib import Path
from hashlib import sha256
from collections import Counter
import json,os,sys
D=Path(sys.argv[1]);O=Path(sys.argv[2]);T=9600;PARENT="0127a0eb063280737daaf1e87a01fd62d4c0063a"
LOCK="d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff"
CASES=("g300-u","w450-a","f0-s","f0-u")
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
def sky(t):
 v=t%T;d=min(v,T-v);f=(1600,2400,1600,800)[((t+4800)//T//10)%4]
 return 100 if d<=f else 0 if d>=f+800 else (f+800-d)*100//800
def physical_endpoint(r):
 assert r['sky']==sky(r['tick'])
 assert r['route'] in ['thermal','lit','astronomical','local_shade']
 if r['route']=='astronomical':
    assert r['light']<35 and r['sky']<35
    a=r['dawn']; assert a>r['tick'] and sky(a)>=35 and sky(a-8)<35 and a%8==0
    assert r['future_stock_payment']==max(0,(a-1)//320-r['tick']//320)
 else:assert r['dawn'] is None and r['future_stock_payment'] is None
 assert 0<=r['possible_saved']<=r['paid']
 flag=(r['route']=='astronomical' and r['mature'] and r['direct'] and r['tissue_water']>0 and
       r['continuity'] and r['plain_energy_story'] and r['possible_saved']>r['future_stock_payment'])
 assert r['conservative_bridge'] is flag
 if flag: assert r['begin']<r['tick'] and r['first_e'] is not None

g=D/'r129-guard';source,gproof=check(g);guard=read(g/'guard.json')
assert [x['name'] for x in guard]==['real-valid-short-dawn','long-insufficient-night','wn-dry-negative','daytime-physical-shade','true-live-to-local-light']
for x in guard:
 for r in x['deaths']:physical_endpoint(r)
assert [any(r['conservative_bridge'] for r in x['deaths']) for x in guard]==[True,False,False,False,False]
assert len(guard[-1]['localLight'])==1 and not guard[-1]['deaths']
assert len(guard[0]['deaths'])==1 and guard[0]['deaths'][0]['direct']
assert {p.name for p in D.iterdir()}=={'r129-guard'}|{f'r129-world-{c}-{a}' for c in CASES for a in ('off','on')}
rows=[]
for c in CASES:
 paired={};receipts={};f0=c.startswith('f0-')
 for arm in ('on','off'):
    d=D/f'r129-world-{c}-{arm}';src,receipts[arm]=check(d);assert src==source
    v=read(d/'native.json');m=v['opening'];paired[arm]=v
    assert v['case']==c==m['label'] and v['arm']==arm and v['normal'] is True and len(v['out'])==43
    if not f0:assert m==read(d/'opening.json')
    start=m['openingTick'];assert start==(0 if c=='f0-s' else 20*T if c=='w450-a' else 10*T)
    for i,(tick,digest,rng,wn,arrivals,seed) in enumerate(v['out']):
        assert tick==start+i*T and wn==[m['W'],m['N']] and len(rng)==3 and len(digest)==64
        assert arrivals[:2]==[start,tick]
 off,on=paired['off'],paired['on']
 assert off['opening']==on['opening'] and off['out']==on['out'] and off['trace'] is None
 q=on['trace']; expected=0 if f0 else 1
 deaths=q['deaths'];assert len({p['id'] for p in deaths})==len(deaths)
 groups=Counter();terminal={r['id'] for r in deaths};actual_refs=set()
 for r in deaths:
    physical_endpoint(r)
    if r['origin']==expected:
      groups['allOrigin']+=1
      groups[(r['route'],'mature' if r['mature'] else 'other')]+=1
      if r['conservative_bridge']:groups['supported']+=1
 for id,coord,a,tick,bill,light,w,origin in q['liveLitReceipts']:
    assert id in q['liveLitOwners'] and 0<=tick-a<=1600 and light>=35 and bill>0 and w>0
    assert sky(a)>=35 and sky(a-8)<35 and sky(tick)>=35
    if origin==expected:actual_refs.add(id)
 positive=groups['supported']>=5 and len(actual_refs)>=5
 rows.append(dict(case=c,size=on['opening']['n'],distinctSupported=groups['supported'],
    trueLiveLightDistinct=len(actual_refs),parity=43,matchedDeaths=len(terminal),
    traceCounts={str(k):v for k,v in groups.items()},exactReceipts=receipts,admissible=positive))
kept=[r for r in rows if r['admissible']]
go=len(kept)>=3 and {300,450}<={r['size'] for r in kept}
out=dict(status='R129_TRUE_NIGHT_BUDGET_PLAUSIBILITY_ONLY' if go else 'R129_INSUFFICIENT_ORDINARY_NIGHT_EVIDENCE',
    source=source,guard=gproof,cases=rows)
O.write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['status'])
sys.exit(0 if go else 2)
