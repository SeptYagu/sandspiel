"""Re-run the original unit/identity checks on new geometry. Never pool unrelated layouts."""
from pathlib import Path
from collections import Counter
import os,json,hashlib,re,sys
case,pp,oo=sys.argv[1:];o=Path(oo);p=Path(pp);D=9600
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout'];modes=['stock','established','crowd','private']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(d):
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert (d/n).resolve().is_relative_to(d.resolve()) and sha(d/n)==h
if case=='summary':
 rows=[]
 for c in cases:
  z=p/('r259-'+c);seal(z);r=read(z/'result.json');assert r['source']==os.environ['GITHUB_SHA'] and r['case']==c;rows.append(r)
 assert len(set(r['terrain'] for r in rows))==4 and len(set(r['seed'] for r in rows))==4
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'mapCount':4,'distinctTerrainShaCount':4,'targets':{m:[r['case'] for r in rows if r['arms'][m]['metric']['target']] for m in modes},'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);pv=read(p/'base.json');assert (p/'source').read_text().splitlines()[0]=='7967a4609604d0c0a9b698bb1341eff3a0eb774c'
old=read(o/'stock.json');meta=old['opening'];assert meta==read(o/'opening.json') and old['untreated'] and meta['ShaCells']!=pv['opening']['ShaCells']
scope=meta['geometryScreen'];assert scope==read(o/'geometry-screen.json') and 1<=len(scope)<=16 and [q['index'] for q in scope]==list(range(len(scope)))
assert scope[-1]['initialCellSHA']==meta['ShaCells'] and scope[-1]['available']==meta['geometricCount']>=100
assert all(g['available']<100 for g in scope[:-1]) and all(g['seed']==f"R259-stock-external-20261224-v1/{meta['label']}/{meta['arm']}/{g['index']}" for g in scope)
if case=='grass-u-default':
 anchored=read(o/'anchored-stock.json')
 for k in ['r243','r244','r251','r252','r256','r258']:anchored.pop(k)
 assert anchored==pv
f=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text();sub='def audit(v,mode):'+f.split('def audit(v,mode):',1)[1].split('arms={',1)[0]
anchor='assert i+1==bed and n-n2==w-w2==1';assert sub.count(anchor)==1
exec(sub.replace(anchor,'assert i+1==bed and n-n2==1 and ((k in own_ids and w==w2==0) or (k not in own_ids and w-w2==1))'))
arms={};first={};payment_keys={}
for m in modes:
 v=read(o/(m+'.json'));stock=m=='stock';assert v['untreated']==stock and v['r239']['mode']==('base' if stock else 'two') and v['r244']['mode']=='two' and v['r251']['mode']==('two' if stock else 'own')
 assert v['r252']['mode']==('two' if stock else 'local') and v['r256']['mode']==('stuck' if m in ('crowd','private') else 'normal') and v['r258']['mode']==('local' if m=='private' else 'global')
 F=v['r251']['facts'];own_ids={r[1] for r in F['paid']};assert len(own_ids)==len(F['paid'])==v['r252']['facts']['acceptedDraws']
 R=v['r239'];A={r[0]:r for r in R['quarterEvents']['stockWholePayments']};W={r[0]:r for r in v['r243']['settled']};assert len(A)==len(R['quarterEvents']['stockWholePayments'])==len(W)
 for t,s,k,owner,i,j,gw,lw,n,N,w,ww,e,top in F['paid']:assert A[s]==[s,k,t,i,j,n,N,w,ww] and W[s]==[s,k,t,gw,lw,n,N,w,ww] and n==N+1 and w==ww==0 and gw==lw==1 and e==19
 for s,k,t,gw,lw,n,N,w,ww in W.values():assert 0<=gw<=1 and (lw==gw+1 and w==ww+1 or s in own_ids) and n==N+1
 S={w[0]:w for w in v['newRealDirectSeeds']};G={w[1]:w for w in v['realGerminatedDirectChildren']};parent={w[0] for w in v['originalParents']}
 packets={(t,par,tuple(ids)) for t,i,par,e,ids in R['packets']};pays=v['r243']['paid'];hids=set()
 for t,i,par,w,ids,unit in pays:
  assert (t,par,tuple(ids)) in packets and sum(unit)==w and w in (2,3) and all(k in (0,1) for k in unit) and all(k not in hids for k in ids);hids.update(ids)
 crowd=v['r256']['facts']['paid'];draws=v['r258']['facts']['attempts'];first[m]=draws[0][:11] if draws else None;wins={q[1]:q for q in draws if q[10]==0};assert len(wins)==len(crowd)
 if m in ('stock','established'):assert not wins and not draws
 if stock:assert not own_ids and not A and not W and not hids
 last=None
 for t,s,owner,i,j,d,world,before,after,ch,r,post in draws:
  assert before!=after and 0<=r<ch and ch in (2,4) and i+1==j and 2<=d<=4
  if m=='private':assert before==(world if last is None else last) and world==post
  else:assert before==world and post==(after if r==0 else world)
  last=after
 assert v['r258']['facts']['lastPrivate']==(last if m=='private' else None)
 root7=leaf7=0
 for arr,sibs in crowd:
  t,s,k,par,i,j,d,n,N,w,ww,pre,post=arr;dr=wins[s];assert A[s]==[s,k,t,i,j,n,N,w,ww] and n==N+1 and w==ww+1 and len(sibs)==d-1 and len({q[2] for q in sibs})==len(sibs) and dr[:7]==[t,s,par,i,j,d,pre] and dr[-1]==post
  if par in parent:
   assert S[s][1]==par and G[s][:3]==[k,s,t];age=G[s][4];root7+=bool(age and age[0]);leaf7+=bool(age and age[1])
 metric=audit(v,v['r239']['mode']);ds=v['r244']['days'];q=R['days'];assert len(ds)==57 and all(x['tick']==y['tick'] and x['meals'][:3]==y['typedMeals'][:3] for x,y in zip(ds,v['days']))
 meals={};energy={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  a,b=ds[lo-1],ds[hi];tiny=q[hi]['actual']['actualEaten']-q[lo-1]['actual']['actualEaten'];coarse=sum(b['calories'][:4])-sum(a['calories'][:4]);w=f'{lo}-{hi}'
  energy[w]=coarse+7*tiny;meals[w]={'coarseEnergy':coarse,'physicalTinyEaten':tiny,'leafMeals':b['meals'][0]-a['meals'][0],'actualMiteBirths':v['days'][hi]['miteBirths']-v['days'][lo-1]['miteBirths'],'miteArrivalsNotBirths':v['days'][hi]['arrivalsNotBirths'][5]-v['days'][lo-1]['arrivalsNotBirths'][5]}
 arms[m]={'metric':metric,'inclusiveFood':energy,'realTransactions':meals,'g1AliveEnd':sum(w[3] is None for w in G.values()),'actualCrowd':len(crowd),'crowdF0Root7':root7,'crowdF0Edible7':leaf7,'actualPrepaidDry':len(own_ids),'miteEnd':v['days'][-1]['mites'],'independentDraws':len(draws)}
assert first['crowd']==first['private']
for k in modes:
 assert read(o/(k+'.json'))['days'][0]==old['days'][0]
r={'source':os.environ['GITHUB_SHA'],'case':case,'terrain':meta['ShaCells'],'heat':meta['ShaHeat'],'seed':meta['seed'],'evolution':meta['evolution'],'placement':old['identicalBrushPlacementSHA'],'geometricCandidates':scope,'shippingCalibrationR239':case=='grass-u-default','arms':arms,'noProductionOrHardware':True};write(o/'result.json',r)
