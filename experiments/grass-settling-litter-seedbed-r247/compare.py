"""Use frozen R239 lineage and budget accounting, track who actually took each physical route."""
from pathlib import Path
from collections import Counter
import json,hashlib,os,re,sys
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);D=9600
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout']
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 seen={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in seen and (p/n).resolve().is_relative_to(p.resolve()) and digest(p/n)==h;seen[n]=h
 return seen
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
import subprocess,tempfile,shutil
modes=('litter','resting')
if case=='summary':
 rows=[]
 for c in cases:
  d=p/('r247-'+c);h=seal(d);assert all(k in h for k in ['result.json','r247_defer_only_on_live_settling_vacancy.log','litter.json','resting.json']);v=read(d/'result.json');assert v['case']==c and v['source']==os.environ['GITHUB_SHA'];rows.append(v)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'allFourSeedTarget':all(x['metrics']['resting']['target'] for x in rows),'positive':[x['case'] for x in rows if x['positive']],'noAutomaticProduction':True});sys.exit()
assert case in cases
last=Path('.proof246');h=seal(last);assert last.joinpath('source').read_text().splitlines()[:2]==['4919c0627305f0908ea1df207c99853c5a833c9f','72461aa0c481004210e078a348cd8820ae34bee8']
orig=read(last/'result.json');assert orig['source']=='4919c0627305f0908ea1df207c99853c5a833c9f' and orig['case']==case
script=Path('.prior246/experiments/grass-fertile-litter-seedbed-r246/compare.py');assert digest(script)=='8b436df2fa99d18dc26de653f193bf3b6fb421e5761a76314e30c6515c8e5c92'
metrics={};money={};matter={};geometry={};subs={}
for m in modes:
 v=read(o/(m+'.json'));more=v.pop('r247');assert more['mode']==m and v['r246']['mode']=='litter'
 if m=='litter':assert v==read(last/'litter.json')
 with tempfile.TemporaryDirectory() as tmp:
  tmp=Path(tmp);shutil.copyfile(last/'two.json',tmp/'two.json');write(tmp/'litter.json',v)
  subprocess.run([sys.executable,str(script),case,str(p),str(tmp)],check=True)
  b=read(tmp/'result.json')
  if m=='litter':
   assert {k:z for k,z in b.items() if k!='source'}=={k:z for k,z in orig.items() if k!='source'}
  metrics[m]=b['metrics']['litter'];money[m]=b['actualCalories']['litter'];matter[m]=b['genuineBed']['litter'];subs[m]=b['regressions']
 M={r[0]:r for r in v['originalParents']};S={r[0]:r for r in v['newRealDirectSeeds']};G={r[1]:r for r in v['realGerminatedDirectChildren']};ss={k:(t,mo) for t,i,mo,e,ids in v['r239']['packets'] for k in ids}
 ex=more['facts'];c=Counter();ready={};kinds={ex['empty'],ex['fungus']};assert len(kinds)==2
 for t,s,mom,i,j,under,n,w in ex['contacts']:
  assert j==i+1 and n>0 and w>0 and ss[s][0]<=t and ss[s][1]==mom
  vac=under in kinds;assert (s,vac) not in ready;ready[s,vac]=t
  if s in S:c['directFirstSeenOver'+('Vacancy' if vac else 'Resting')]+=1
 pairs=v['r246']['facts']['paid'];assert len(ex['beds'])==len(pairs)
 for row,pay in zip(ex['beds'],pairs):
  t,s,child,mom,i,j,under,vac=row;assert row[:6]==pay[:6] and bool(vac)==(under in kinds) and (m!='resting' or not vac) and ready[s,bool(vac)]<=t
  if s not in S:continue
  tag='vacancy' if vac else 'resting';c[tag+'Germ']+=1;cx=G[s];assert cx[:3]==[child,s,t]
  flag=bool(cx[4] and cx[4][1]);c[tag+'Edible7']+=int(flag);end=cx[3]
  if end and end[0]-t<=D:c[tag+'FirstDay'+end[1]]+=1
  if not vac and (s,True) in ready and ready[s,True]<t:c['afterEarlierVacancyGerm']+=1;c['afterEarlierVacancyEdible7']+=int(flag)
 geometry[m]=dict(c)
a=metrics['resting'];reg=list(subs['resting']);b=metrics['litter']
for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
 if a[k]<b[k]:reg.append(['r246-litter',k,b[k],a[k]])
for w,A in b['windows'].items():
 B=a['windows'][w]
 for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
  x,y=A[k],B[k]
  if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append(['r246-litter',w,k,x,y])
for w,A in money['litter'].items():
 if int(w.split('-')[0])>=15:
  for k in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
   if money['resting'][w][k]<A[k]:reg.append(['r246-litter',w,k,A[k],money['resting'][w][k]])
positive=a['target'] and not reg and geometry['resting'].get('afterEarlierVacancyEdible7',0)>0
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'metrics':metrics,'actualCalories':money,'maternalGermination':matter,'bedReality':geometry,'regressions':reg,'positive':positive,'noProductionOrHardware':True})
