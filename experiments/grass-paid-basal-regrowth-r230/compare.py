"""Compare independently archived exact R210 baseline and new single-condition pairs."""
import sys,json,os
from pathlib import Path
from hashlib import sha256
from collections import defaultdict
case,inp,outp=sys.argv[1:];root=Path(inp);out=Path(outp);D=9600
CASES=('lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout')
def digest(p):return sha256(p.read_bytes()).hexdigest()
def load(p):return json.loads(p.read_bytes())
def save(p,x):p.write_text(json.dumps(x,sort_keys=True,indent=2)+'\n')
def manifest(p):
 m={}
 for s in (p/'evidence.sha256').read_text().splitlines():
  h,n=s.split('  ./',1);q=p/n
  assert n not in m and q.resolve().is_relative_to(p.resolve()) and q.is_file() and digest(q)==h
  m[n]=h
 return m
if case=='guard':
 g=load(root/'guard.json')['actualNativeOwnedBody'];assert len(g)==5
 d={z['arm']:z for z in g};assert set(d)=={'stock','owned-root','no-soil-mineral-left','moved-ground','normal-expiry-control-clock'}
 b=d['stock'];r=d['owned-root'];assert b['parentFinishImmediatelyAfterGrazing']==[0,'Eaten'] and r['parentFinishImmediatelyAfterGrazing'] is None
 for x in g:assert x['actualMiteWholeMeal']==b['actualMiteWholeMeal'] and x['actualMiteWholeMeal'][0]==30
 assert r['physicalReemergence'] and r['sameIdRealNewTissue'] and r['laterSameIdExposedEdible']
 assert r['sameIdRealNewTissue'][2]==r['sameParent']==r['laterSameIdExposedEdible'][2]
 assert r['laterSameIdExposedEdible'][3]>=46 and r['laterSameIdExposedEdible'][0]-r['sameIdRealNewTissue'][0]>=D//8
 assert r['sameIdRealNewTissue'][0]>=D
 for name in ['no-soil-mineral-left','moved-ground','normal-expiry-control-clock']:
  z=d[name];assert not z['physicalReemergence'] and z['sameIdRealNewTissue'] is None
 for name,cause in [('moved-ground','Detached'),('normal-expiry-control-clock','Expired')]:
  z=d[name];assert z['realRootTerminal'] and z['realRootTerminal'][-1][3]==cause and not z['waitingPhysicalDebris']
 print('Historical negative corrected by separating actual held and spendable mineral. Genuine physical identities and normal whole meals tested.');sys.exit()
if case=='summary':
 rows=[]
 for tag in CASES:
  p=root/('r230-'+tag);m=manifest(p);assert 'result.json' in m and 'base.json' in m and 'root.json' in m
  r=load(p/'result.json');assert r['case']==tag and r['source']==os.environ['GITHUB_SHA'];rows.append(r)
 pos=[r for r in rows if r['positive']]
 stable=len(pos)>=2 and len({r['case'].split('-')[0] for r in pos})==2 and len([x for x in rows if x['regressions']])==0
 status='ADVANCE_INDEPENDENT_NATURAL_MAPS' if stable else ('NO_NATIVE_REGROWTH' if not any(r['root']['recoveries'] for r in rows) else 'PAID_BASAL_REGROWTH_NOT_ADMITTED')
 save(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],status=status,confirmedPositiveCases=len(pos),rows=rows,notLIFE120=True,noDeployment=True));print(status);sys.exit()
assert case in CASES
m=manifest(root);assert 'native.json' in m and 'source' in m
assert (root/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
ref=load(root/'native.json');a=load(out/'base.json');b=load(out/'root.json')
a_events=a.pop('r230Root');a_roots=a.pop('r230FounderAge7')
b_events=b.pop('r230Root');b_roots=b.pop('r230FounderAge7')
assert a.pop('r230OpeningFullSHA')==b.pop('r230OpeningFullSHA')==ref['days'][0]['state']
assert a==ref,'all 57 original native historical full states and original lineage must be unchanged'
assert a['untreated'] and not b['untreated'] and a['normalAge'] and b['normalAge']
assert a['case']+'-'+a['arm']==case==b['case']+'-'+b['arm']
for k in ['opening','budget','initialSeeds','identicalBrushPlacementSHA']:
 if k=='initialSeeds':
  assert [r[:2] for r in a[k]]==[r[:2] for r in b[k]]
 else:assert a[k]==b[k]
aa=a['days'][0];bb=b['days'][0];assert bb['water'][-2:]==[0,0] and bb['minerals'][-2:]==[0,0]
assert all(aa[k]==bb[k] for k in aa if k not in ('water','minerals','state'))
assert aa['water']==bb['water'][:-2] and aa['minerals']==bb['minerals'][:-2]
def audit(x,ev,own,changed):
 days=x['days'];assert len(days)==57
 for i,r in enumerate(days):
  assert r['day']==i and r['tick']==days[0]['tick']+i*D and r['budget']==x['budget']
  assert [sum(r['water']),sum(r['minerals'])]==x['budget']
 orig=x['initialSeeds'];parents=x['originalParents'];seeds=x['newRealDirectSeeds'];children=x['realGerminatedDirectChildren']
 assert len(orig)==100 and len({e[0] for e in orig})==100
 assert len(parents)==len({e[1] for e in parents}) and len(parents)==len({e[0] for e in parents}) and len(parents)<=100
 om={e[0]:e for e in orig};pm={e[0]:e for e in parents};sm={e[0]:e for e in seeds}
 assert all(om[r[1]][2]==[r[2],'Germinated'] for r in parents) and len(sm)==len(seeds) and not set(om)&set(sm)
 assert all(r[1] in pm and pm[r[1]][2]<=r[2] and (pm[r[1]][3] is None or pm[r[1]][3][0]>=r[2]) for r in seeds)
 assert len({r[0] for r in children})==len(children)
 assert all(sm[e[1]][3]==[e[2],'Germinated'] for e in children)
 for r in children:
  if r[4]:
   root,food,t=r[4];assert (not food or root) and 7*D<=t-r[2]<8*D
 for i,t in own.items():
  root,food,step=t;assert int(i) in pm and (not food or root) and 7*D<=step-pm[int(i)][2]<8*D
  assert not pm[int(i)][3] or step<pm[int(i)][3][0]
 childmap={r[0]:r for r in children}
 assert len(childmap)==len(children)
 assert len(ev)==4
 paid={};recovered={};grazed={};losses={};terminated={}
 for tick,o,site,n,nn,w,ww,e,ee in ev['paid']:
  assert changed and o not in paid and (n-nn,w-ww,e-ee)==(1,1,30) and ee>=46 and tick>=days[0]['tick']
  paid[o]=(tick,site)
 for o,tick,why in ev['loss']:
  assert o in paid and tick>=paid[o][0];losses.setdefault(o,[]).append((tick,why))
 for tick,o,site,stamp,w,ww,n,nn,e,ee in ev['recovery']:
  assert o in paid and paid[o][1]==site+1 and tick>=paid[o][0]+D and stamp and (w-ww,n-nn,e-ee)==(1,1,18) and ee>=1
  # Actual one-unit water root can regrow only once. Physical roots are not new parents.
  assert o not in recovered;recovered[o]=tick
  prior=[(t,why) for t,why in losses.get(o,[]) if t<=tick-D]
  # Last aboveground loss can be phenotype, detachment, seed set, or grazing; don't conflate.
  assert prior
  if prior[-1][1]=='Eaten':grazed[o]=tick
 for tick,o,site,why,w in ev['terminal']:
  assert o in paid and site==paid[o][1] and tick>=paid[o][0] and o not in terminated and w in (0,1)
  terminated[o]=(tick,why)
 c7=[o for o,t in grazed.items() if o in childmap and childmap[o][4] and childmap[o][4][1] and childmap[o][4][2]>=t]
 p7=[o for o,t in grazed.items() if o in pm and str(o) in own and own[str(o)][1] and own[str(o)][2]>=t]
 recseed=[r[0] for r in seeds if r[1] in grazed and r[2]>=grazed[r[1]]]
 end=len([r for r in parents if r[3] is not None]);lifetime=sum((r[3][0] if r[3] else days[-1]['tick'])-r[2] for r in parents)
 births_by_parent=defaultdict(int)
 for r in seeds:births_by_parent[r[1]]+=1
 return dict(n=len(parents),complete=end,normalLifetimeTicks=lifetime,meanNormalDays=lifetime/max(len(parents),1)/D,direct=len(seeds),targetTrue=len(parents)==100 and end==100 and len(seeds)>=1000,own10=sum(v>=10 for v in births_by_parent.values()),trueGerm=len(children),own7Food=sum(bool(t[1]) for t in own.values()),child7Food=sum(bool(r[4] and r[4][1]) for r in children),
  lateDirect=sum(r[2]-pm[r[1]][2]>=7*D for r in seeds),
  rootsPaid=len(paid),recoveries=len(recovered),regrownAfterWholeGraze=len(grazed),regrownFoundersAfterGraze=sorted(pm.keys()&grazed.keys()),regrownChildrenAfterGraze=sorted(childmap.keys()&grazed.keys()),postGrazeEdibleChild7=sorted(c7),postGrazeEdibleFounder7=sorted(p7),postGrazeOwnDirectSeeds=recseed,
  windows={f'{lo}-{hi}':dict(grassMeals=sum(days[hi]['typedMeals'][:2])-sum(days[lo-1]['typedMeals'][:2]),leafMeals=days[hi]['typedMeals'][0]-days[lo-1]['typedMeals'][0],seedMeals=days[hi]['typedMeals'][1]-days[lo-1]['typedMeals'][1],miteBirth=days[hi]['miteBirths']-days[lo-1]['miteBirths'],**{key:sum(v[key] for v in days[lo:hi+1]) for key in ('foliage','fungi','wetFertileSurface')}) for lo,hi in [(15,28),(29,42),(43,56),(15,56)]})
old,new=audit(a,a_events,a_roots,False),audit(b,b_events,b_roots,True)
warn=[]
if new['n']!=100 or new['complete']!=100 or old['n']!=100 or old['complete']!=100:
 warn.append(['incompleteNormalCohort',[old['n'],old['complete']],[new['n'],new['complete']]])
for key in ('direct','trueGerm','own7Food','child7Food','normalLifetimeTicks'):
 if new[key]<old[key]:warn.append([key,old[key],new[key]])
for w,C in old['windows'].items():
 for k,o in C.items():
  n=new['windows'][w][k]
  if (k in ('grassMeals','leafMeals','miteBirth') and n<o) or (k not in ('grassMeals','leafMeals','miteBirth','seedMeals') and n*5<4*o and o-n>32):warn.append([w,k,o,n])
# Keep all payment-level and population-level gains explicit, regardless of eligibility.
result=dict(case=case,source=os.environ['GITHUB_SHA'],archivedR210NativeSha=m['native.json'],base=old,root=new,regressions=warn,positive=(len(new['postGrazeEdibleChild7'])+len(new['postGrazeEdibleFounder7'])+len(new['postGrazeOwnDirectSeeds'])>0) and (new['child7Food']>old['child7Food'] or new['windows']['15-56']['grassMeals']>old['windows']['15-56']['grassMeals']) and not warn)
save(out/'result.json',result)
print(json.dumps({**result,**{k:{p:v for p,v in result[k].items() if p not in ('seedsAfterRealRootReturn','rescuedFounder7','rescuedChild7')} for k in ('base','root')}}))
