"""Observer-only precise prior-paired wetland all-Mite meal audit."""
from pathlib import Path
import collections,json,sys
read=lambda p:json.loads(p.read_bytes())
def norm(v,base):
 x=dict(v);rows=x.pop('actualAllMiteMealReceipts');availability=x.pop('actualMineralOnlyAdjacentLitterAvailability')
 if base:
  assert x.pop('actualMiteDiscountReceipts')==[]
  for f in x['founders']:
   a=f['actualLifeAccount']
   for k in ('discounted_payments','discounted_actual_debit','discounted_same_state_counterfactual_debit'):assert a.pop(k)==0
 return x,rows,availability
def vals(c):return [c['ra'],c['rb']&15,c['rb']>>4]
def add(a,b):
 for i,x in enumerate(b):a[i]+=x
def audit(new,old,base):
 v=read(new/'window.json');prior=read(old/'window.json')
 assert v['environment']==prior['environment']=='wetland'
 x,rows,availability=norm(v,base);assert x==prior
 assert (new/'opening.json').read_bytes()==(old/'opening.json').read_bytes()
 logs=lambda p:[l for l in(p/'native.log').read_text().splitlines()if l.startswith(('MITE_F0_START ','MITE_F0_PLACED ','MITE_F0_DAY ','MITE_F0_PARENT '))]
 assert logs(new)==logs(old)
 ids={q['id']:q['actualLifeAccount']for q in prior['founders']};assert len(ids)==100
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
 # Each true due+spare+supported-vacancy witness must equal a physical paid F0
 # receipt of the unchanged policy at its exact original brood interval.
 seen={};aggregate=[0]*8;off_only=set();off_total=0;single_due=set();single_due_intervals=0
 for q in availability:
  id,interval=q['actualF0'],q['actualExistingBroodInterval'];n=q['actualCounts'];k=(id,interval)
  assert id in ids and k not in seen and len(n)==8 and 0<n[0] and 0<=n[4]<=n[3]<=1 and n[4]<=n[2]<=n[1]<=n[0]
  assert 0<=n[7]<=n[6]<=n[5]<=n[0] and n[1]+n[5]<=n[0] and n[4]+n[7]<=n[3]
  assert v['openingTick']//1200<=interval<=(v['openingTick']+8*9600)//1200
  seen[k]=n[4];add(aggregate,n)
  if n[2]>0 and n[4]==0:off_only.add(id);off_total+=1
  if n[7]:single_due.add(id);single_due_intervals+=1
 paid=collections.Counter((q['actualMite'],q['actualTick']//1200)for q in prior['actualLitterSupplements']if q['actualF0'])
 assert {k:n for k,n in seen.items()if n}==dict(paid)
 return {'arm':prior['arm'],'actualUnchangedAllPreviousPhysicalDayLineageAndF0AccountData':True,
   'actualAllMiteMealCount':len(rows),'actualMeasureLayout':['count','partial','consumerEnergyGain','consumerWaterGain','consumerStoredMineralGain','preyEnergyBefore','uncapturedPartialLeafEnergy','actualPreyEnergyRemoved','wholeMeals'],
   'actualMealByTrueLineageAndFood':dict(totals),'actualDailyMealByTrueLineageAndFood':dict(daily),
   'actualMealByTrueLineageFoodAndStage':dict(stages),'actualDistinctRealEatersByTrueLineage':{k:len(v) for k,v in eaters.items()},
   'actualDistinctSingleCellWholeSeedPreyIdentities':len(whole_seed_ids),
   'actualLitterAvailabilityLayout':['actualMineralOnlyDeficitUpdates','actualAdjacentSpareLitterUpdates','actualSpareAndSupportedVacancyUpdates','actualDueDeficitUpdates','actualDueSpareVacancyPaidUpdates','actualOnlySingleNLitterButNoSpareUpdates','actualOnlySingleNLitterAndVacancyUpdates','actualDueOnlySingleNLitterAndVacancyUpdates'],
   'actualLitterAvailabilityTotals':aggregate,'actualDeficitIntervalsWithOffWindowSpareVacancyButNoPay':off_total,
   'actualDistinctF0WithSuchOffWindowSpareVacancy':len(off_only),'actualDueSpareVacancyExactlyCorrespondsToOriginalPaidF0':True,
   'actualDueIntervalsWithSingleNButNoSpareLitterAndVacancy':single_due_intervals,'actualDistinctF0WithSuchSingleNOnlyDueIntervals':len(single_due)}
if __name__=='__main__':
 A,B,C,D,E=map(Path,sys.argv[1:]);r=audit(A,B,True);s=audit(C,D,False)
 E.write_text(json.dumps({'base':r,'lowerDemand':s,'actualNoPhysicsOrProductionChange':True},indent=2,sort_keys=True)+'\n')
