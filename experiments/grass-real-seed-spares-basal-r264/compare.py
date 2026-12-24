"""Re-run the original unit/identity checks on new geometry. Never pool unrelated layouts."""
from pathlib import Path
from collections import Counter
import os,json,hashlib,re,sys
case,pp,oo=sys.argv[1:];o=Path(oo);p=Path(pp);D=9600
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout'];modes=['stock','same','near']
def read(p):return json.loads(p.read_bytes())
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(d):
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert (d/n).resolve().is_relative_to(d.resolve()) and sha(d/n)==h
if case=='summary':
 rows=[]
 for c in cases:
  z=p/('r264-'+c);seal(z);r=read(z/'result.json');assert r['source']==os.environ['GITHUB_SHA'] and r['case']==c;rows.append(r)
 assert len(set(r['terrain'] for r in rows))==4 and len(set(r['seed'] for r in rows))==4
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'cases':rows,'mapCount':4,'distinctTerrainShaCount':4,'targets':{m:[r['case'] for r in rows if r['arms'][m]['metric']['target']] for m in modes},'noProductionOrHardware':True});sys.exit()

assert case in cases;seal(p);hist=read(p/'result.json');old=read(p/'share.json')
assert (p/'source').read_text().splitlines()[0]==hist['source']=='858910951beebb6cde1c8bb04cebe96d4e3c6588' and hist['case']==case
assert old['opening']==read(o/'opening.json') and old['opening']['geometryScreen']==read(o/'geometry-screen.json') and len(old['originalParents'])==100
same=read(o/'stock.json');assert same.pop('r264')['mode']=='stock' and same==old
f=Path('.prior239/experiments/grass-historical-packet-transfer-r239/compare.py').read_text();sub='def audit(v,mode):'+f.split('def audit(v,mode):',1)[1].split('arms={',1)[0]
k='assert i+1==bed and n-n2==w-w2==1';e='assert e>=76 and len(ids)==4';assert sub.count(e)==sub.count(k)==1
exec(sub.replace(k,'assert i+1==bed and n-n2==1 and ((k in own_ids and w==w2==0) or (k not in own_ids and w-w2==1))').replace(e,"assert (e>=48 if ids[0] in first_genuine else e>=76) and len(ids)==4"))
arms={}
for m in modes:
 v=read(o/(m+'.json'));assert not v['untreated'] and v['r239']['mode']=='two' and v['r244']['mode']=='two' and v['r251']['mode']=='own' and v['r252']['mode']=='local' and v['r256']['mode']=='stuck' and v['r258']['mode']=='global' and v['r261']['mode']=='share' and v['r264']['mode']==m
 R=v['r239'];F=v['r251']['facts'];A={r[0]:r for r in R['quarterEvents']['stockWholePayments']};W={r[0]:r for r in v['r243']['settled']};assert len(A)==len(R['quarterEvents']['stockWholePayments'])==len(W)
 S={w[0]:w for w in v['newRealDirectSeeds']};G={w[1]:w for w in v['realGerminatedDirectChildren']};parent={w[0] for w in v['originalParents']}
 special=v['r261']['facts']['groups'];first_genuine=set();SE={};SH={};zp=set();groups0=0;parents0=set()
 for t,i,par,e,ids,h,energy in special:
  assert 48<=e<=100 and len(ids)==len(set(ids))==len(h)==len(energy)==4 and sum(energy)==e and min(energy)>=12 and max(energy)-min(energy)<=1
  assert sum(h)==1 and all(j in (0,1) for j in h) and ids[0] not in first_genuine and not set(ids)&SE.keys()
  assert [t,i,par,e,ids] in R['packets'] and [t,i,par,1,ids,h] in v['r243']['paid'];first_genuine.add(ids[0]);SE.update(zip(ids,energy));SH.update(zip(ids,h))
  if par in parent:
   groups0+=1;parents0.add(par);assert all(S[s][1:3]==[par,t] for s in ids);zp.update(ids)
 assert m!='standard' or not SE
 own_ids={r[1] for r in F['paid']};assert len(own_ids)==len(F['paid'])==v['r252']['facts']['acceptedDraws']
 for t,s,k,par,i,j,gw,lw,n,N,w,ww,e,top in F['paid']:assert A[s]==[s,k,t,i,j,n,N,w,ww] and W[s]==[s,k,t,gw,lw,n,N,w,ww] and n==N+1 and w==ww==0 and gw==lw==1 and e==SE.get(s,19)
 for s,k,t,gw,lw,n,N,w,ww in W.values():assert 0<=gw<=1 and (lw==gw+1 and w==ww+1 or s in own_ids) and n==N+1 and (s not in SH or gw==SH[s])
 packets={(t,par,tuple(ids)) for t,i,par,e,ids in R['packets']};hids=set()
 for t,i,par,w,ids,h in v['r243']['paid']:
  assert (t,par,tuple(ids)) in packets and sum(h)==w and (w==1 if ids[0] in first_genuine else w in (2,3)) and all(k in (0,1) for k in h) and all(k not in hids for k in ids);hids.update(ids)
 crowd=v['r256']['facts']['paid'];draws=v['r258']['facts']['attempts'];wins={q[1]:q for q in draws if q[10]==0};assert len(wins)==len(crowd)
 for t,s,owner,i,j,d,world,before,after,ch,r,post in draws:assert before!=after and 0<=r<ch and ch in (2,4) and i+1==j and 2<=d<=4 and before==world and post==(after if r==0 else world)
 assert v['r258']['facts']['lastPrivate'] is None
 for arr,sibs in crowd:
  t,s,k,par,i,j,d,n,N,w,ww,pre,post=arr;dr=wins[s];assert A[s]==[s,k,t,i,j,n,N,w,ww] and n==N+1 and w==ww+1 and len(sibs)==d-1 and len({q[2] for q in sibs})==len(sibs) and dr[:7]==[t,s,par,i,j,d,pre] and dr[-1]==post
  if par in parent:assert S[s][1]==par and G[s][:3]==[k,s,t]
 metric=audit(v,v['r239']['mode']);ds=v['r244']['days'];q=R['days'];assert len(ds)==57 and all(x['tick']==y['tick'] and x['meals'][:3]==y['typedMeals'][:3] for x,y in zip(ds,v['days']))
 meals={};energy={}
 for lo,hi in [(1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)]:
  a,b=ds[lo-1],ds[hi];tiny=q[hi]['actual']['actualEaten']-q[lo-1]['actual']['actualEaten'];coarse=sum(b['calories'][:4])-sum(a['calories'][:4]);w=f'{lo}-{hi}'
  energy[w]=coarse+7*tiny;meals[w]={'coarseEnergy':coarse,'physicalTinyEaten':tiny,'leafMeals':b['meals'][0]-a['meals'][0],'actualMiteBirths':v['days'][hi]['miteBirths']-v['days'][lo-1]['miteBirths'],'miteArrivalsNotBirths':v['days'][hi]['arrivalsNotBirths'][5]-v['days'][lo-1]['arrivalsNotBirths'][5]}

 n0=len(zp);sg=set(G)&zp
 assert len(zp)==4*groups0 and sum(SH[s] for s in zp)==groups0
 ms={'packagesAll':len(special),'packagesF0':groups0,'differentMothers':len(parents0),'trueSeedsF0':n0,'energyF0':sum(SE[s] for s in zp),'waterF0':sum(SH[s] for s in zp),'actuallyEatenF0':sum(bool(S[s][3] and S[s][3][1]=='Eaten') for s in zp),'stillSeedsF0':sum(S[s][3] is None for s in zp),'directGerminated':len(sg),'root7':sum(bool(G[s][4] and G[s][4][0]) for s in sg),'edible7':sum(bool(G[s][4] and G[s][4][1]) for s in sg),'stillPlantEnd':sum(G[s][3] is None for s in sg),'seedFates':dict(Counter('living' if S[s][3] is None else S[s][3][1] for s in zp))}
 arms[m]={'metric':metric,'inclusiveFood':energy,'realTransactions':meals,'g1AliveEnd':sum(w[3] is None for w in G.values()),'paid':ms,'miteEnd':v['days'][-1]['mites']}
 if m=='stock':
  oldrow=hist['arms']['share']
  for k in ('metric','inclusiveFood','realTransactions','g1AliveEnd','miteEnd'):assert arms[m][k]==oldrow[k]
 facts=v['r264']['facts'];rows=facts['rootAndGrain'];assert len(rows)<=facts['opportunities'];paid=[];seen={};offspring={x[0]:x for x in G.values()};consumed={q[1]:(q[0],q[2]) for q in v['r256']['facts']['eaten']};phys=R['quarterEvents']
 for t,plant,mite,seed,owner,mi,j,k,pe,me,after,did,born,bed,gt,gw in rows:
  h=450;assert abs(mi//h-k//h)+abs(mi%h-k%h)==1 and max(abs(mi//h-j//h),abs(mi%h-j%h))==1 and pe<46 and 73<=me<=79 and bed in (22,23) and gt<=t and gw in (0,1) and did==int(m=='near' or m=='same' and j==k) and after==me+7*did
  if did:
   assert consumed[seed]==(t,owner) and seed not in seen;seen[seed]=t;paid.append((t,plant,seed,j==k))
  if plant in offspring:
   x=offspring[plant];assert x[2]<=t and (x[3] is None or t<=x[3][0])
  if seed in S and did:assert S[seed][1]==owner and S[seed][3]==[t,'Eaten']
 touched=set(a[1] for a in paid)&offspring.keys()
 arms[m]['substitution']={'eligibleDestructiveRootVisits':facts['opportunities'],'reachableGrains':len(rows),'realMeals':len(paid),'inSameTile':sum(a[3] for a in paid),'differentRoots':len({a[1] for a in paid}),'F0Roots':len(set(a[1] for a in paid)&parent),'G1Roots':len(touched),'G1Edible7':sum(bool(offspring[k][4] and offspring[k][4][1]) for k in touched),'G1AliveEnd':sum(offspring[k][3] is None for k in touched),'G1WasSparedBeforeDay7AndEdible7':sum(bool(offspring[k][4] and offspring[k][4][1]) and any(a[1]==k and a[0]<=offspring[k][2]+7*D for a in paid) for k in touched)}
 assert v['days'][0]==old['days'][0]
meta=old['opening'];write(o/'result.json',{'source':os.environ['GITHUB_SHA'],'case':case,'terrain':meta['ShaCells'],'heat':meta['ShaHeat'],'evolution':meta['evolution'],'seed':meta['seed'],'arms':arms,'published':hist['published'],'noProductionOrHardware':True})
