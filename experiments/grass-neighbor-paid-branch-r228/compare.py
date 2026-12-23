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
if case=='summary':
 rows=[]
 for tag in CASES:
  p=root/('r228-'+tag);m=manifest(p);assert 'result.json' in m and 'base.json' in m and 'paid.json' in m
  r=load(p/'result.json');assert r['case']==tag and r['source']==os.environ['GITHUB_SHA'];rows.append(r)
 pos=[r for r in rows if r['positive']]
 stable=len(pos)>=2 and len({r['case'].split('-')[0] for r in pos})==2 and len([x for x in rows if x['regressions']])==0
 status='ADVANCE_INDEPENDENT_NATURAL_MAPS' if stable else ('NO_ACTUAL_RELEVANT_PAID_BRANCH' if not any(r['paid']['relevantHeads'] for r in rows) else 'NEIGHBOR_PAID_BRANCH_NOT_ADMITTED')
 save(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],status=status,confirmedPositiveCases=len(pos),rows=rows,notLIFE120=True,noDeployment=True));print(status);sys.exit()
assert case in CASES
m=manifest(root);assert 'native.json' in m and 'source' in m
assert (root/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
ref=load(root/'native.json');a=load(out/'base.json');b=load(out/'paid.json')
a_events=a.pop('r228Loans');a_roots=a.pop('r228FounderAge7')
b_events=b.pop('r228Loans');b_roots=b.pop('r228FounderAge7')
assert a==ref,'all 57 original native historical full states and original lineage must be unchanged'
assert a['untreated'] and not b['untreated'] and a['normalAge'] and b['normalAge']
assert a['case']+'-'+a['arm']==case==b['case']+'-'+b['arm']
for k in ['opening','budget','initialSeeds','identicalBrushPlacementSHA']:
 if k=='initialSeeds':
  assert [r[:2] for r in a[k]]==[r[:2] for r in b[k]]
 else:assert a[k]==b[k]
assert a['days'][0]==b['days'][0]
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
 altered=[];relevant=[];newSeeds=set();origOwners=set();cross=0;ownkeys=set()
 for v in ev:
  t=v['tick'];owner=v['owner'];seed=v['seedId'];donor=v['donorOwner']
  assert days[0]['tick']<=t<=days[-1]['tick'] and t-v['ownerBorn']>=7*D and v['sourceStamp']==v['donorStamp']!=0
  assert abs(v['src']-v['donor']) in (1,450) and abs(v['src']-v['target']) in (1,450)
  assert v['targetBefore']['species']=='Empty' and (owner==donor)==v['sameOwner']
  assert v['donorBefore'][2]>=1 and v['sourceE']>=77
  assert (seed is not None)==changed
  if seed is None:continue
  assert seed not in newSeeds;newSeeds.add(seed);altered.append(v)
  assert v['sourceAfter']==[v['sourceE']-30,v['sourceW']-int(v['sourceW']>0),0]
  er,ww,nn=v['donorBefore'];assert v['donorAfter']==[er,ww,nn-1]
  if not v['sameOwner']:cross+=1
  if owner in pm:
   assert v['ownerBorn']==pm[owner][2] and sm[seed][1:3]==[owner,t];origOwners.add(owner);relevant.append(v)
   if v['sameOwner']:ownkeys.add(seed)
 assert len(relevant)==len(set(sm)&newSeeds)
 daughter_ids={e[1] for e in children if e[1] in ownkeys}
 late7_seeds={e[1] for e in children if e[1] in ownkeys and e[4] and e[4][1]}
 end=len([r for r in parents if r[3] is not None]);lifetime=sum((r[3][0] if r[3] else days[-1]['tick'])-r[2] for r in parents)
 births_by_parent=defaultdict(int)
 for r in seeds:births_by_parent[r[1]]+=1
 return dict(n=len(parents),complete=end,normalLifetimeTicks=lifetime,meanNormalDays=lifetime/max(len(parents),1)/D,direct=len(seeds),targetTrue=len(parents)==100 and end==100 and len(seeds)>=1000,own10=sum(v>=10 for v in births_by_parent.values()),trueGerm=len(children),own7Food=sum(bool(t[1]) for t in own.values()),child7Food=sum(bool(r[4] and r[4][1]) for r in children),
  lateDirect=sum(r[2]-pm[r[1]][2]>=7*D for r in seeds),
  loanOpportunities=len(ev),actualLoans=len(altered),relevantHeads=len(relevant),sameParentLoans=len(ownkeys),otherOwnerLoans=cross,originalOwners=len(origOwners),newSeedGerminated=len(daughter_ids),newSeedDaughtersEdibleAt7=len(late7_seeds),
  relevantSeedEvents=[[v['owner'],v['seedId'],v['tick']] for v in relevant],
  windows={f'{lo}-{hi}':dict(grassMeals=sum(days[hi]['typedMeals'][:2])-sum(days[lo-1]['typedMeals'][:2]),miteBirth=days[hi]['miteBirths']-days[lo-1]['miteBirths'],**{key:sum(v[key] for v in days[lo:hi+1]) for key in ('foliage','fungi','wetFertileSurface')}) for lo,hi in [(15,28),(29,42),(43,56),(15,56)]})
old,new=audit(a,a_events,a_roots,False),audit(b,b_events,b_roots,True)
warn=[]
if new['otherOwnerLoans']:warn.append(['consumedFromDistinctIndividual',new['otherOwnerLoans']])
if new['n']!=100 or new['complete']!=100 or old['n']!=100 or old['complete']!=100:
 warn.append(['incompleteNormalCohort',[old['n'],old['complete']],[new['n'],new['complete']]])
for key in ('direct','own7Food','child7Food','normalLifetimeTicks'):
 if new[key]<old[key]:warn.append([key,old[key],new[key]])
for w,C in old['windows'].items():
 for k,o in C.items():
  n=new['windows'][w][k]
  if (k in ('grassMeals','miteBirth') and n<o) or (k not in ('grassMeals','miteBirth') and n*5<4*o and o-n>32):warn.append([w,k,o,n])
# Keep all payment-level and population-level gains explicit, regardless of eligibility.
result=dict(case=case,source=os.environ['GITHUB_SHA'],archivedR210NativeSha=m['native.json'],base=old,paid=new,regressions=warn,positive=new['direct']>old['direct'] and new['lateDirect']>old['lateDirect'] and new['sameParentLoans']>0 and new['newSeedGerminated']>0 and not warn)
save(out/'result.json',result)
print(json.dumps({**result,**{k:{p:v for p,v in result[k].items() if p!='relevantSeedEvents'} for k in ('base','paid')}}))
