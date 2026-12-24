from pathlib import Path
from collections import defaultdict,Counter
import hashlib,json,os,sys
case,prev,out=sys.argv[1:];p=Path(prev);o=Path(out);D=9600
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout']
def read(x):return json.loads(x.read_bytes())
def write(x,v):x.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def seal(d):
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert (d/n).resolve().is_relative_to(d.resolve()) and hashlib.sha256((d/n).read_bytes()).hexdigest()==h
if case=='summary':
 z=[]
 for c in cases:
  q=p/('r268-'+c);seal(q);a=read(q/'result.json');assert a['source']==os.environ['GITHUB_SHA'] and a['case']==c;z.append(a)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':z,'nativeWorlds':4,'changedPhysics':False});sys.exit()
assert case in cases;seal(p)
h=read(p/'stock.json');v=read(o/'stock.json');census=v.pop('r268');assert v==h
assert (p/'source').read_text().splitlines()[0]=='2439c7c0bbadd76fbd69a4860bb6461e04ecea94'
F={a[0]:a for a in v['originalParents']};G1={a[0]:a for a in v['realGerminatedDirectChildren']};end=v['days'][-1]['tick']
assert not F.keys()&G1.keys()
s0=v['newRealDirectSeeds'];s1=v['r265']['G2Seeds']
allplants={**F,**G1};actual=defaultdict(Counter)
for a in s0+s1:
 seed,mom,t,_=a;birth=allplants[mom][2];assert birth<=t;actual[mom][(t-birth)//D]+=1
obs={int(m):{int(day):r for day,r in days.items()}for m,days in census.items()};assert set(obs)<=set(allplants)
for mom,days in obs.items():
 for day,r in days.items():
  branch={int(k):v for k,v in r['branch'].items()};term={int(k):v for k,v in r['terminal'].items()}
  assert all(0<=k<64 and v>0 for k,v in branch.items()) and all(0<=k<256 and v>0 for k,v in term.items())
  n=sum(branch.values());assert sum(term.values())==n and r['tissue'][0]+r['tissue'][1]<=n and r['tissue'][2]<=r['tissue'][1]
  x=r['terminalObserved'];y=r['branchObserved'];assert sum(x)==term.get(0,0) and y[1]+y[2]<=branch.get(0,0)
  assert x[1]+4*x[2]+y[2]==actual[mom][day],(mom,day,x,y,actual[mom][day])
for mom,days in actual.items():
 for d,n in days.items():assert not n or d in obs[mom]
bNames=['temperature','light','seedEnergy','actualMineral','coarseEmptyOutlet','fineBodiesOccupyEveryCoarseOutlet']
tNames=['temperature','light','actualMatureNotOld','energy12','lowerRealPlant','upperRealAir','dailyColumnPhase','growthVisitPhase']
def group(roster,only_zero=False,min_days=0):
 ids={i for i,a in roster.items()if (not only_zero or not sum(actual[i].values())) and ((a[3][0]if a[3]else end)-a[2]>=min_days*D)}
 data={'plants':len(ids),'actualSeedMothers':sum(bool(sum(actual[i].values()))for i in ids),'realSeeds':sum(sum(actual[i].values())for i in ids),'matureDecisionPlants':sum(i in obs for i in ids),'matureDecisionDays':0,'quietMatureDays':0,'noReadyRoutes':0,'noBranchTrueOutletDays':0,'allNoLowerPlantDays':0,'actualBlockedTerminalVisits':0,'terminalPacketBirths':0,'terminalWholeBirths':0,'actualBranchSeeds':0,'actualEligibleBranchButNonSeed':0,'atLeastOneBranchReadyWithoutSeed':0}
 b=Counter();t=Counter();m0=defaultdict(set);m1=defaultdict(set)
 for i in ids:
  for day,r in obs.get(i,{}).items():
   data['matureDecisionDays']+=1
   x=r['terminalObserved'];y=r['branchObserved']
   data['actualBlockedTerminalVisits']+=x[0];data['terminalPacketBirths']+=x[2];data['terminalWholeBirths']+=x[1];data['actualBranchSeeds']+=y[2];data['actualEligibleBranchButNonSeed']+=y[1]
   if actual[i][day]:continue
   data['quietMatureDays']+=1
   br={int(k):v for k,v in r['branch'].items()};tm={int(k):v for k,v in r['terminal'].items()}
   branch_ready=br.get(0,0)>0;terminal_ready=bool(x[1]+x[2])
   assert not terminal_ready
   if not branch_ready:data['noReadyRoutes']+=1
   if branch_ready:data['atLeastOneBranchReadyWithoutSeed']+=1
   if all(k&(1<<4) or k&(1<<5) for k in br):data['noBranchTrueOutletDays']+=1
   if all(k&(1<<4) for k in tm):data['allNoLowerPlantDays']+=1
   if not branch_ready:
    for j,name in enumerate(bNames):
     if (1<<j) in br:b[name]+=1;m0[name].add(i)
    for j,name in enumerate(tNames):
     if (1<<j) in tm:t[name]+=1;m1[name].add(i)
    if x[0]>0:t['allOriginalTerminalGatesTrueButFineBodyBlock']+=1;m1['allOriginalTerminalGatesTrueButFineBodyBlock'].add(i)
 # These are quiet parent-days with an actual singly failing visit and no ready other route.
 # Counts overlap within a parent's day, not additive or proven counterfactual benefits.
 data['branchSingleMissingDays']=dict(b);data['terminalSingleMissingDays']=dict(t)
 data['branchAffectedParents']={k:len(v)for k,v in m0.items()};data['terminalAffectedParents']={k:len(v)for k,v in m1.items()}
 return data
q={'source':os.environ['GITHUB_SHA'],'case':case,'terrain':v['opening']['ShaCells'],'groups':{'F0':group(F),'G1':group(G1),'G1NoSeeds':group(G1,True),'G1NoSeedsLived7':group(G1,True,7)},'exactR265Stock':True,'changedPhysics':False}
write(o/'result.json',q)
