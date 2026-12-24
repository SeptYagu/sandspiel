"""Sanity, original-state parity, mass conservation, real lifecycle, accessible food, and no hidden pooling."""
from pathlib import Path
from collections import Counter
import hashlib,json,os,re,sys
case,pp,oo=sys.argv[1:];p=Path(pp);o=Path(oo);D=9600
cases=['lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout']
def read(p):return json.loads(p.read_bytes())
def digest(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def seal(p):
 seen={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in seen and (p/n).resolve().is_relative_to(p.resolve()) and digest(p/n)==h;seen[n]=h
 return seen
def write(p,v):p.write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
if case=='historical':
 seal(p);extract=lambda f:[json.loads(l.split('R95_DAYS ',1)[1]) for l in f.read_text().splitlines() if 'R95_DAYS {' in l]
 a,b=extract(p/'native.log'),extract(o/'historical-r95.log');assert a==b and len(a)==1 and a[0]['founders']==100 and a[0]['normalAge']
 assert a[0]['days'][-1]['seeds']==1162;assert (p/'root-stages.json').read_bytes()==(o/'r95-historical-root-stages.json').read_bytes()
 write(o/'historical-r95-parity.json',{'source':'a62f7bfcad9c9d8728bb6f0b67302100f7f07fec','sourceRun':51075339034,'allHistoricalDailyStatesAndLineagesEqual':True,'historicalRealSpringDirect':1162,'stageReceiptSHA':digest(p/'root-stages.json')});sys.exit()
if case=='summary':
 rows=[]
 for c in cases:
  z=p/('r239-'+c);m=seal(z);assert all(s+'.json' in m for s in ['base','crown','lateral','result'])
  v=read(z/'result.json');assert v['case']==c and v['source']==os.environ['GITHUB_SHA'];rows.append(v)
 assert rows[0]['historicalReproduced']
 eligible=[r for r in rows if r['positive']];four=all(r['lateral']['target'] for r in rows)
 stable=len({r['case'].split('-')[0] for r in eligible})==2 and not any(r['regressions'] for r in rows)
 label='INDEPENDENT_REPLICATION_REQUIRED' if stable else 'HISTORICAL_PACKET_TRANSFER_NOT_ADMITTED'
 write(o/'summary.json',{'source':os.environ['GITHUB_SHA'],'status':label,'passed':len(eligible),'allFourNormalHundredReach1000':four,'rows':rows,'noProductionOrHardware':True});sys.exit()
assert case in cases;old=read(p/'native.json');m=seal(p);assert (p/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
base=read(o/'base.json');r=base.pop('r239');assert old==base and old['untreated'];base['r239']=r
def audit(v,mode):
 x=v['r239'];assert x['mode']==mode and v['normalAge'] and v['untreated']==(mode=='base')
 init={q[0]:q for q in v['initialSeeds']};M={q[0]:q for q in v['originalParents']};S={q[0]:q for q in v['newRealDirectSeeds']};G={q[1]:q for q in v['realGerminatedDirectChildren']}
 assert len(init)==100 and len(M)==len({q[1] for q in M.values()}) and len(S)==len(v['newRealDirectSeeds']) and len(G)==len(v['realGerminatedDirectChildren'])==len({g[0] for g in G.values()})
 assert all(init[v[1]][2]==[v[2],'Germinated'] for v in M.values());assert all(o in M and M[o][2]<=t and (not M[o][3] or t<=M[o][3][0]) for k,o,t,end in S.values())
 for k,g in G.items():
  assert S[k][3]==[g[2],'Germinated']
  if g[4]:
   rt,food,t=g[4];assert (not food or rt) and 7*D<=t-g[2]<8*D
 assert v['budget']==old['budget'] and v['opening']==old['opening'] and v['identicalBrushPlacementSHA']==old['identicalBrushPlacementSHA'] and v['days'][0]==old['days'][0]
 assert [[z[0],z[1]] for z in v['initialSeeds']]==[[z[0],z[1]] for z in old['initialSeeds']]
 assert len(v['days'])==len(x['days'])==57
 for j,(d,pay) in enumerate(zip(v['days'],x['days'])):
  assert d['day']==pay['day']==j and d['tick']==pay['tick']==v['days'][0]['tick']+j*D
  assert pay['totalWQ']==[v['budget'][0],4*v['budget'][1]]
  co=pay['coarse'];layer=pay['layerOnly'];assert co==[sum(d['water']),sum(d['minerals'])]
  assert [co[0]+layer[0],4*co[1]+layer[1]]==pay['totalWQ'] and min(layer)>=0 and re.fullmatch('[0-9a-f]{64}',pay['physical'])
  assert layer[1]==pay['actual']['quarterInLayer']
  if mode=='base':assert layer==[0,0] and pay['actual']['batch']==0
 batches=x['packets'];J=set();directSmall=set()
 for t,i,parent,e,ids in batches:
  assert e>=76 and len(ids)==4 and len(set(ids))==4 and not J.intersection(ids);J.update(ids)
  if parent in M:
   assert all(S[k][1:3]==[parent,t] for k in ids);directSmall.update(ids)
 assert len(J)==4*len(batches)==x['days'][-1]['actual']['realBirths'] and directSmall==set(S)&J
 qe=x['quarterEvents']; rooted={z[0]:z for z in qe['roots']};full={z[0]:z for z in qe['grownFull']};settled={z[0]:z for z in qe['stockWholePayments']}
 assert not set(rooted)&set(settled) and set(rooted)|set(settled)<=J
 if mode!='lateral':assert not rooted and not full
 for k,d in rooted.items():
  sid,pid,t,i,bed,w,n,old_n=d;assert i+1==bed and w-n==1
  if k in directSmall:assert G[k][:3]==[pid,k,t]
 for k,d in settled.items():
  sid,pid,t,i,bed,n,n2,w,w2=d;assert i+1==bed and n-n2==w-w2==1
  if k in directSmall:assert G[k][:3]==[pid,k,t]
 for pid,k,born,t,i,bed,n,n2,stamp in full.values():
  assert k in rooted and rooted[k][1:3]==[pid,born] and born<=t and bed==i+1 and n-n2==1
 for pid,k,born,t,src,dst,bed,n,n2,ow,nw,count in qe['actualLateral']:
  assert pid in full and full[pid][:4]==[pid,k,born,t] and abs(src-dst)==450 and bed==dst+1 and n-n2==1 and count>=2
 assert {k for k in directSmall if k in G}==directSmall&(set(rooted)|set(settled))
 if mode=='base':assert not J
 def seven(k,j):return bool(G[k][4] and G[k][4][j])
 def eaten(ds):return sum(bool(S[k][3] and S[k][3][1]=='Eaten') for k in ds)
 windows={}
 for lo,hi in ((15,28),(29,42),(43,56),(15,56)):
  a,b=v['days'][lo-1],v['days'][hi];oldSmall=x['days'][lo-1]['actual']['actualEaten'];newSmall=x['days'][hi]['actual']['actualEaten']
  windows[f'{lo}-{hi}']={'leafMeals':b['typedMeals'][0]-a['typedMeals'][0],'wholeSeedMeals':b['typedMeals'][1]-a['typedMeals'][1],'independentTinyBites':newSmall-oldSmall,'miteBirths':b['miteBirths']-a['miteBirths'],**{r:sum(z[r] for z in v['days'][lo:hi+1]) for r in ['foliage','fungi','wetFertileSurface']}}
  # A tiny body is 1/4 of the modeled mineral mass and is never reported as a full-sized meal.
  windows[f'{lo}-{hi}']['fullSeedEquivalentQ']=4*windows[f'{lo}-{hi}']['wholeSeedMeals']+windows[f'{lo}-{hi}']['independentTinyBites']
 complete=sum(q[3] is not None for q in M.values());lifetime=sum((q[3][0] if q[3] else v['days'][-1]['tick'])-q[2] for q in M.values());sg=directSmall&G.keys();wg=G.keys()-directSmall
 return {'parents':len(M),'complete':complete,'target':len(M)==complete==100 and len(S)>=1000,'direct':len(S),'directWhole':len(S)-len(directSmall),'directSmall':len(directSmall),'lateDirect':sum(t-M[p][2]>=7*D for k,p,t,z in S.values()),'reachedTen':sum(n>=10 for n in Counter(s[1] for s in S.values()).values()),'lifetimeTicks':lifetime,'germs':len(G),'rooted7':sum(seven(k,0) for k in G),'edible7':sum(seven(k,1) for k in G),'smallGerms':len(sg),'wholeGerms':len(wg),'smallEdible7':sum(seven(k,1) for k in sg),'wholeEdible7':sum(seven(k,1) for k in wg),'smallEaten':eaten(directSmall),'wholeEaten':eaten(set(S)-directSmall),'directSmallMicro':len(directSmall&set(rooted)),'laterCoarseForDirectMicro':sum(q[1] in directSmall for q in full.values()),'sideCoarseForDirectMicro':sum(q[1] in directSmall for q in qe['actualLateral']),'windows':windows}
arms={s:audit(base if s=='base' else read(o/(s+'.json')),s) for s in ['base','crown','lateral']}
a,b=arms['base'],arms['lateral'];reg=[]
if a['complete']!=100 or b['complete']!=100:reg.append(['complete',a['complete'],b['complete']])
for key in ['direct','germs','rooted7','edible7','lifetimeTicks']:
 if b[key]<a[key]:reg.append([key,a[key],b[key]])
for w,A in a['windows'].items():
 B=b['windows'][w]
 for key in ['leafMeals','fullSeedEquivalentQ','miteBirths','foliage','fungi','wetFertileSurface']:
  ov,nv=A[key],B[key]
  if (key in ['leafMeals','fullSeedEquivalentQ','miteBirths'] and nv<ov) or (key in ['foliage','fungi','wetFertileSurface'] and nv*5<ov*4 and ov-nv>32):reg.append([w,key,ov,nv])
hist=(o/'historical-r95-parity.json').is_file()
if case=='lake-s-default':assert hist
write(o/'result.json',{'case':case,'source':os.environ['GITHUB_SHA'],'historicalReproduced':hist,'archivedR210':m['native.json'],**arms,'positive':b['direct']>a['direct'] and b['lateDirect']>=a['lateDirect'] and b['directSmall']>0 and b['smallEdible7']>0 and not reg,'regressions':reg})
