"""Retain field receipts for single hydrated grains and every comparator, not just the favorable treatment."""
from pathlib import Path
from collections import Counter
import hashlib,json,sys,os,re
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);D=9600
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout']
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 out={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);path=p/n;assert n not in out and path.resolve().is_relative_to(p.resolve()) and digest(path)==h;out[n]=h
 return out
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
if case=='summary':
 allrows=[]
 for k in cases:
  d=p/('r251-'+k);h=seal(d);assert all(z in h for z in ['two.json','own.json','result.json','r251_only_a_real_singleton_uses_its_own_actual_water.log']);r=read(d/'result.json');assert (r['case'],r['source'])==(k,os.environ['GITHUB_SHA']);allrows.append(r)
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':allrows,'positive':[r['case'] for r in allrows if r['positive']],'allFourSeedTarget':all(r['arms']['own']['metric']['target'] for r in allrows),'noProductionOrHardware':True});sys.exit()
assert case in cases
r239=Path('.proof239');r243=Path('.proof243');r250=Path('.proof250')
for path,commit in [(r239,'7967a4609604d0c0a9b698bb1341eff3a0eb774c'),(r243,'fc7f1f81f6743153884ed83627075e79e8abab9e'),(p,'1955e237eadda659f600d84eb7cc9f3aea4092d8'),(r250,'f4544d631d6e902f7bcb2b684440cca228b274ab')]:
 assert 'result.json' in seal(path) and (path/'source').read_text().splitlines()[0]==commit and read(path/'result.json')['case']==case
old=read(r239/'base.json');old.pop('r239');hist=read(r239/'result.json');hist243=read(r243/'result.json');prev=read(p/'result.json');later=read(r250/'result.json')
def once(s,a,b):assert s.count(a)==1,a;return s.replace(a,b)
f=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text()
s='def audit(v,mode):'+f.split('def audit(v,mode):',1)[1].split('arms={',1)[0]
exec(once(s,'assert i+1==bed and n-n2==w-w2==1','assert i+1==bed and n-n2==1 and ((k in own_ids and w==w2==0) or (k not in own_ids and w-w2==1))'))
f=Path('.prior243/experiments/grass-partly-hydrated-funded-grains-r243/compare.py').read_text()
s='def one(m):'+f.split('def one(m):',1)[1].split('metrics={}',1)[0]
s=once(s,"v=read(o/(m+'.json'))","v=json.loads(json.dumps(incoming))")
exec(once(s,'and leafw==gw+1 and on-nn==ow-nw==1','and on-nn==1 and ((sid in own_ids and gw==leafw==1 and ow==nw==0) or (sid not in own_ids and leafw==gw+1 and ow-nw==1))'))
arms={}
for arm in ['two','own']:
 v=read(o/(arm+'.json'));ex=v.pop('r251');assert ex['mode']==arm
 if arm=='two':assert v==read(p/'two.json')
 z=v.pop('r244');assert z['mode']=='two';q=v['r239'];incoming=v
 M={x[0] for x in v['originalParents']};assert len(M)==100;S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']}
 packets={sid:(t,par) for t,i,par,e,ids in q['packets'] for sid in ids}
 qualified={};facts=ex['facts'];paid=facts['paid'];own_ids={r[1] for r in paid};assert len(own_ids)==len(paid) and (arm=='own' or not own_ids)
 group=Counter()
 for t,seed,mom,i,j,gw,n,w,tt,bt,top in facts['firstReady']:
  assert seed not in qualified and packets[seed][0]<=t and packets[seed][1]==mom and j==i+1 and gw==1 and n>=1 and w==0 and 3<=tt<=42 and bt>0 and top in (0,4,20,21);qualified[seed]=t;group['eligibleAll']+=1
  if mom in M:
   assert S[seed][1:3]==[mom,packets[seed][0]];group['eligibleF0Direct']+=1
   end=S[seed][3];group['eligibleF0End'+(end[1] if end else 'LiveAt56')]+=1
   if seed in G:
    rec=G[seed][4];group['eligibleF0Root7']+=int(bool(rec and rec[0]));group['eligibleF0Edible7']+=int(bool(rec and rec[1]))
 st={r[0]:r for r in q['quarterEvents']['stockWholePayments']};wrows={r[0]:r for r in v['r243']['settled']}
 for t,seed,child,mom,i,j,gw,plantw,n,n2,w,w2,e,top in paid:
  assert qualified[seed]<=t and packets[seed][1]==mom and j==i+1 and n-n2==1 and w==w2==0 and gw==plantw==1 and e==19 and top in (0,4,20,21)
  assert st[seed]==[seed,child,t,i,j,n,n2,w,w2] and wrows[seed]==[seed,child,t,gw,plantw,n,n2,w,w2];group['actuallyPaidAll']+=1
  if mom in M:
   assert G[seed][:3]==[child,seed,t] and S[seed][3]==[t,'Germinated'];g=G[seed];group['actuallyPaidF0G1']+=1
   group['paidOwn7Root']+=int(bool(g[4] and g[4][0]));group['paidOwn7Edible']+=int(bool(g[4] and g[4][1]))
   if g[3] and g[3][0]-t<=D:group['paidOwn1'+g[3][1]]+=1
 a,hydration=one('two')
 if arm=='two':assert a==prev['metrics']['two']==hist243['metrics']['two'] and hydration==hist243['receipts']['two']
 ds=z['days'];assert len(ds)==57 and all(x['tick']==y['tick'] and x['meals'][:3]==y['typedMeals'][:3] for x,y in zip(ds,v['days']))
 econ={};inclusive={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  A,B=ds[lo-1],ds[hi];tiny=q['days'][hi]['actual']['actualEaten']-q['days'][lo-1]['actual']['actualEaten'];assert tiny>=0
  coarse=sum(B['calories'][:4])-sum(A['calories'][:4]);w=f'{lo}-{hi}';econ[w]={'leafMeals':B['meals'][0]-A['meals'][0],'leafEnergyActuallyDelivered':B['calories'][0]-A['calories'][0],'miteFoodEnergyExceptPhysicalTiny':coarse};inclusive[w]=coarse+7*tiny
 arms[arm]={'metric':a,'transactions':econ,'inclusiveFood':inclusive,'qualifying':dict(group),'hydration':hydration}
a=arms['own'];reg=[]
for name,b in [('public',hist['base']),('r239-crown',hist['crown']),('r243-two',arms['two']['metric']),('r249-broad',later['arms']['broad']['metric']),('r250-firm',later['arms']['firm']['metric'])]:
 for key in ['complete','direct','germs','rooted7','edible7','lateDirect','lifetimeTicks']:
  if a['metric'][key]<b[key]:reg.append([name,key,b[key],a['metric'][key]])
 for w,B in b['windows'].items():
  A=a['metric']['windows'][w]
  for key in ['leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface']:
   x,y=B[key],A[key]
   if (key in ('leafMeals','fullSeedEquivalentQ','miteBirths') and y<x) or (key in ('foliage','fungi','wetFertileSurface') and y*5<x*4 and x-y>32):reg.append([name,w,key,x,y])
for name,ref in [('r243-two',arms['two']),('r249-broad',later['arms']['broad']),('r250-firm',later['arms']['firm'])]:
 for w,x in ref['inclusiveFood'].items():
  if int(w.split('-')[0])<15:continue
  y=a['inclusiveFood'][w]
  if y<x:reg.append([name,w,'wholeFoodActuallyDelivered',x,y])
  for key in ('leafEnergyActuallyDelivered','miteFoodEnergyExceptPhysicalTiny'):
   x,y=ref['transactions'][w][key],a['transactions'][w][key]
   if y<x:reg.append([name,w,key,x,y])
positive=a['metric']['target'] and not reg and a['qualifying'].get('paidOwn7Edible',0)>0 and a['metric']['edible7']>arms['two']['metric']['edible7']
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'arms':arms,'regressions':reg,'positive':positive,'noProductionOrHardware':True})
