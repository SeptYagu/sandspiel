"""Actual 2x2 earlier spare mineral funding and finite lower debit, with immutable ordinary controls."""
from pathlib import Path
import hashlib,json,sys,collections,os
P=Path(__file__).resolve().parent;root=P.parent/'mite-f0-diet-producer-r307'/'review.py'
orig=root.read_bytes();assert hashlib.sha1(b'blob '+str(len(orig)).encode()+b'\0'+orig).hexdigest()=='0b2e59d2ad8d733eef17e23944f5317ee918b50f'
s=orig.decode().split("\nP=Path(__file__).resolve().parent;L=",1)[0]
s=s.replace("('control','crown','crown-wet')","('control','crown','crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter','crown-wet-litter-early','crown-wet-litter-demand','crown-wet-litter-early-demand')").replace("if arm!='crown-wet':","if arm not in ('crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter','crown-wet-litter-early','crown-wet-litter-demand','crown-wet-litter-early-demand'):")
s=s.replace('maintenance=drink=vent=0','maintenance=drink=vent=litter=0').replace('a0[2]+g[2]-b[2]','a0[2]+g[2]+q.get("litter_mineral",0)-b[2]').replace("maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent']","maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent'];litter+=q.get('litter_mineral',0)").replace('initial[2]+totals[2]-debit[2]','initial[2]+totals[2]+litter-debit[2]')
c={'__file__':str(root)};exec(compile(s,str(root),'exec'),c)
read=c['read'];one=c['one'];digest=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=['269b527b38e57e8a1a84acc81371290914c13ecf','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binary='00ad0aeb601c31c33f2995d919c65c8bfbe8d877e54f11044f2f6c6e2662a5a3'
prior={'grassland':'50f267490070c5cc7155f671a05bbdfcf4124d74aa9db55f90c271ec7ef46b6e','wetland':'a47d44bab8e9c718db8793e565728b8a58819b34ad15e10e1241679d80a85435'}
def seal(d):
 m={n.relative_to(d).as_posix():digest(n)for n in d.rglob('*')if n.is_file()}
 assert {n:v for n,v in m.items()if n!='evidence.sha256'}=={n.removeprefix('./'):v for v,n in(l.split('  ',1)for l in(d/'evidence.sha256').read_text().splitlines())};return m
def records(d,tag):return [l for l in(d/'native.log').read_text().splitlines()if l.startswith(tag+' ')]
def daytable(d):
 a=[dict(x.split('=',1)for x in l.split()[1:])for l in records(d,'MITE_F0_DAY')];assert [int(x['d'])for x in a]==list(range(9));return a
def enrich(d,mode):
 a=read(d/'window.json');f={x['id']:x for x in a['founders']};q=a['actualLitterSupplements'];counts=collections.Counter();early=[];due=0
 window_births=collections.defaultdict(list)
 for x in a['actualWindowRows']:
  if x['outcome']=='actual-birth':window_births[x['parent']].append(x['tick'])
 for r in q:
  aa,ab,z,b=(r[k]for k in ('actualMiteBefore','actualMiteAfter','actualLitterBefore','actualLitterAfter'))
  assert aa['species']==ab['species']=='Mite' and z['species']==b['species']=='Organic'
  assert aa['ra']==ab['ra'] and aa['ra']>=72 and aa['rb']&15==ab['rb']&15 and aa['rb']&15>0 and aa['rb']>>4==0 and ab['rb']>>4==1
  assert z['ra']&15==b['ra']&15 and z['ra']>>4==1+(b['ra']>>4) and b['ra']>>4>=1
  assert (z['rb'],z['clock'])==(b['rb'],b['clock'])
  assert [r['actualEnergyGain'],r['actualWaterGain'],r['actualMineralGain']]==[0,0,1] and r['actualRNGUnchangedDuringTransfer']
  if mode=='early':
   assert r['actualSupportedVacancyAtTransfer'] and r['actualBirthStamp']>0
   expected=r['actualTick']%1200==((r['actualBirthStamp']-1)*37*8)%1200
   assert r['actualOriginalBroodWindowDue']==expected
  else:expected=True # original exact due-only source proves this, not measured raw flag
  due+=expected
  if r['actualF0']:
   i=r['actualMite'];assert i in f;counts[i]+=1
   if not expected:
    t=r['actualTick'];assert f[i]['birth']<=t<=f[i]['end']
    later=[x for x in window_births[i]if x>t];assert t not in window_births[i]
    early.append({'actualFounder':i,'actualPaidEarlierTick':t,'actualFirstLaterTrueBroodTick':min(later)if later else None,'actualIndividualDirectBirths':f[i]['direct']})
 assert all(counts[i]==r['actualLifeAccount']['litter_mineral']for i,r in f.items())
 return {'actualAllLitterTransfers':len(q),'actualDueLitterTransfers':due,'actualEarlierLitterTransfers':len(q)-due,'actualF0LitterTransfers':sum(counts.values()),'actualDistinctF0LitterBeneficiaries':len(counts),'actualF0EarlierTransferRecordsAndSubsequentBirthsNotCausalAttribution':early,'actualDistinctEarlierFundedF0':len({x['actualFounder']for x in early}),
 'actualPreviouslyFundedF0WithLaterRealBirth':len({x['actualFounder']for x in early if x['actualFirstLaterTrueBroodTick']is not None}),
 'actualTrueF0GrossNInflowPlusInitialOnThisTrajectory':sum(x['actualLifeAccount']['initial'][2]+x['actualLifeAccount']['food_gain'][2]+x['actualLifeAccount']['litter_mineral']for x in f.values()),
 'actualF0NeverReceivedAnyNIncludingLitter':sum(x['actualLifeAccount']['food_gain'][2]+x['actualLifeAccount']['litter_mineral']==0 for x in f.values()),'actualMaterialPaidNoEnergyOrWater':True}
def metrics(d,mode):
 a=one(d/'window.json');rows=daytable(d);a.update(actualDayTable=rows,actualLivingGrassStartEnd=[int(rows[0]['grass']),int(rows[-1]['grass'])],actualDaySumEdibleGrass=sum(int(x['edible'])for x in rows),actualDirectGrassSeedsAllParents=int(rows[-1]['grass_seeds']),actualTrueGrassSeedGerminationAllParents=int(rows[-1]['germinated']))
 a.update(enrich(d,mode));assert a['actualTrueF0GrossNInflowPlusInitialOnThisTrajectory']>=a['actualDirect']
 return a
def vals(c):return [c['ra'],c['rb']&15,c['rb']>>4]
def add(a,b):
 for i,x in enumerate(b):a[i]+=x
def all_meals(v):
 rows=v['actualAllMiteMealReceipts']
 ids={q['id']:q['actualLifeAccount']for q in v['founders']};assert len(ids)==100
 f0=collections.defaultdict(lambda:collections.defaultdict(lambda:[0]*7))
 totals=collections.defaultdict(lambda:[0]*9);daily=collections.defaultdict(lambda:[0]*9)
 stages=collections.defaultdict(lambda:[0]*9);eaters=collections.defaultdict(set);whole_seed_ids=set();last_tick=v['openingTick']
 for r in rows:
  id=r['actualMite'];c=r['actualLineageCategory'];depth=r['actualDepth'];anc=r['actualAncestor']
  assert c in ('F0','F1','F2+','OtherNatural','OtherResident')
  assert (id in ids)==(c=='F0')
  if c=='F0':assert anc==id and depth==0
  elif c=='F1':assert anc in ids and depth==1
  elif c=='F2+':assert anc in ids and depth>=2
  else:assert anc not in ids
  assert r['actualTick']>=v['openingTick'] and r['actualStage']in (0,1,2,3)
  assert last_tick<=r['actualTick']<=v['openingTick']+8*9600;last_tick=r['actualTick']
  assert 0<=r['actualMitePosition']<90000 and 0<=r['actualFoodPosition']<90000
  assert r['actualMitePosition']!=r['actualFoodPosition']
  mb,ma,pb,pa=(r[k]for k in ('actualMiteBefore','actualMiteAfter','actualFoodBefore','actualFoodAfter'))
  assert mb['species']==ma['species']=='Mite';a,aa,b=vals(mb),vals(ma),vals(pb);g=[x-y for x,y in zip(aa,a)];assert min(g)>=0 and g==r['actualGainEWN']
  partial=r['actualPartial'];lost=0
  if partial:
   bb=vals(pa);assert pb['species']==pa['species']
   assert g[1]+bb[1]==b[1] and g[2]+bb[2]==b[2]
   removed=b[0]-bb[0];lost=removed-g[0];assert lost>=0
   whole=0
  else:
   assert pa['species']in ('Empty','Organic')
   w,n=(0,0)if pa['species']=='Empty'else(pa['ra']&15,pa['ra']>>4)
   assert g[1]+w==b[1] and g[2]+n==b[2]+1
   removed=b[0];whole=1
   if pb['species'] in ('Seed','TreeSeed'):
    prey=r['actualFoodIdentity'];assert prey is not None and prey not in whole_seed_ids;whole_seed_ids.add(prey)
  values=[1,int(partial),*g,b[0],lost];assert values==r['actualPhysicalMealValues']
  if c=='F0':add(f0[id][pb['species']],values)
  item=values+[removed,whole];add(totals[c+'|'+pb['species']],item)
  add(stages[c+'|'+pb['species']+'|'+str(r['actualStage'])],item);eaters[c].add(id)
  day=(r['actualTick']-v['openingTick'])//9600;add(daily[str(day)+'|'+c+'|'+pb['species']],item)
 for id,q in ids.items():assert dict(f0[id])==q['food_types'],id

 return {'actualAllMiteMealCount':len(rows),'actualWholeRealSeedItemsEatenByAllMites':len(whole_seed_ids),'actualAllMealByTrueLineageAndFood':dict(totals),'actualAllMealByTrueLineageStageAndFood':dict(stages),'actualDistinctRealEatersByLineage':{k:len(v)for k,v in eaters.items()},'actualAllRealMealWaterMineralAndEnergyAccounted':True}

early_source=['74cb67b6d79be47b86ef20761bcd406f54401b65',*source[1:]]
early_bin='f9fe8e3646b8f4c8ddaedba873818681475b947ba9dbff033357e4af6401edfb'
early_seals={'grassland':'ca855a7b846911ad14100efae5bb665aac72752b818bb47e9b414cca97d19ed0','wetland':'ce8dee1a983c2296c01c6fdf869747bc905ae74ae960a237cde36daec90eb7d8'}
demand_source=['46db9c6c6685deaecedd390e95121940971b0a9d',*source[1:]]
demand_bin='b161bca27349dbd285feaad0ba452c4757fb1c81c53b1a79596740df25b86392'
demand_wet_seal='becb99f92316388d8968e63176aa3a659fc222b28e8a19514f630f7880bbb475'
def discount(v):
 f={x['id']:x for x in v['founders']};rows=v['actualMiteDiscountReceipts'];q=collections.defaultdict(lambda:[0,0,0])
 last=v['openingTick']
 for r in rows:
  i=r['parent'];t=r['tick'];b,a=r['before'],r['after'];actual,old=r['actualDebit'],r['oldPolicyCounterfactualDebit']
  assert i in f and last<=t and f[i]['birth']<=t<=f[i]['end'];last=t
  assert r['stride']>0 and r['paidPhase']%r['stride']==0 and r['paidPhase']//r['stride']%2==0 and 3<=r['temperature']<=42
  assert b[1]>0 and b[1:]==a[1:] and b[0]-a[0]==actual and 0<=old-actual<=1 and old<=b[0]
  q[i][0]+=1;q[i][1]+=actual;q[i][2]+=old
 for i,x in f.items():
  a=x['actualLifeAccount'];assert q[i]==[a['discounted_payments'],a['discounted_actual_debit'],a['discounted_same_state_counterfactual_debit']]
 return {'actualF0LowerDebitReceipts':len(rows),'actualF0DirectlyObservedCounterfactualOnePaymentSavings':sum(x[2]-x[1]for x in q.values()),'actualF0RealDiscountedPaymentEnergy':sum(x[1]for x in q.values()),'actualF0DistinctLowerCostFounders':sum(bool(x[0])for x in q.values()),'actualScopeSameStateDebitNotCounterfactualLifetime':True}
def rich(d,litter_mode,has_discount=False):
 x=metrics(d,litter_mode);v=read(d/'window.json')
 assert x['actualTrueF0GrossNInflowPlusInitialOnThisTrajectory']>=x['actualDirect']
 q={r['id']:r for r in v['founders']}
 x['actualSameTrajectoryPerFounderGrossStoredNBound']=sum(r['actualLifeAccount']['initial'][2]+r['actualLifeAccount']['food_gain'][2]+r['actualLifeAccount']['litter_mineral']for r in q.values())
 x['actualSameTrajectoryPerFounderGrossEnergyBeforeMaintenanceBirthBound']=sum((r['actualLifeAccount']['initial'][0]+r['actualLifeAccount']['food_gain'][0])//36 for r in q.values())
 x['actualSameTrajectorySameMineralAndNetEnergyBound']=sum(min(r['actualLifeAccount']['initial'][2]+r['actualLifeAccount']['food_gain'][2]+r['actualLifeAccount']['litter_mineral'],(r['actualLifeAccount']['initial'][0]+r['actualLifeAccount']['food_gain'][0]-r['actualLifeAccount']['maintenance'])//36)for r in q.values())
 assert x['actualSameTrajectorySameMineralAndNetEnergyBound']>=x['actualDirect']
 if has_discount:x.update(discount(v),**all_meals(v))
 return x
def validate_prior(d,env,arm,sha,binary,seal_sha):
 seal(d);assert digest(d/'evidence.sha256')==seal_sha
 assert (d/'source').read_text().splitlines()==sha and (d/'binary.sha256').read_text().strip()==binary
 v=read(d/'window.json');assert v['arm']==arm and v['environment']==env
 return v
def common(A,B):
 a,b=read(A/'window.json'),read(B/'window.json')
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 assert a['environment']==b['environment'] and a['seed']==b['seed'] and a['openingTick']==b['openingTick'] and a['finalLedger']==b['finalLedger']
 assert [x['id']for x in a['founders']]==[x['id']for x in b['founders']]
 assert records(A,'MITE_F0_START')==records(B,'MITE_F0_START') and records(A,'MITE_F0_PLACED')==records(B,'MITE_F0_PLACED')
 assert daytable(A)[0]==daytable(B)[0]
def early_prefix(A,B):
 a,b=read(A/'window.json'),read(B/'window.json')
 assert a['arm']=='crown-wet-litter-demand' and b['arm']=='crown-wet-litter-early-demand'
 common(A,B)
 first=min((r['actualTick']for r in b['actualLitterSupplements']if not r['actualOriginalBroodWindowDue']),default=None)
 rows1,rows2=daytable(A),daytable(B)
 if first is not None:
  days=(first-b['openingTick']-1)//9600+1;assert 1<=days<=9 and rows1[:days]==rows2[:days]
 else:
  days=9
  assert rows1==rows2 and a['actualWindowRows']==b['actualWindowRows'] and a['founders']==b['founders'] and a['actualMiteDiscountReceipts']==b['actualMiteDiscountReceipts']
 return {'actualFirstNewEarlierAllMiteMineralPayment':first,'actualCompleteDailyRowsMatchedBeforeFirstNewPayment':days,'sameLowerDemandBothArms':True}
def pair(A,C,B,D=None):
 v=read(B/'window.json');env=v['environment'];arm=v['arm'];assert arm in ('crown-wet-litter-demand','crown-wet-litter-early-demand')
 validate_prior(A,env,'crown-wet-litter',source,binary,prior[env]);validate_prior(C,env,'crown-wet-litter-early',early_source,early_bin,early_seals[env])
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 common(A,B);common(C,B);assert 'MITE_WINDOW_NEUTRAL' in(B/'neutral.log').read_text()
 old,early,new=rich(A,'old'),rich(C,'early'),rich(B,'early',True)
 if arm=='crown-wet-litter-demand':assert new['actualEarlierLitterTransfers']==0
 r={'environment':env,'arm':arm,'actualDueOnly':old,'actualEarlyOnly':early,'actualNew':new,'actualTrueF0BirthsNotTotalAllGeneration':True,'actualSameOpeningRosterAndMatterLedger':True}
 if D is not None:
  assert env=='wetland';validate_prior(D,env,'crown-wet-litter-demand',demand_source,demand_bin,demand_wet_seal);common(D,B)
  r['actualLowerDemandOnly']=rich(D,'old',True);r['actualCombinedVsSameLowerDemandFirstPhysicalChange']=early_prefix(D,B)
 return r
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,C,B=map(Path,sys.argv[2:]);D=Path('prior-demand') if Path('prior-demand').is_dir() else None
  (B/'comparison.json').write_text(json.dumps(pair(A,C,B,D),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,out=map(Path,sys.argv[2:]);rows={};sig=None
  for env,policy in [('grassland','demand'),('grassland','early-demand'),('wetland','early-demand')]:
   ar='crown-wet-litter-'+policy;d=raw/f'r331-f0-{env}-{policy}';seal(d);r=read(d/'comparison.json')
   assert r['environment']==env and r['arm']==ar and r['actualNew']==rich(d,'early',True)
   b=(d/'binary.sha256').read_text().strip();sig=b if sig is None else sig;assert sig==b
   rows[env,policy]=(d,r)
  a=rows['grassland','demand'][1];b=rows['grassland','early-demand'][1]
  assert a['actualDueOnly']==b['actualDueOnly'] and a['actualEarlyOnly']==b['actualEarlyOnly']
  b['actualLowerDemandOnly']=a['actualNew']
  b['actualCombinedVsSameLowerDemandFirstPhysicalChange']=early_prefix(rows['grassland','demand'][0],rows['grassland','early-demand'][0])
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualGrasslandFourArms':b,'actualWetlandFourArms':rows['wetland','early-demand'][1],'actualThreeNewFieldsAndFiveHistoricalRawControls':True,'actualNativeBinarySHA':sig,'actualSource':os.environ['GITHUB_SHA'],'actualNoProduction':True},indent=2,sort_keys=True)+'\n')
