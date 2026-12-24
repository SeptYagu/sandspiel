"""Validate equal complete broad replay and both the selected and unshifted original second-bed opportunities."""
from pathlib import Path
from collections import Counter,defaultdict
import json,hashlib,sys,os,shutil,subprocess,tempfile
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];D=9600
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 seen={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in seen and (p/n).resolve().is_relative_to(p.resolve()) and digest(p/n)==h;seen[n]=h
 return seen
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
if case=='summary':
 rows=[]
 for c in cases:
  d=p/('r250-'+c);h=seal(d);assert all(k in h for k in ['result.json','r250_real_spent_litter_moves_only_onto_solid_root_contact.log','broad.json','firm.json']);v=read(d/'result.json');assert v['case']==c and v['source']==os.environ['GITHUB_SHA'];rows.append(v)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'allFourSeedTarget':all(z['arms']['firm']['metric']['target'] for z in rows),'positive':[z['case'] for z in rows if z['positive']],'noAutomaticProduction':True});sys.exit()
assert case in cases;seal(p);ref=read(p/'result.json')
assert ref['case']==case and (p/'source').read_text().splitlines()[:2]==['0bc32632410d6acbe82d39d8afb25fb4336cf182','a51d3072d3fc32687bb5896702c2ad0b37526ba7']
path=Path('.prior249/experiments/grass-spent-litter-root-seat-r249/compare.py')
assert digest(path)=='43b51aee3e26b30cff3f568aaa0e558969fa07c817beafb95d0d4d872dd958d0'
arms={};bybed={};reg=[]
for m in ('broad','firm'):
 v=read(o/(m+'.json'));obs=v.pop('r250');assert obs['mode']==m and v['r249']['mode']=='seated'
 if m=='broad':assert not obs['left'] and v==read(p/'seated.json')
 G={r[0]:r for r in v['realGerminatedDirectChildren']};S={r[0]:r for r in v['newRealDirectSeeds']};M={r[0] for r in v['originalParents']};assert len(M)==100
 P={r[2]:r for r in v['r246']['facts']['paid']};groups=defaultdict(Counter);seen=set()
 def add(t,seed,id,mom,i,j,ground,move):
  assert id not in seen and j==i+1 and ground in [22,23];seen.add(id);rec=P[id];assert rec[:6]==[t,seed,id,mom,i,j] and rec[6:8]==[17,0]
  c=groups['soil' if ground==22 else 'secondOrganic'];c['all']+=1;c['actuallySeated']+=move
  if mom not in M:return
  assert S[seed][1]==mom and G[id][:3]==[id,seed,t];c['allG1']+=1;c['seatedG1']+=move
  own=G[id][4];end=G[id][3]
  if own:c['own7root']+=int(bool(own[0]));c['own7edible']+=int(bool(own[1]))
  if end and end[0]-t<=D:c['d1'+end[1]]+=1
 for r in v['r249']['sites']:
  assert len(r)==19 and r[13:16]==[1,23,11] and (m=='broad' or r[6]==22)
  add(*r[:7],1)
 for t,seed,id,mom,i,j,ground,top,bed,nw,decay,stamp in obs['left']:
  assert m=='firm' and [ground,top,bed,nw]==[23,11,23,0] and P[id][9]==decay and P[id][7]==nw
  add(t,seed,id,mom,i,j,ground,0)
 bybed[m]=dict(groups)
 with tempfile.TemporaryDirectory() as tmp:
  tmp=Path(tmp);shutil.copyfile(p/'control.json',tmp/'control.json');write(tmp/'seated.json',v)
  subprocess.run([sys.executable,str(path),case,'.proof248',str(tmp)],check=True);k=read(tmp/'result.json')
  if m=='broad':assert {n:a for n,a in k.items() if n!='source'}=={n:a for n,a in ref.items() if n!='source'}
  arms[m]=k['arms']['seated']
  if m=='firm':reg=list(k['regressions'])
a,b=(arms[m]['metric'] for m in ('firm','broad'))
for key in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
 if a[key]<b[key]:reg.append(['r249-broad',key,b[key],a[key]])
for w,B in b['windows'].items():
 A=a['windows'][w]
 for key in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
  x,y=B[key],A[key]
  if (key in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (key in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append(['r249-broad',w,key,x,y])
for w,x in arms['broad']['inclusiveFood'].items():
 y=arms['firm']['inclusiveFood'][w]
 if int(w.split('-')[0])>=15 and y<x:reg.append(['r249-broad',w,'wholeFoodActuallyDelivered',x,y])
for w,row in arms['broad']['transactions'].items():
 if int(w.split('-')[0])>=15:
  for key in ['leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny']:
   y=arms['firm']['transactions'][w][key]
   if y<row[key]:reg.append(['r249-broad',w,key,row[key],y])
def count(field,x):return sum(a.get(field,0) for a in bybed[x].values())
positive=a['target'] and not reg and bybed['firm'].get('soil',{}).get('seatedG1',0)>0 and count('own7edible','firm')>count('own7edible','broad')
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'genuineGroups':bybed,'regressions':reg,'positive':positive,'noProductionOrHardware':True})
