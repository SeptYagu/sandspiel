"""Audit the physically stranded seed lineages, intact physical siblings, conserved native payments and late ecology."""
from pathlib import Path
import json,sys,os,hashlib,tempfile,shutil,subprocess
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo)
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];modes=['stock','shallow']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in out and (p/n).resolve().is_relative_to(p.resolve()) and sha(p/n)==h;out[n]=h
 return out
guard='r257_shallow_seed_keeps_actual_identity_and_pays_its_own_soil.log'
if case=='summary':
 rs=[]
 for c in cases:
  d=p/('r257-'+c);mf=seal(d);assert all(k in mf for k in [m+'.json' for m in modes]+['result.json',guard]);r=read(d/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'positive':[r['case'] for r in rs if r['positive']],'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');assert hist['case']==case and (p/'source').read_text().splitlines()[:2]==['f7e91115ebbaa30a3783fa06bd082a79277b3746','1ecd3d398212211d935bf789bb9d55d13cc790d5']
old251=Path('.prior251/experiments/grass-hydrated-grain-dry-soil-r251/compare.py');assert sha(old251)=='d333f012605e7733c635ee3a074c3b221931324f4ab567bafd4e9178d41646b5'
last=Path('.proof254');seal(last);lastresult=read(last/'result.json');assert lastresult['case']==case and lastresult['source']=='406101a1677e76687de0830af136b79d46d7d9f7'
p256=Path('.proof256');seal(p256);prev256=read(p256/'result.json');assert prev256['source']=='d33af0a7e50dec606d1493e4ac26137416930a62' and prev256['case']==case
arms={};proof={};regs=[];days={}
for m in modes:
 v=read(o/(m+'.json'));z=v.pop('r257');assert z['mode']==m;F=z['facts'];entered={e[1]:e for e in F['physicallyEntered']};ready={e[1]:e for e in F['firstReady']};paid=F['paid']
 assert len(entered)==len(F['physicallyEntered']) and len(ready)==len(F['firstReady']) and ready.keys()<=entered.keys()
 if m=='stock':assert v==read(p256/'normal.json') and not paid
 cross=v.pop('r256');assert cross['mode']=='normal' and not cross['facts']['paid'];r252=v.pop('r252');assert r252['mode']=='local' and v['r251']['mode']=='own';rr=r252['facts'];assert rr['acceptedDraws']==len(v['r251']['facts']['paid'])<=rr['attempts']
 if rr['first']:assert rr['first'][4]==3 and rr['first'][7]==rr['first'][8]
 mom={a[0] for a in v['originalParents']};direct={a[0]:a for a in v['newRealDirectSeeds']};g1={a[1]:a for a in v['realGerminatedDirectChildren']};actual={a[0]:a for a in v['r239']['quarterEvents']['stockWholePayments']}
 physical={id:(parent,t) for t,_,parent,_,ids in v['r239']['packets'] for id in ids};days[m]=[x['state'] for x in v['days']];assert len(days[m])==57
 sp=cross['facts']['speciesCodes'];count={'buried':len(entered),'buriedF0':sum(e[2] in mom for e in entered.values()),'eligible':len(ready),'eligibleF0':sum(e[2] in mom for e in ready.values()),'actualPaid':len(paid),'paidF0':0,'root7PaidF0':0,'edible7PaidF0':0,'finalLivingPaidF0':0}
 for stage,items in [('entered',entered),('eligible',ready)]:
  groups={}
  for s,e in items.items():
   t,seed,parent,x,y,src,dst,n,w,terrainT,host,upperT,occ,cover=e
   assert seed==s and s in physical and physical[s][0]==parent and physical[s][1]<=t and y%2==0 and (x//2)*450+y//2==src==dst+1 and 0<=occ<=4
   if stage=='eligible':assert entered[s][0]<=t and n>0 and w>0 and terrainT>0 and host==sp['Empty'] and 3<=upperT<=42 and not occ and cover==0
   if parent in mom:
    label=(host==sp['Empty'],occ==0,w>0,n>0,terrainT>0,3<=upperT<=42,cover==0)
    key=''.join('1' if state else '0' for state in label);groups[key]=groups.get(key,0)+1
  count[stage+'FirstSnapshotMaskF0']=groups
 seen=set()
 for t,s,k,par,x,y,X,Y,i,j,preN,N,preW,W,seedrng,postrng in paid:
  assert m=='shallow' and s not in seen and s in ready and ready[s][0]<=t and y%2==0 and x==X and y==Y+1 and j==i+1 and j==(x//2)*450+y//2 and i==(X//2)*450+Y//2 and N+1==preN and W+1==preW and seedrng!=postrng
  assert actual[s]==[s,k,t,i,j,preN,N,preW,W] and physical[s][0]==par;seen.add(s)
  if par in mom:
   assert direct[s][1]==par and g1[s][:3]==[k,s,t];count['paidF0']+=1;age7=g1[s][4];count['root7PaidF0']+=int(bool(age7 and age7[0]));count['edible7PaidF0']+=int(bool(age7 and age7[1]));count['finalLivingPaidF0']+=int(g1[s][3] is None)
 for k,rows in [('bank',cross['facts']['endBank']),('eaten',cross['facts']['eaten'])]:
  picked=[e for e in rows if e[2] in mom];count[k+'F0']=len(picked);count[k+'F0InTopSoilAtEndpoint']=sum(e[6]==sp['Soil'] and e[5]%2==0 for e in picked);count[k+'F0EverReady']=sum(e[1] in ready for e in picked)
 proof[m]=count
 with tempfile.TemporaryDirectory() as td:
  d=Path(td);shutil.copyfile('.proof251/two.json',d/'two.json');write(d/'own.json',v);subprocess.run([sys.executable,str(old251),case,'.proof244',str(d)],check=True)
  r=read(d/'result.json');arms[m]=r['arms']['own']
  if m=='stock':assert arms[m]==hist['arms']['local']
  else:regs=list(r['regressions'])
A=arms['shallow'];M=A['metric']
for label,B in [('r251-global',hist['arms']['own']),('r252-local',arms['stock'])]:
 b=B['metric']
 for k in ('complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks'):
  if M[k]<b[k]:regs.append([label,k,b[k],M[k]])
 for w,X in b['windows'].items():
  for k in ('leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface'):
   x,y=X[k],M['windows'][w][k]
   if (k in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (k in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):regs.append([label,w,k,x,y])
 for w,x in B['inclusiveFood'].items():
  y=A['inclusiveFood'][w]
  if y<x:regs.append([label,w,'totalDelivered',x,y])
  for k in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
   x,y=B['transactions'][w][k],A['transactions'][w][k]
   if y<x:regs.append([label,w,k,x,y])
lastarm=lastresult['arms']['funded']
recent={k:[lastarm['metric'][k],M[k]] for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks')}
recent['lateFood']=[lastarm['inclusiveFood']['15-56'],A['inclusiveFood']['15-56']]
d=Path('.proof255b');seal(d);h=read(d/'result.json');assert h['source']=='7f6ed606a7a67f7bef52672ed19dce3265865aa3' and h['case']==case and h['arms']['soil']==arms['stock']
h=h['arms']['litter'];prev255={k:[h['metric'][k],M[k]] for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks')};prev255['lateFood']=[h['inclusiveFood']['15-56'],A['inclusiveFood']['15-56']]
assert prev256['arms']['normal']==arms['stock'];last256=prev256['arms']['stuck'];against256={k:[last256['metric'][k],M[k]] for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks')};against256['lateFood']=[last256['inclusiveFood']['15-56'],A['inclusiveFood']['15-56']]
positive=M['target'] and not regs and proof['shallow']['edible7PaidF0']>0 and (M['edible7']>arms['stock']['metric']['edible7'] or A['inclusiveFood']['15-56']>arms['stock']['inclusiveFood']['15-56'])
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'nativeShallow':proof,'r254Contrast':recent,'r255bContrast':prev255,'r256Contrast':against256,'commonDailyPrefix':next((i for i,(x,y) in enumerate(zip(days['stock'],days['shallow'])) if x!=y),57),'regressions':regs,'positive':positive,'noProductionOrHardware':True})
