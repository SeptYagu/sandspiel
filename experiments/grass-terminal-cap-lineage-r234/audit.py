"""No simulated repair. Reconcile each true mother and day with complete R226 opportunities."""
import json,os,sys,hashlib
from collections import Counter,defaultdict
from pathlib import Path
D=9600;cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout']
cmd,inp,out=sys.argv[1:];inp=Path(inp);out=Path(out)
def read(p):return json.loads(p.read_bytes())
def put(p,x):p.write_text(json.dumps(x,sort_keys=True,indent=2)+'\n')
def manifest(d):
 names=set()
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);p=d/n
  assert n not in names and p.resolve().is_relative_to(d.resolve()) and hashlib.sha256(p.read_bytes()).hexdigest()==h;names.add(n)
 return names
if cmd=='summary':
 rr=[]
 for cl in cases:
  x=inp/('r234-'+cl);assert {'observed.json','analysis.json','source'}<=manifest(x)
  d=read(x/'analysis.json');assert d['case']==cl and d['source']==os.environ['GITHUB_SHA'];rr.append(d)
 # All lower source labels originate from the actual seed and its actual lineage. A mother is counted once per map.
 keys=['ownSeed','anotherOriginal','otherGrain']
 factors={g:[r['day4FoundersByCap'].get(g,0) for r in rr] for g in keys}
 # Prioritized as a *candidate for later mechanism test*, not proof of extra births or lifetime.
 labels=[k for k,ns in factors.items() if all(n>=5 for n in ns) and all(
  r['day4DistinctCaps'].get(k,0)>=5 and r['day4RepeatedMotherSiteGrains'].get(k,0)>0 for r in rr)]
 put(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],outcome='RECURRING_DIRECTLY_OBSERVED_GRAIN_SOURCE' if labels else 'NO_FOUR_MAP_REPEATED_SOURCE_AT_DAY_FOUR',hypotheses=labels,day4FounderCountsBySource=factors,allStock=True,noNewSeedClaim=True,noRelease=True,rows=rr));sys.exit()
assert cmd in cases and 'native.json' in manifest(inp)
past=Path('.prior-census');assert 'observed.json' in manifest(past)
assert (inp/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97' and (past/'source').read_text().splitlines()[0]=='f51db354527dd18386dc985a84a77ed657303874'
v=read(out/'observed.json');a=v.pop('r234Caps');old=read(past/'observed.json');hist=old.pop('r226Census');assert v==old==read(inp/'native.json') and len(v['days'])==57 and v['normalAge'] and v['untreated']
assert all(d['tick']==v['days'][0]['tick']+k*D and d['budget']==[sum(d['water']),sum(d['minerals'])]==v['budget'] for k,d in enumerate(v['days']))
moms={r[0]:r for r in v['originalParents']};grains={r[0]:r for r in v['newRealDirectSeeds']};caps={r[0]:r for r in a['blockingWholeSeeds']};assert len(moms)==len(v['initialSeeds'])==100 and len(caps)==len(a['blockingWholeSeeds'])
expected={};actual=Counter();count=Counter();noms=defaultdict(set);unique=defaultdict(set);pairs=defaultdict(list);trace=defaultdict(list);made=set();seedseen=set();outcomes=Counter();tally=defaultdict(Counter);air={'Empty','Steam','Cloud','Gas'}
for i,ds in hist.items():
 for j,d in ds.items():
  for k,mask in [('open','0'),('blocked','32')]:expected[int(i),int(j),k]=d['terminal'].get(mask,0)
  assert d['actual'][1]==d['terminal'].get('0',0)
for tick,m,cell,sp,owner,aperture,born in a['opportunities']:
 assert m in moms and moms[m][2]<=tick<=moms[m][3][0] and 0<=aperture<64
 age=(tick-moms[m][2])//D;open_=sp in air;actual[m,age,'open' if open_ else 'blocked']+=1
 assert open_==(born is not None)
 if open_:
  assert grains[born][:3]==[born,m,tick] and born not in made;made.add(born);trace[m,cell].append((tick,born))
 if sp=='Seed':
  assert owner in caps;seedseen.add(owner)
  sid,parent,when,end,arrival=caps[owner]
  assert when<=tick and (end is None or tick<=end[0])
  if owner in grains:assert grains[owner]==[sid,parent,when,end] and not arrival and parent in moms
  cat='ownSeed' if parent==m else 'anotherOriginal' if parent in moms else 'otherGrain'
  if cat in ('ownSeed','anotherOriginal'):assert owner in grains
  pairs[age,cat,m,cell,owner].append((tick,aperture))
  unique[age,cat].add(owner)
  if age==4:outcomes[cat,'stillLiving' if end is None else end[1]]+=1
 else:cat=sp
 noms[age,cat].add(m);tally[age][cat]+=1
assert set(caps)==seedseen and all(actual[k]==v for k,v in expected.items()) and all(k in expected for k in actual)
repeats=Counter();later=defaultdict(set);sides=defaultdict(set)
for (age,k,m,pos,s),r in pairs.items():
 ts=sorted(set(t for t,a in r))
 if len(ts)>1:repeats[age,k]+=1
 if any((a&1 and a&4) or (a&2 and a&8) for t,a in r):sides[age,k].add((m,pos,s))
 if any(t>ts[-1] for t,birth in trace[m,pos]):later[age,k].add((m,pos,s))
def select(collection,age):return {k:len(v) for (a,k),v in collection.items() if a==age}
byday={i:dict(visits=tally[i],distinctMothers=select(noms,i),distinctGrains=select(unique,i),
 repeatedMotherSiteGrains={k:v for (j,k),v in repeats.items() if j==i},laterRealBirthAtSameSite=select(later,i),physicalDownhillEscape=select(sides,i)) for i in sorted(tally)}
d4=byday.get(4,{});assert d4
# Fate distribution uses grain identities, never repeated visits.
fate=Counter()
for (age,k),ids in unique.items():
 if age==4:
  for i in ids:fate[k,'stillLiving' if caps[i][3] is None else caps[i][3][1]]+=1
put(out/'analysis.json',dict(source=os.environ['GITHUB_SHA'],case=cmd,controlDays=57,controlFounders=100,allOpportunities=len(a['opportunities']),distinctBlockingGrains=len(caps),stockActualTerminalBirths=len(made),allDirect=len(grains),day4FoundersByCap=d4['distinctMothers'],day4DistinctCaps=d4['distinctGrains'],day4RepeatedMotherSiteGrains=d4['repeatedMotherSiteGrains'],day4FateForUniqueGrains={'%s:%s'%k:v for k,v in fate.items()},byMaternalAge=byday))
