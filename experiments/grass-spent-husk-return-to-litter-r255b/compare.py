"""Audit the actual local spent husks, substrate encoding and prior ecological controls."""
from pathlib import Path
import json,sys,os,hashlib,tempfile,shutil,subprocess
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo)
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];modes=['soil','litter']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in out and (p/n).resolve().is_relative_to(p.resolve()) and sha(p/n)==h;out[n]=h
 return out
guard='r255_four_spent_physical_quarters_join_only_one_accepting_native_litter_cell.log'
if case=='summary':
 rs=[]
 for c in cases:
  d=p/('r255b-'+c);mf=seal(d);assert all(k in mf for k in [m+'.json' for m in modes]+['result.json',guard]);r=read(d/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'positive':[r['case'] for r in rs if r['positive']],'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');assert hist['case']==case and (p/'source').read_text().splitlines()[:2]==['f7e91115ebbaa30a3783fa06bd082a79277b3746','1ecd3d398212211d935bf789bb9d55d13cc790d5']
old251=Path('.prior251/experiments/grass-hydrated-grain-dry-soil-r251/compare.py');assert sha(old251)=='d333f012605e7733c635ee3a074c3b221931324f4ab567bafd4e9178d41646b5'
last=Path('.proof254');seal(last);lastresult=read(last/'result.json');assert lastresult['case']==case and lastresult['source']=='406101a1677e76687de0830af136b79d46d7d9f7'
arms={};proof={};regs=[];days={}
for m in modes:
 v=read(o/(m+'.json'));z=v.pop('r255');assert z['mode']==m;F=z['facts'];sites=F['firstBySite'];paid=F['deposits'];assert len(sites)==len({j[1] for j in sites})
 if m=='soil':assert v==read(p/'local.json') and not paid
 for t,j,b,w,n,prog,temp in sites:assert b>=4 and n<15 and 5<=temp<=45 and 0<=w<=15 and prog<=255
 sitesBy={q[1]:q for q in sites};check=set()
 for (t,j,b,a,n,N,w,W,prog,P,temp,organic),deb in paid:
  assert m=='litter' and j in sitesBy and t>=sitesBy[j][0] and (t,j) not in check;check.add((t,j))
  assert organic==1 and 5<=temp<=45 and n+1==N<=15 and w==W and prog==P and b-a==4 and a>=0
  assert len(deb)==len({(x,y) for x,y,*_ in deb}) and 1<=len(deb)<=4
  for x,y,old,new in deb:
   i=(x//2)*450+y//2;assert 0<=x<900 and 0<=y<900 and (j==i or (i%450<449 and j==i+1)) and 0<=new<old
  assert sum(q[2]-q[3] for q in deb)==4
 if m=='litter':assert set(sitesBy)=={x[0][1] for x in paid}
 r252=v.pop('r252');assert r252['mode']=='local' and v['r251']['mode']=='own';rr=r252['facts'];assert rr['acceptedDraws']==len(v['r251']['facts']['paid'])<=rr['attempts']
 if rr['first']:assert rr['first'][4]==3 and rr['first'][7]==rr['first'][8]
 days[m]=[x['state'] for x in v['days']];assert len(days[m])==57
 final=v['r239']['days'][-1];assert 4*len(paid)<=final['actual']['returnedQ']
 proof[m]={'uniqueQualifiedBeds':len(sites),'actualDeposits':len(paid),'realQuartersIntoLitter':4*len(paid),'coarseSubstrateQuarterReturns':final['actual']['returnedQ'],'pregerminatedSeedsExcluded':True}
 with tempfile.TemporaryDirectory() as td:
  d=Path(td);shutil.copyfile('.proof251/two.json',d/'two.json');write(d/'own.json',v);subprocess.run([sys.executable,str(old251),case,'.proof244',str(d)],check=True)
  r=read(d/'result.json');arms[m]=r['arms']['own']
  if m=='soil':assert arms[m]==hist['arms']['local']
  else:regs=list(r['regressions'])
A=arms['litter'];M=A['metric']
for label,B in [('r251-global',hist['arms']['own']),('r252-local',arms['soil'])]:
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
positive=M['target'] and not regs and proof['litter']['actualDeposits']>0 and (M['edible7']>arms['soil']['metric']['edible7'] or A['inclusiveFood']['15-56']>arms['soil']['inclusiveFood']['15-56'])
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'nativeCompost':proof,'r254Contrast':recent,'commonDailyPrefix':next((i for i,(x,y) in enumerate(zip(days['soil'],days['litter'])) if x!=y),57),'regressions':regs,'positive':positive,'noProductionOrHardware':True})
