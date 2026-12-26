"""Actual independent detrital energy-only and paid spare-mineral policies; prior exact R334 raw reused."""
from pathlib import Path
import hashlib,json,sys,os,collections
P=Path(__file__).resolve().parent;Q=P.parent/'mite-detrital-low-demand-r331'/'review.py'
s=Q.read_text().replace("'crown-wet-litter-early-demand')","'crown-wet-litter-early-demand','crown-wet-litter-near-demand','crown-wet-litter-near-detrital-energy','crown-wet-litter-near-detrital-energy-mineral')")
a='''  if partial:
   bb=vals(pa);assert pb['species']==pa['species']'''
b='''  if pb['species']=='Organic':
   assert partial and pa['species']=='Organic' and pb['rb']+4==pa['rb']<=96 and pb['clock']==pa['clock']
   assert mb['ra']<72 and g[0]==8 and g[1]==0 and g[2] in (0,1)
   assert (pb['ra']&15)==(pa['ra']&15) and pb['ra']>>4==g[2]+(pa['ra']>>4)
   assert r['actualDetritalDecayProgressDebit']==4 and r['actualDetritalDerivedEnergy']==8 and r['actualNoNativeFoodAdjacent'] and r['actualCriticalWaterRouteNotBlocked']
   mode=r['actualDetritalMode'];assert mode in (1,2)
   assert g[2]==int(mode==2 and a[2]==0 and pb['ra']>>4>=2)
   if g[2]:assert pa['ra']>>4>=1
   removed=0;whole=0
  elif partial:
   bb=vals(pa);assert pb['species']==pa['species']'''
assert s.count(a)==1;s=s.replace(a,b)
a="  values=[1,int(partial),*g,b[0],lost];assert values==r['actualPhysicalMealValues']"
b="  values=[1,int(partial),*g,0 if pb['species']=='Organic'else b[0],lost];assert values==r['actualPhysicalMealValues']"
assert s.count(a)==1;s=s.replace(a,b)
q={'__file__':str(Q),'__name__':'r331_common_r339'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['714763bba7ce77bb1ac7152451082763f43f6ce3','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='5045337940fbb19d82e5f27cae5077c748df6a9e735bf95ddc2adac0bf692ee5'
seals={'grassland':'a1aa6bbc405061c12783376f07d175cd2666b4a162eed72d05f351afa9b10f34','wetland':'6d206dbcb54b7806dbe3513483ad58642a14898f78bf262263db9218362abb29'}
def detrital(v):
 rows=[r for r in v['actualAllMiteMealReceipts']if r['actualFoodBefore']['species']=='Organic'];by={}
 for r in rows:
  key=r['actualLineageCategory'];d=by.setdefault(key,{'actualPaidMeals':0,'actualRealDecayProgressDebit':0,'actualDerivedEnergy':0,'actualPaidSpareN':0,'owners':set(),'sites':set()})
  d['actualPaidMeals']+=1;d['actualRealDecayProgressDebit']+=r['actualDetritalDecayProgressDebit'];d['actualDerivedEnergy']+=r['actualDetritalDerivedEnergy'];d['actualPaidSpareN']+=r['actualGainEWN'][2]
  d['owners'].add(r['actualMite']);d['sites'].add(r['actualFoodPosition'])
  assert max(abs(r['actualMitePosition']//300-r['actualFoodPosition']//300),abs(r['actualMitePosition']%300-r['actualFoodPosition']%300))<=1
  assert r['actualMitePosition']!=r['actualFoodPosition']
 for d in by.values():d['actualDistinctOwners']=len(d.pop('owners'));d['actualDistinctPhysicalSites']=len(d.pop('sites'))
 return rows,by
def receipt_prefix(a,b,t,key,tk='actualTick'):
 assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment']
 assert digest(A/'evidence.sha256')==seals[env] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 assert a['arm']=='crown-wet-litter-near-demand' and b['arm']in ('crown-wet-litter-near-detrital-energy','crown-wet-litter-near-detrital-energy-mineral')
 mode=1 if b['arm'].endswith('energy')else 2
 common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True)
 assert not detrital(a)[0];rows,by=detrital(b)
 assert all(x['actualDetritalMode']==mode and (mode!=1 or x['actualGainEWN'][2]==0)for x in rows)
 if rows:
  first=rows[0]['actualTick'];n=(first-b['openingTick']-1)//9600+1;assert daytable(A)[:n]==daytable(B)[:n]
  for k,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:receipt_prefix(a,b,first,k,tk)
 else:
  first=None;n=9;assert daytable(A)==daytable(B);assert a=={k:v if k!='arm'else a['arm']for k,v in b.items()}
 return {'environment':env,'arm':b['arm'],'actualOldNearCombined':old,'actualNewPaidDetrital':new,'actualRealPaidDetritalByTrueLineage':by,'actualFirstRealPaidDetrital':rows[0]if rows else None,'actualSamePriorPhysicalDailyPrefix':n,'actualFirstPaidSpareMineral':next((r for r in rows if r['actualGainEWN'][2]>0),None),'actualNoMealClaimForPassiveExposure':True,'actualRealPaymentAndF0AccountsClosed':True}
def compare_modes(A,B):
 a,b=read(A/'window.json'),read(B/'window.json');common(A,B);aa,bb=detrital(a)[0],detrital(b)[0]
 first=next((r for r in bb if r['actualGainEWN'][2]>0),None)
 if first:
  t=first['actualTick'];keys=('actualTick','actualMite','actualMitePosition','actualFoodPosition','actualMiteBefore','actualFoodBefore')
  match=[r for r in aa if all(r[k]==first[k]for k in keys)];assert len(match)==1 and match[0]['actualGainEWN']==[8,0,0]and first['actualGainEWN']==[8,0,1]
  n=(t-b['openingTick']-1)//9600+1;assert daytable(A)[:n]==daytable(B)[:n]
  normalize=lambda r:{k:v for k,v in r.items()if k!='actualDetritalMode'}
  assert [normalize(r)for r in a['actualAllMiteMealReceipts']if r['actualTick']<t]==[normalize(r)for r in b['actualAllMiteMealReceipts']if r['actualTick']<t]
  return {'actualFirstAdditionalSpareMineralReceipt':first,'actualSameEnergyOnlyReceipt':match[0],'actualSameDailyPhysicalPrefixBeforeMineral':n}
 assert daytable(A)==daytable(B)
 return {'actualFirstAdditionalSpareMineralReceipt':None,'actualNoAdditionalMineralSamePhysicalDays':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='dfff94840750a03e91f2e9f259965fd90c86e4d14826c43f330b4d38ca129210'
  hist=read(prior/'summary.json');assert hist['actualSource']==source[0];results=[];binary=None
  for env in ('grassland','wetland'):
   d={}
   for name in ('energy','energy-mineral'):
    f=raw/('r339-f0-'+env+'-'+name);seal(f);r=read(f/'comparison.json');assert r['environment']==env and r['actualRealPaymentAndF0AccountsClosed']
    assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
    prev=next(v for v in hist['actualTwoNewOrdinary100F0Fields']if v['environment']==env);assert r['actualOldNearCombined']==prev['actualNewNearCombined']
    r['actualHistoricalLowerDemandOnly']=prev['actualPriorLowerDemandOnly'];d[name]=(f,r)
   results.append({'environment':env,'actualEnergyOnly':d['energy'][1],'actualEnergyAndSpareMineral':d['energy-mineral'][1],'actualSameSourceMineralIncrement':compare_modes(d['energy'][0],d['energy-mineral'][0])})
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualFourNormal100F0Fields':results,'actualPriorTwoExactR334FieldsReusedNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
