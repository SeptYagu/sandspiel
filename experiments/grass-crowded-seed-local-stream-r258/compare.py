"""Audit the physically stranded seed lineages, intact physical siblings, conserved native payments and late ecology."""
from pathlib import Path
import json,sys,os,hashlib,tempfile,shutil,subprocess
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo)
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout'];modes=['global','local']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in out and (p/n).resolve().is_relative_to(p.resolve()) and sha(p/n)==h;out[n]=h
 return out
guard='r258_seed_stream_advances_once_per_qualified_opportunity.log'
if case=='summary':
 rs=[]
 for c in cases:
  d=p/('r258-'+c);mf=seal(d);assert all(k in mf for k in [m+'.json' for m in modes]+['result.json',guard]);r=read(d/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rs.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rs,'positive':[r['case'] for r in rs if r['positive']],'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');assert hist['case']==case and (p/'source').read_text().splitlines()[:2]==['f7e91115ebbaa30a3783fa06bd082a79277b3746','1ecd3d398212211d935bf789bb9d55d13cc790d5']
old251=Path('.prior251/experiments/grass-hydrated-grain-dry-soil-r251/compare.py');assert sha(old251)=='d333f012605e7733c635ee3a074c3b221931324f4ab567bafd4e9178d41646b5'
last=Path('.proof254');seal(last);lastresult=read(last/'result.json');assert lastresult['case']==case and lastresult['source']=='406101a1677e76687de0830af136b79d46d7d9f7'
p256=Path('.proof256');seal(p256);strong=read(p256/'result.json');assert strong['source']=='d33af0a7e50dec606d1493e4ac26137416930a62' and strong['case']==case
p257=Path('.proof257');seal(p257);buried=read(p257/'result.json');assert buried['source']=='b9f8908578a3bb991d4472f60d1bcdee720d8a3d' and buried['case']==case and buried['arms']['stock']==strong['arms']['normal']
arms={};proof={};regs=[];days={};exposure={};first={}
for m in modes:
 v=read(o/(m+'.json'));z=v.pop('r258');assert z['mode']==m;D=z['facts'];draws=D['attempts'];lastPrivate=D['lastPrivate'];first[m]=draws[0][:11] if draws else None
 if m=='global':assert v==read(p256/'stuck.json')
 z=v.pop('r256');assert z['mode']=='stuck';F=z['facts'];ready={e[1]:e for e in F['firstReady']};paid=F['paid'];dead=F['eaten'];bank=F['endBank'];assert len(ready)==len(F['firstReady'])
 wins={}
 repeated=0;lastpos=None
 for t,s,owner,i,j,d,pre,local0,local1,odds,roll,post in draws:
  assert s in ready and ready[s][0]<=t and i+1==j and 2<=d<=4 and odds in (2,4) and 0<=roll<odds and local0!=local1
  if m=='global':assert local0==pre and post==(local1 if roll==0 else pre)
  else:assert local0==(pre if lastpos is None else lastpos) and pre==post
  if lastpos is not None and m=='global' and local0==last_pre:repeated+=1
  lastpos=local1;last_pre=local0
  if roll==0:assert s not in wins;wins[s]=[t,owner,i,j,d,pre,post]
 assert lastPrivate==(lastpos if m=='local' else None) and len(wins)==len(paid)
 exposure[m]={'eligibleAttempts':len(draws),'wins':len(wins),'misses':len(draws)-len(wins),'consecutiveReusedWorldPosition':repeated,'worldAdvances':sum(e[6]!=e[11] for e in draws)}
 r252=v.pop('r252');assert r252['mode']=='local' and v['r251']['mode']=='own';rr=r252['facts'];assert rr['acceptedDraws']==len(v['r251']['facts']['paid'])<=rr['attempts']
 if rr['first']:assert rr['first'][4]==3 and rr['first'][7]==rr['first'][8]
 mom={a[0] for a in v['originalParents']};direct={a[0]:a for a in v['newRealDirectSeeds']};g1={a[1]:a for a in v['realGerminatedDirectChildren']};actual={a[0]:a for a in v['r239']['quarterEvents']['stockWholePayments']}
 phys={sid:(parent,t) for t,_,parent,_,ids in v['r239']['packets'] for sid in ids};days[m]=[x['state'] for x in v['days']];assert len(days[m])==57
 for e in ready.values():t,s,owner,i,j,occup,W,N=e;assert s in phys and phys[s][0]==owner and i+1==j and 2<=occup<=4 and W>=1 and N>=1
 hit=set();count={'eligible':len(ready),'qualifyingSites':len({e[3] for e in ready.values()}),'paid':len(paid),'paidF0':0,'own7rooted':0,'own7edible':0,'sameSiblingsRetained':0}
 for r,sibs in paid:
  t,s,k,owner,i,j,d,n,N,w,W,pre,post=r;assert wins[s]==[t,owner,i,j,d,pre,post] and s not in hit and s in ready and ready[s][0]<=t and i+1==j and ((pre!=post)==(m=='global')) and len(sibs)+1==d and 2<=d<=4
  assert actual[s]==[s,k,t,i,j,n,N,w,W] and n==N+1 and w==W+1 and phys[s][0]==owner;hit.add(s)
  assert len({p[2] for p in sibs})==len(sibs) and len({tuple(p[:2]) for p in sibs})==len(sibs)
  for x,y,sid in sibs:assert sid!=s and sid in phys and (x//2)*450+y//2==i
  count['sameSiblingsRetained']+=len(sibs)
  if owner in mom:
   assert direct[s][1]==owner and g1[s][:3]==[k,s,t];count['paidF0']+=1;age7=g1[s][4];count['own7rooted']+=int(bool(age7 and age7[0]));count['own7edible']+=int(bool(age7 and age7[1]))
 dset={x[1] for x in dead};bset={x[1] for x in bank};assert len(dset)==len(dead) and len(bset)==len(bank) and not dset&bset
 final=v['r239']['days'][-1];assert len(dead)==final['actual']['actualEaten'] and len(bank)==final['actual']['physicalInMotion']
 for tag,tr in [('eaten',dead),('bank',bank)]:
  count[tag+'F0']=0;count[tag+'EverPinnedReadyF0']=0
  for r in tr:
   t,s,par,born,x,y,cur,below,ra,rb,temp,dens,ww,ct,cover=r;assert phys[s]==(par,born) and 0<=x<900 and 0<=y<900 and 1<=dens<=4
   if tag=='bank':assert t==v['days'][-1]['tick']
   if par in mom:
    assert direct[s][1:3]==[par,born] and direct[s][3]==([t,'Eaten'] if tag=='eaten' else None)
    count[tag+'F0']+=1;count[tag+'EverPinnedReadyF0']+=int(s in ready)
 sp=F['speciesCodes'];assert len(set(sp.values()))==len(sp)
 count['firstParentTerminalContext']={}
 for tag,tr in [('eaten',dead),('bank',bank)]:
  rows=[r for r in tr if r[2] in mom]
  groups={}
  for t,s,par,born,x,y,cur,below,ra,rb,temp,dens,ww,ct,cover in rows:
   typ=next((name for name,val in sp.items() if below==val),'id'+str(below))
   key=typ+(' W'+str(int(rb>0))+'N'+str(int(ra>0)) if typ=='Soil' else '')
   groups[key]=groups.get(key,0)+1
  count['firstParentTerminalContext'][tag]={'records':len(rows),'substrate':groups,'multigrain':sum(r[11]>1 for r in rows),'upperHalf':sum(r[5]%2==0 for r in rows),'blockedCoverOnAir':sum(r[14]>0 for r in rows),'nonemptyHost':sum(r[6]!=sp['Empty'] for r in rows)}
 proof[m]=count
 with tempfile.TemporaryDirectory() as td:
  d=Path(td);shutil.copyfile('.proof251/two.json',d/'two.json');write(d/'own.json',v);subprocess.run([sys.executable,str(old251),case,'.proof244',str(d)],check=True)
  r=read(d/'result.json');arms[m]=r['arms']['own']
  if m=='global':assert arms[m]==strong['arms']['stuck']
  else:regs=list(r['regressions'])
assert first['global']==first['local']
A=arms['local'];M=A['metric']
for label,B in [('r251-global',hist['arms']['own']),('r252-local',strong['arms']['normal']),('r256-stuck',arms['global'])]:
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
d=Path('.proof255b');seal(d);h=read(d/'result.json');assert h['source']=='7f6ed606a7a67f7bef52672ed19dce3265865aa3' and h['case']==case and h['arms']['soil']==strong['arms']['normal']
h=h['arms']['litter'];prev255={k:[h['metric'][k],M[k]] for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks')};prev255['lateFood']=[h['inclusiveFood']['15-56'],A['inclusiveFood']['15-56']]
other=buried['arms']['shallow'];b257={k:[other['metric'][k],M[k]] for k in ('direct','germs','rooted7','edible7','lateDirect','lifetimeTicks')};b257['lateFood']=[other['inclusiveFood']['15-56'],A['inclusiveFood']['15-56']]
positive=M['target'] and not regs and proof['local']['own7edible']>0 and (M['edible7']>arms['global']['metric']['edible7'] or A['inclusiveFood']['15-56']>arms['global']['inclusiveFood']['15-56'])
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'drawExposure':exposure,'nativeCrowd':proof,'r254Contrast':recent,'r255bContrast':prev255,'r257Contrast':b257,'commonDailyPrefix':next((i for i,(x,y) in enumerate(zip(days['global'],days['local'])) if x!=y),57),'regressions':regs,'positive':positive,'noProductionOrHardware':True})
