from pathlib import Path
from collections import Counter
import os,json,hashlib,re,sys
case,pp,oo=sys.argv[1:];o=Path(oo);p=Path(pp);D=9600
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout']
def read(p):return json.loads(p.read_bytes())
def write(p,x):p.write_text(json.dumps(x,sort_keys=True,indent=2)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(d):
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert (d/n).resolve().is_relative_to(d.resolve()) and sha(d/n)==h
if case=='summary':
 rows=[]
 for c in cases:
  k=p/('r260b-'+c);seal(k);r=read(k/'result.json');assert r['case']==c and r['source']==os.environ['GITHUB_SHA'];rows.append(r)
 assert len({r['terrain'] for r in rows})==4
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'rows':rows,'newActualPaid':sum(r['arms']['residue']['recycled']['count'] for r in rows),'noProductionOrHardware':True});sys.exit()
assert case in cases;seal(p);hist=read(p/'result.json');old=read(p/'crowd.json')
assert (p/'source').read_text().splitlines()[0]==hist['source']=='c3b520de05b51662b4a6b60e9843114d9cc4e216' and hist['case']==case
assert old['opening']==read(o/'opening.json') and old['opening']['geometryScreen']==read(o/'geometry-screen.json') and len(old['originalParents'])==100
stand=read(o/'standard.json');drop=stand.pop('r260');assert stand==old and drop['mode']=='standard' and not drop['facts']['paid']
f=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text();src='def audit(v,mode):'+f.split('def audit(v,mode):',1)[1].split('arms={',1)[0]
anchor='assert i+1==bed and n-n2==w-w2==1';assert src.count(anchor)==1
exec(src.replace(anchor,'assert i+1==bed and ((k in husk_ids and n==n2==0) or (k not in husk_ids and n-n2==1)) and ((k in own_ids and w==w2==0) or (k not in own_ids and w-w2==1))'))
arms={}
for m in ('standard','residue'):
 v=read(o/(m+'.json'));F=v['r260']['facts'];assert v['r260']['mode']==m
 P={r[0] for r in v['originalParents']};G={r[1]:r for r in v['realGerminatedDirectChildren']};S={r[0]:r for r in v['newRealDirectSeeds']};R=v['r239'];A={r[0]:r for r in R['quarterEvents']['stockWholePayments']};W={r[0]:r for r in v['r243']['settled']}
 own_ids={r[1] for r in v['r251']['facts']['paid']};husk_ids={r[1] for r,q in F['paid']};assert len(husk_ids)==len(F['paid']) and not own_ids&husk_ids and len(own_ids)==v['r252']['facts']['acceptedDraws']
 first={r[1]:r for r in F['firstWetDepletedSingleton']};assert len(first)==len(F['firstWetDepletedSingleton']);root7=leaf7=alive=F0=0;allquarters=0
 for row,debits in F['paid']:
  t,s,k,par,px,py,i,j,n,N,w,Z,gw,lw,e,temp=row;assert m=='residue' and s in first and first[s][0]<=t and first[s][2]==par and i+1==j and (px//2)*450+py//2==i and py%2==1
  assert [n,N]==[0,0] and w==Z+1 and lw==gw+1 and e==19 and temp>0 and A[s]==[s,k,t,i,j,n,N,w,Z] and W[s]==[s,k,t,gw,lw,n,N,w,Z]
  assert len({(u,v) for u,v,*_ in debits})==len(debits) and sum(q-Q for u,v,q,Q,pw,aw in debits)==3
  for u,vv,q,Q,pw,aw in debits:assert q>0 and Q==0 and pw==aw and (u//2)*450+vv//2 in (i,j)
  allquarters+=sum(q-Q for u,vv,q,Q,pw,aw in debits)+1
  if par in P:
   assert S[s][1]==par and G[s][:3]==[k,s,t];F0+=1;z=G[s];root7+=bool(z[4] and z[4][0]);leaf7+=bool(z[4] and z[4][1]);alive+=z[3] is None
 assert len(A)==len(R['quarterEvents']['stockWholePayments'])==len(W) and allquarters==4*len(husk_ids)
 for sid,(s,k,t,gw,lw,n,N,w,Z) in W.items():assert (n==N==0 if sid in husk_ids else n==N+1) and (w==Z==0 and gw==lw==1 if sid in own_ids else w==Z+1 and lw==gw+1)
 metric=audit(v,v['r239']['mode']);assert v['r239']['mode']=='two' and v['r251']['mode']=='own' and v['r252']['mode']=='local' and v['r256']['mode']=='stuck' and v['r258']['mode']=='global'
 if m=='standard':assert metric==hist['arms']['crowd']['metric']
 intervals={};ds=v['r244']['days'];qs=R['days']
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  a,b=ds[lo-1],ds[hi];tiny=qs[hi]['actual']['actualEaten']-qs[lo-1]['actual']['actualEaten'];en=sum(b['calories'][:4])-sum(a['calories'][:4])+7*tiny
  intervals[f'{lo}-{hi}']=[en,b['meals'][0]-a['meals'][0],v['days'][hi]['miteBirths']-v['days'][lo-1]['miteBirths'],v['days'][hi]['arrivalsNotBirths'][5]-v['days'][lo-1]['arrivalsNotBirths'][5]]
  if m=='standard':
   h=hist['arms']['crowd'];wd=f'{lo}-{hi}';q=h['realTransactions'][wd];assert intervals[wd]==[h['inclusiveFood'][wd],q['leafMeals'],q['actualMiteBirths'],q['miteArrivalsNotBirths']]
 arms[m]={'metrics':metric,'windowsFoodLeafBirthArrival':intervals,'finalG1':sum(q[3] is None for q in G.values()),'recycled':{'count':len(husk_ids),'F0':F0,'own7Root':root7,'own7Edible':leaf7,'finalF0G1':alive,'structuralQuarters':allquarters,'firstEligibleDistinct':len(first),'firstShellLoads':dict(Counter(q[5] for q in first.values()))}}
write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'terrain':hist['terrain'],'evolution':hist['evolution'],'arms':arms,'published':hist['arms']['stock'],'noProductionOrHardware':True})
