"""Check raw paired panel outputs, not a modeled substitute. No sampling beyond the fixed panel."""
import collections,csv,hashlib,itertools,json,struct,sys
from pathlib import Path
NAMES=('Seed','Plant','Fungus','TreeSeed','TreeStem','Mite','Predator')
C=collections.Counter
F=struct.Struct('<24i')
def ck(a,m):
 if not a: raise ValueError(str(m))
def load(p):return json.loads(p.read_bytes())
def jl(p):return [json.loads(x) for x in p.read_bytes().splitlines()]
def ticks(s):return range(96000*s,96000*s+76801,1200)
def worlds():
 return itertools.product((17040001,17040002),(1,3),('mixed','forest'),(False,True))
def dir_(a,d,s):return a/f'dev-{d}-s{s}'
def tag(h,o):return f'{h}-{str(o).lower()}'
def file(d,kind,h,o,t):
 return d/(f'{kind}-{tag(h,o)}-{t:06}.'+('json' if kind=='id' else 'bin'))
def parts(b):
 ret=[];i=0
 for k in range(14):
  n=struct.unpack_from('<I',b,i)[0];i+=4
  ck(i+n<=len(b),'field truncation');ret.append(b[i:i+n]);i+=n
 ck(i==len(b),'trailing data')
 return ret
def words(b):return struct.unpack('<'+'I'*(len(b)//4),b)
def twins(a,b,receipt,previous):
 # Check event observer has zero effect on all 14 actual fields, all identities and all original endpoints.
 ck((a.name,b.name) in (('A','Aobs'),('B','Bobs')) and a.parent==b.parent==receipt.parent and receipt.name==a.name+'-observer-neutral.json' and isinstance(previous,str) and len(previous)==64,'invalid twin receipt input')
 count=0;endpoints=0;data=hashlib.sha256()
 def bind(d,s,h,o,t,name,blob):
  meta=json.dumps([d,s,h,o,t,name,len(blob)],separators=(',',':')).encode('ascii')
  data.update(struct.pack('<I',len(meta))+meta+hashlib.sha256(blob).digest())
 for d,s,h,o in worlds():
  da=dir_(a,d,s);db=dir_(b,d,s)
  for t in ticks(s):
   for k in ('raw','id'):
    p=file(da,k,h,o,t);blob=p.read_bytes();ck(blob==(db/p.name).read_bytes(),('twin divergence',a.name,p.name));bind(d,s,h,o,t,k,blob);count+=1
  p=da/f'fungi-{h}.jsonl';blob=p.read_bytes();ck(blob==(db/p.name).read_bytes(),('twin endpoints',a.name,p))
  sub=[r for r in jl(p) if r['noExpiry'] is o];ck(len(sub)==len({r['id'] for r in sub})==4,'four F0 enforced');endpoints+=len(sub)
  bind(d,s,h,o,None,'F0-jsonl-both-ages',blob)
 ck(count==2080 and endpoints==64,'incomplete checkpoint or founder coverage')
 with receipt.open('x') as fd:json.dump(dict(passed=True,plain=a.name,observed=b.name,stateFiles=1040,identityFiles=1040,originalFounders=endpoints,pairedBytesDigest=data.hexdigest(),previous=previous),fd,sort_keys=True)
 print('PASS',a.name,'observer neutrality, 1040 state + 1040 identity checkpoints, 64 F0')
def event_rows(p):
 with p.open('rb') as f:
  while chunk:=f.read(F.size*2048):
   ck(len(chunk)%F.size==0,'partial event')
   yield from F.iter_unpack(chunk)
def current(raw,ids):
 cell=raw[1];pos=ids['positions'];ck(len(cell)==len(pos)*4,'grid')
 tot=C()
 for i,id in enumerate(pos):
  if cell[4*i]==18:
   ck(id is not None and ids['records'][id]['species']=='Fungus','untracked fungus')
   tot[id]+=cell[4*i+1]
 return tot
def census(records,n0,start):
 groups={}
 for species in NAMES:
  selected=[(i,r) for i,r in enumerate(records) if r['species']==species]
  f0=[r for i,r in selected if i<n0 and r['parent'] is None and not r['arrival'] and r['birth']==start]
  kids=[];germ=[];arr=[]
  for i,r in selected:
   if i<n0:continue
   pid=r['parent']
   if pid is None:
    if r['arrival']:arr.append(r)
   else:
    ps=records[pid]['species']
    if (ps,species) in (('Seed','Plant'),('TreeSeed','TreeStem')):germ.append(r)
    else:kids.append(r)
  living=lambda rows:sum(r['finish'] is None for r in rows)
  groups[species]=dict(initial=len(f0),initialSurviving=living(f0),
    f0RestrictedTicks=sum((r['finish'][0] if r['finish'] else start+76800)-start for r in f0),
    independentBirths=len(kids),independentStillAlive=living(kids),
    independentAtLeastOneDay=sum((r['finish'][0] if r['finish'] else start+76800)-r['birth']>=9600 for r in kids),germinated=len(germ),seedlingStillAlive=living(germ),
    spontaneousArrivals=len(arr),unparentedOther=sum(i>=n0 and r['parent'] is None and not r['arrival'] for i,r in selected),
    finalLiving=living([r for _,r in selected]))
 return groups
def analyze(d,s,h,o,v):
 start=96000*s;end=start+76800;tup=tag(h,o);dk=dir_(v,d,s)
 fields=lambda t:parts(file(dk,'raw',h,o,t).read_bytes())
 ids=lambda t:load(file(dk,'id',h,o,t))
 first=fields(start);final=fields(end);initial=ids(start);identity=ids(end)
 rows=[x for x in jl(dk/f'fungi-{h}.jsonl') if x['noExpiry']==o]
 ck(len(rows)==4 and len({r['id'] for r in rows})==4 and all(r['birthTick']==start and r['sharedBed'] and r['designMeanTicks']*6==39600*5 for r in rows),'wrong F0')
 resource=words(first[9])[25:27];ck(len(resource)==2,'resource field')
 for t in ticks(s):
  raw=fields(t);ck((words(raw[0])[2]==t and words(raw[9])[25:27]==resource),'resource drift/wrong time')
 ck(all(r['waterMinerals']==list(resource) for r in rows),'endpoint resource drift')
 ledger=current(first,initial);finalledger=current(final,identity)
 by=collections.defaultdict(C);last={};coldFirst={};intervals=collections.defaultdict(list);classes=C();coverage=C();after=collections.defaultdict(C)
 E=dk/f'events-{tup}.bin'
 stride=32 if v.name.startswith('A') else 64
 for row in event_rows(E):
  kind,t,i,id=row[:4];ck(start<=t<=end and id>=0 and 0<=i<len(initial['positions']),'invalid event')
  b=by[id]
  if kind==1:
   temp,wet,suitable,gen,old,pre,scheduled,paid,wg,lg,spend,post,flags,wt_end,hb,q=row[4:20]
   ck(q==t//8+i and -12<=temp<=55 and suitable==int(3<=temp<=42 or (1<=temp<=2 and hb==0)),('suitability',row))
   mode=('coldWet' if wet else 'coldDry') if not suitable and temp<3 else 'hot' if not suitable else 'active' if wet else 'suitableDry'
   expected={'coldWet':int(q%stride==0),'coldDry':int(q%stride==0),'hot':2,'active':int(not gen or q%2==0)+old,'suitableDry':int(q%(48 if gen else 24)==0)}[mode]
   ck(scheduled==expected and paid==min(min(pre,100),scheduled) and post==min(pre,100)-paid+wg+lg-spend,('unattributed debit',row))
   ck(not ((wg>0 and not flags&4) or (lg>0 and not flags&32)) and (not flags&4 or (flags&3)==3) and (not flags&32 or (flags&24)==24),'unexplained food')
   ck(mode=='active' or not (flags or wg or lg or spend),'dormancy gained food/growth')
   cls=f'{mode}/q{q%64}';classes[cls+'/eligible']+=1;classes[cls+'/scheduled']+=scheduled;classes[cls+'/paid']+=paid
   coverage[f'T{temp}/blocker{hb}']+=1;b[mode+'Dispatches']+=1;b[mode+'Scheduled']+=scheduled;b[mode+'Paid']+=paid
   if mode.startswith('cold') and q%64==32 and pre: coldFirst.setdefault(id,t)
   for bit,k in [(1,'woodContact'),(2,'woodRollHit'),(4,'woodMeal'),(8,'litterContact'),(16,'litterRollHit'),(32,'litterMeal')]:b[k]+=bool(flags&bit)
   for k,val in [('woodGain',wg),('litterGain',lg),('paid',paid),('growthDebits',spend),('clampLoss',max(0,pre-100))]:b[k]+=val
   if flags&(4|32):
    if id in last:intervals[id].append(t-last[id])
    last[id]=t;after[id].clear()
   else:after[id][mode]+=1;after[id][mode+'Paid']+=paid
   if wg+lg:b['lastRetainedMealTick']=t
   if (wg+lg) and id in coldFirst and t>coldFirst[id]:b['retainedMealsAfterFirstDifferentiableCold']+=1
   ledger[id]+=wg+lg-paid-spend-max(0,pre-100)
  elif kind==2:
   j,child,grant,fee=row[4:8];ck((grant,fee) in ((20,10),(30,20)) and child>=0,'starter')
   ledger[child]+=grant;by[child]['sameIDStarterCredits' if child==id else 'independentStarterCredits']+=grant
   b['sameIDGrowth' if child==id else 'independentChild']+=1;b['lastActualGrowthTick']=t
   if id in coldFirst and t>coldFirst[id]:b['growthAfterFirstDifferentiableCold']+=1
  elif kind==3:
   reserve,reason=row[4:6];ledger[id]-=reserve;b['terminalOrFragmentLoss']+=reserve;b['removedFragments']+=1;b['removeCause'+str(reason)]+=1
  elif kind==4:ledger[id]+=row[4];b['arrivalCredit']+=row[4]
  elif kind==5:coverage['early'+str(row[5])]+=1;ck(row[5] in (1,2,3,4),'early event')
  else:raise ValueError('unknown event')
 ck(all(ledger[k]==finalledger[k] for k in set(ledger)|set(finalledger)),('unreconciled energy',v.name,d,s,h,o,[(k,ledger[k],finalledger[k]) for k in ledger if ledger[k]!=finalledger[k]][:6]))
 individuals=[]
 for r in rows:
  id=r['id'];T=r['observedTicks'];finish=identity['records'][id]['finish'];ck(0<=T<=76800 and r['censored']==(finish is None) and (T==76800 if finish is None else finish==[start+T,r['cause']]),'wrong censor/death')
  gaps=intervals[id]
  individuals.append(dict(id=id,ticks=T,censored=r['censored'],cause=r['cause'],origin=dict(r['founderOrigin'])[id],endTick=start+T,
    firstDifferentiableCold=coldFirst.get(id),lastMealTick=last.get(id),postLastMealTicks=(start+T-last[id]) if id in last else None,
    noMealEver=id not in last,tailDispatches=after[id],intervalCount=len(gaps),sumInterMealTicks=sum(gaps),maxInterMealTicks=max(gaps,default=None),energy=by[id],liveEndReserve=finalledger[id]))
 return dict(seed=d,season=s,habitat=h,ageOff=o,F0=individuals,censored=sum(x['censored'] for x in individuals),
   sumRestrictedTicks=sum(x['ticks'] for x in individuals),resources=resource,census=census(identity['records'],len(initial['records']),start),
   phase=classes,coverage=coverage,grassStart=words(first[13]),grassEnd=words(final[13]),lastTick=end)
def compare(ev):
 summary={'source':'bbc2915cba0352db5eca21be1ba0c001f3d6d919','stopAt':76800,'allWorlds':[],'calibratedBoundariesOnly':True,'physical':False,'public':False}
 digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
 prior=ev/'parity.json';neutral={}
 for arm in ('A','B'):
  current=ev/(arm+'-observer-neutral.json');rec=load(current)
  ck(rec.get('passed') is True and rec.get('plain')==arm and rec.get('observed')==arm+'obs' and rec.get('stateFiles')==rec.get('identityFiles')==1040 and rec.get('originalFounders')==64 and rec.get('previous')==digest(prior) and len(rec.get('pairedBytesDigest',''))==64,'missing, mismatched or unchained twin receipt: '+arm)
  neutral[arm]=digest(current);prior=current
 summary['observerParityReceiptHashes']=neutral
 for d,s,h,o in worlds():
  a,b=(dir_(ev/k,d,s) for k in ('Aobs','Bobs'));start=96000*s;tup=tag(h,o)
  aa,bb=(analyze(d,s,h,o,ev/k) for k in ('Aobs','Bobs'))
  ck(aa['resources']==bb['resources'],'changed resource budget')
  erows=lambda z:event_rows(z/f'events-{tup}.bin')
  witness=None
  for x,y in itertools.zip_longest(erows(a),erows(b)):
   if x==y:continue
   ck(x is not None and y is not None and x[0]==y[0]==1 and x[:10]==y[:10] and x[12:15]==y[12:15] and x[16:]==y[16:],'first observation difference not isolated to cold debit')
   ck(x[4]<3 and not x[6] and x[19]%64==32 and x[10]==1 and y[10]==0,'wrong first phase')
   if x[11]==y[11]==0 and x[15]==y[15]:continue
   ck(x[11]==1 and y[11]==0 and y[15]==x[15]+1,'first actual reserve difference unexplained')
   witness=dict(tick=x[1],cell=x[2],individual=x[3],temperature=x[4],water=x[5],qMod64=x[19]%64,A=list(x),B=list(y));break
  changed=None
  for t in ticks(s):
   eq=all(file(a,k,h,o,t).read_bytes()==file(b,k,h,o,t).read_bytes() for k in ('raw','id'))
   if not eq and changed is None:changed=t
   if t==start or witness is None or t<witness['tick']:ck(eq,'raw divergence without changed eligible payment')
  pk=['initialSurviving','f0RestrictedTicks','independentBirths','independentStillAlive','independentAtLeastOneDay','germinated','seedlingStillAlive','finalLiving','spontaneousArrivals']
  changes={sp:{k:bb['census'][sp][k]-aa['census'][sp][k] for k in pk} for sp in NAMES}
  adverse=[(sp,k,n) for sp,vals in changes.items() for k,n in vals.items() if n<0 and k!='spontaneousArrivals']
  delta=bb['sumRestrictedTicks']-aa['sumRestrictedTicks']
  deltaDay=delta/(4*9600)
  for out in (aa,bb):
   out['days']=out['sumRestrictedTicks']/(4*9600);out['estimator']='day8 restricted mean (lower bound on final mean)' if out['censored'] else 'complete initial-cohort mean'
  # Require post-exposure retained feeding/growth on an individual that actually lived longer before declaring viable recovery.
  ck([(q['id'],q['origin']) for q in aa['F0']]==[(q['id'],q['origin']) for q in bb['F0']],'mismatched F0')
  gained=[(p,q) for p,q in zip(aa['F0'],bb['F0']) if p['ticks']<q['ticks']]
  recovered=any(q['firstDifferentiableCold'] is not None and max(q['energy']['lastRetainedMealTick'],q['energy']['lastActualGrowthTick'])>max(p['endTick'],q['firstDifferentiableCold']) for p,q in gained)
  left=dict(A=aa,B=bb,deltaMeanDays=deltaDay,deltaSumRestrictedTicks=delta,firstChangedPayment=witness,firstChangedCheckpoint=changed,
    populationChanges=changes,adverseSignals=adverse,improvedFounderResumedActivity=recovered,extensionReview=bool(delta>0 and (aa['censored'] or bb['censored'] or not recovered)))
  summary['allWorlds'].append(left)
 primary=[r for r in summary['allWorlds'] if r['A']['season']==3 and r['A']['habitat']=='forest' and r['A']['ageOff']]
 ck(len(primary)==2,'primary independent unit = seed, not individual')
 summary['primaryMeanDayChangesBySeed']={r['A']['seed']:r['deltaMeanDays'] for r in primary}
 summary['equalSeedWeightedPooledDeltaDays']=sum(r['deltaMeanDays'] for r in primary)/2
 summary['incrementalPanelSignal']=all(r['deltaSumRestrictedTicks']>=0 for r in primary) and any(r['deltaSumRestrictedTicks']>0 for r in primary)
 summary['adverseWorldOrCensoring']=any(r['adverseSignals'] or r['extensionReview'] or r['deltaSumRestrictedTicks']<0 for r in summary['allWorlds'])
 summary['promotionDecision']='none; report effects AND losses; guarded or unvisited conditions require review; no automatic extension or deployment'
 with (ev/'pair-report.json').open('x') as fd:json.dump(summary,fd,indent=1)
if __name__=='__main__':
 if sys.argv[1]=='twins':twins(*map(Path,sys.argv[2:5]),sys.argv[5])
 elif sys.argv[1]=='paired':compare(Path(sys.argv[2]))
 else:raise ValueError('unknown comparison')
