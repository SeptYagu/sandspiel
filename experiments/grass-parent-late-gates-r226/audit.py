"""Validate the complete immutable population; rank natural missing-gate exposure, not predicted extra births."""
import json,sys,os,hashlib
from pathlib import Path
from collections import Counter,defaultdict
from statistics import median
D=9600
BR=['temperature','light','mature-or-old','seed-energy','existing-mineral','physical-opening']
TM=['temperature','light','mature','terminal-energy','lower-stalk','upper-opening','column-day-phase','tick-column-phase']
ROUTES=[('branch',BR),('terminal',TM)]
CASES=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout']
cmd,inp,out=sys.argv[1:];inp=Path(inp);out=Path(out)
def read(p):return json.loads(p.read_bytes())
def save(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def manifest(d):
 seen=set()
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);p=d/n
  assert n not in seen and p.resolve().is_relative_to(d.resolve()) and p.is_file() and digest(p)==h;seen.add(n)
 return seen
if cmd=='summary':
 rows=[]
 for case in CASES:
  dd=inp/('r226-'+case);assert {'observed.json','analysis.json','source'}<=manifest(dd);v=read(dd/'analysis.json')
  assert v['case']==case and v['source']==os.environ['GITHUB_SHA'] and v['normalFounders']==100;rows.append(v)
 ranked=[]
 for key in sorted(set().union(*(r['gateSpecificLateQuiet'] for r in rows))):
  cells=[]
  for r in rows:
   d=r['gateSpecificLateQuiet'].get(key,{'days':0,'mothers':0});den=r['late']['completeQuiet'];cells.append(dict(**d,den=den,frac=d['days']/max(1,den)))
  # Two independent habitat families and both default and held-out must support the same gate.
  if all(c['days']>=10 and c['mothers']>=5 and c['frac']>=0.20 for c in cells):
   ranked.append(dict(gate=key,minimumCoverage=min(c['frac'] for c in cells),cases=cells))
 ranked.sort(key=lambda r:(-r['minimumCoverage'],r['gate']))
 status='RECURRING_REAL_SINGLE_GATE_EXPOSURE' if ranked else 'NO_UNIVERSAL_SINGLE_GATE_EVIDENCED'
 save(out/'summary.json',dict(status=status,source=os.environ['GITHUB_SHA'],candidates=ranked,rows=rows,allStock=True,noEcologicalTreatment=True,noRelease=True));print(status,[(r['gate'],round(r['minimumCoverage'],3)) for r in ranked]);sys.exit()
assert cmd in CASES and 'native.json' in manifest(inp)
assert (inp/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
v=read(out/'observed.json'); census={int(k):{int(a):d for a,d in ds.items()} for k,ds in v.pop('r226Census').items()};stock=read(inp/'native.json');assert v==stock and v['untreated'] and v['normalAge'] and cmd==v['case']+'-'+v['arm']
days=v['days'];assert len(days)==57
assert all(r['day']==i and r['tick']==days[0]['tick']+i*D and r['budget']==[sum(r['water']),sum(r['minerals'])]==v['budget'] for i,r in enumerate(days))
moms={r[0]:r for r in v['originalParents']}; init={r[0]:r for r in v['initialSeeds']};assert len(moms)==len(init)==100 and len({r[1] for r in moms.values()})==100 and all(r[3] and init[r[1]][2]==[r[2],'Germinated'] for r in moms.values())
births=Counter();total=[0,0];details={};materialized=set()
for seed,parent,born,end in v['newRealDirectSeeds']:
 r=moms[parent];assert seed not in materialized and seed not in init and r[2]<=born<=r[3][0];materialized.add(seed);births[parent,(born-r[2])//D]+=1
assert set(census)<=set(moms)
for i,ds in census.items():
 for age,d in ds.items():
  assert 0<=age*D<=moms[i][3][0]-moms[i][2] and len(d['actual'])==2
  hist=[]
  for route,names in ROUTES:
   a={int(k):v for k,v in d[route].items()};assert all(0<=k<1<<len(names) and v>0 for k,v in a.items());hist.append(a)
  assert sum(hist[0].values())==sum(hist[1].values())>0 and all(isinstance(n,int) and n>=0 for n in d['actual'])
  assert sum(d['actual'])==births[i,age] and all(n<=hist[j].get(0,0) for j,n in enumerate(d['actual']))
  total=[a+b for a,b in zip(total,d['actual'])];details[i,age]=(hist,d['actual'])
assert sum(total)==len(materialized) and all((i,a) in details for i,a in births)
gates=defaultdict(lambda:[0,set()]);unique=defaultdict(lambda:[0,set()]); bygroup={}
for group,lower,upper in [('early',0,7),('late',7,10000)]:
 cats=Counter(complete=0,completeQuiet=0,quietNoRecordedDecision=0,quietAlreadyEligible=0,quietNoSingle=0,quietOneOrMoreSingle=0,quietExclusiveSingle=0)
 for i,r in moms.items():
  stop=(r[3][0]-r[2])//D
  for age in range(lower,min(stop,upper)):
   cats['complete']+=1
   if births[i,age]:continue
   cats['completeQuiet']+=1;row=details.get((i,age))
   if row is None:cats['quietNoRecordedDecision']+=1;continue
   hist,_=row
   if any(0 in a for a in hist):cats['quietAlreadyEligible']+=1;continue
   single=set()
   for j,(route,labels) in enumerate(ROUTES):
    for index,lab in enumerate(labels):
     if (1<<index) in hist[j]:single.add(route+':'+lab)
   if not single:cats['quietNoSingle']+=1;continue
   cats['quietOneOrMoreSingle']+=1
   if len(single)==1:cats['quietExclusiveSingle']+=1
   if group=='late':
    for label in single:gates[label][0]+=1;gates[label][1].add(i)
    if len(single)==1:
     label=next(iter(single));unique[label][0]+=1;unique[label][1].add(i)
 assert cats['completeQuiet']==sum(cats[k] for k in ('quietNoRecordedDecision','quietAlreadyEligible','quietNoSingle','quietOneOrMoreSingle'));bygroup[group]=dict(cats)
def counts(d):return {k:dict(days=v[0],mothers=len(v[1])) for k,v in d.items()}
ans=dict(source=os.environ['GITHUB_SHA'],archivedNativeSha=digest(inp/'native.json'),case=cmd,normalFounders=len(moms),fullHistoricalStateDays=len(days),actualRouteBirths=dict(branch=total[0],terminal=total[1]),directSeeds=len(materialized),maternalAge7OrLaterBirths=sum(n for (i,a),n in births.items() if a>=7),age7OrLaterMothersGivingBirth=len({i for (i,a) in births if a>=7}),gateSpecificLateQuiet=counts(gates),exclusiveLateQuiet=counts(unique),**bygroup)
save(out/'analysis.json',ans);print(json.dumps(ans,sort_keys=True))
