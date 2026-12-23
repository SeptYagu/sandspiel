import json,os,sys
from hashlib import sha256
from pathlib import Path
p,out=map(Path,sys.argv[1:])
C=('g300-s','w300-a','g450-u','w450-w');D=9600;END=22;CUT=21
required={'Cargo.lock','rustc.txt','source','allow','build.log','local-binary.sha256','guard.log','guard.json'}|{
 f'worlds/{k}/{a}/{f}' for k in C for a in ('on','off') for f in ('opening.json','native.json','native.log')}
issued={}
for e in (p/'evidence.sha256').read_text().splitlines():
 h,f=e.split('  ./',1);assert f in required and f not in issued
 assert sha256((p/f).read_bytes()).hexdigest()==h;issued[f]=h
assert set(issued)==required
assert {x.relative_to(p).as_posix() for x in p.rglob('*') if x.is_file()}==required|{'evidence.sha256'}
assert issued['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
assert (p/'rustc.txt').read_text().strip()=='rustc 1.100.1 (20ddd0171 2026-11-25)'
assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
g=json.loads((p/'guard.json').read_bytes());assert g['native'] and g['unchanged'] and g['matched']==6
assert 'test result: ok. 1 passed; 0 failed' in (p/'guard.log').read_text()
assert [h['fixture'] for h in g['rows']]==list(range(6))
for row in g['rows']:
 m=row['fixture'];assert len(row['actual'])==(m!=5)
 if m!=5:
  x=row['actual'][0];assert bool(x['originalFood'])==(m==1)
  assert bool(x['alternativeBedsAndIndependentFood'])==(m==0) and (x['firstRealMeal'] is not None)==(m==1)
rows=[]
for k in C:
 data=[]
 for a in ('on','off'):
  q=p/'worlds'/k/a;v=json.loads((q/'native.json').read_bytes())
  assert v['case']==k and v['arm']==a and v['opening']==json.loads((q/'opening.json').read_bytes())
  assert 'test result: ok. 1 passed; 0 failed' in (q/'native.log').read_text()
  data.append(v)
 a,b=data
 assert a['normalAge'] is b['normalAge'] is True
 assert a['opening']==b['opening'] and a['checks']==b['checks'] and len(a['checks'])==END+1 and b['arrivals'] is None
 start=a['opening']['openingTick'];budget=a['checks'][0][4]
 assert all(d==j and t==start+j*D and len(h)==64 and pop[0]==start and pop[1]==t and q==budget
             for j,(d,t,h,pop,q) in enumerate(a['checks']))
 rr=a['arrivals'];assert len(rr)==a['checks'][-1][3][3] and len({v['id'] for v in rr})==len(rr)
 rr=[x for x in rr if x['born']<=start+CUT*D];assert len(rr)==a['checks'][CUT][3][3]
 available=0;early_no_face=[];hits=[];paid=0
 for x in rr:
  dt=x['terminal'];m=x['firstRealMeal'];at=x['born'];sites=x['alternativeBedsAndIndependentFood']
  assert at>=start and all(q-r==1 for q,r in zip(x['paidBefore'],x['paidAfter']))
  assert x['site']+1==x['bed']
  if dt is not None:assert at<=dt[0]<=start+END*D
  if m is not None:assert at<=m[0]<=start+END*D and m[3] in (0,1) and (dt is None or m[0]<=dt[0])
  if sites:
   assert not x['originalFood'] and all(food and j!=x['bed'] and x['bed'] not in food and j not in food for j,food in sites)
  available+=bool(sites)
  paid+=m is not None and m[0]<=at+D
  f=not x['originalFood'] and m is None and dt is not None and dt[1]=='Exhausted' and dt[0]<=at+D
  if f:early_no_face.append(x['id'])
  if f and sites:hits.append(x['id'])
 qual=len(hits)>=3 and 3*len(hits)>=len(early_no_face)
 rows.append(dict(case=k,size=a['opening']['n'],trueFungalArrivals=len(rr),sitesAltExists=available,
  actualSameColonyFirstMealsWithinOneDay=paid,firstMeallessExhaustedNoFaceWithinOneDay=early_no_face,
  firstMeallessExhaustedWithActualAlternative=hits,qualify=qual,fullObserverExact=END+1))
admit={v['size'] for v in rows if v['qualify']}=={300,450}
status='R216_ACTUAL_ARRIVAL_ACCESS_EXPOSURE_NEEDS_CAUSAL_TEST' if admit else 'R216_NO_ORDINARY_ARRIVAL_ACCESS_SCOPE'
s=dict(status=status,guardPairs=6,readOnly=True,notBirth=True,notCause=True,notReproOrLifespan=True,noRelease=True,rows=rows)
out.write_text(json.dumps(s,indent=2,sort_keys=True)+'\n');print(status)
