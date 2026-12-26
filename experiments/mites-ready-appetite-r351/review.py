"""Actual resource-ready appetite scope; unchanged lower-graze R348 raw comparator."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad')")
q={'__file__':str(Q),'__name__':'r348_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['e10ab7426d3f13060227a0984c10caf514f2ba70','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='84eac4d18415cf5a93b337775dbaa7cf90f5a821582d483b56bc035136dea824'
seals={'grassland':'b4aa29d8e43c8b37bc1b8be12afca5493f31165179739da8e4549c62fdab0489','wetland':'1b29d840406d6079242473ce341dec44386987b91ce40e08ebb98a1ea40677a3'}
arm0='crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze'
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];assert a['arm']==arm0 and b['arm']in (arm0+'-ready-near',arm0+'-ready-broad')
 mode=1 if b['arm'].endswith('near')else 2
 assert digest(A/'evidence.sha256')==seals[env] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True)
 assert 'actualR351ReadyAppetiteSkips' not in a and 'actualR351FirstReadyOverride' not in a
 rows=b['actualR351ReadyAppetiteSkips'];first=b['actualR351FirstReadyOverride'];roster={x['id']for x in b['founders']}
 def receipt(r,has_food):
  assert r['actualAdultReady'] and r['actualNoMealPaidByThisReceipt'] and r['actualAppetiteMode']==mode
  m=r['actualMiteBefore'];t=r['actualTick'];stamp=r['actualBirthStamp'];pos=r['actualMitePosition'];j=r['actualAdjacentPotentialFoodPosition'];food=r['actualAdjacentPotentialFoodBefore']
  assert m['species']=='Mite' and 72<=m['ra']<=79 and m['rb']>>4 and m['rb']&15 and 3<=r['actualTemperature']<=42 and stamp>0 and 0<=pos<90000
  wait=((stamp-1)*37*8%1200+1200-t%1200)%1200;assert wait==r['actualDistanceToNextBroodWindow'] and (mode==2 or wait<=672)
  assert b['openingTick']<=t<=b['openingTick']+76800
  assert (j is None)==(food is None)
  if has_food:assert j is not None
  if j is not None:
   assert 0<=j<90000 and j!=pos and max(abs(pos//300-j//300),abs(pos%300-j%300))<=1
   assert food['species']in ('Plant','Seed','Fungus','TreeSeed','TreeLeaf')
 return_row_count=len(rows);owners=set();f0=set();foods=collections.Counter();byday=collections.Counter();last=b['openingTick']
 for r in rows:
  receipt(r,True);t=r['actualTick'];assert last<=t;last=t;owners.add(r['actualMite']);
  if r['actualMite']in roster:f0.add(r['actualMite'])
  foods[r['actualAdjacentPotentialFoodBefore']['species']]+=1;byday[(t-b['openingTick'])//9600]+=1
 n=9;matched=[]
 if first is not None:
  receipt(first,False);t=first['actualTick'];assert not rows or t<=rows[0]['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for key,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
  keys=('actualTick','actualMite','actualMitePosition','actualMiteBefore')
  matched=[r for r in a['actualAllMiteMealReceipts']if all(r[k]==first[k]for k in keys)]
 else:
  assert not rows and daytable(A)==daytable(B)
  assert a=={k:(a['arm']if k=='arm'else v)for k,v in b.items()if k not in ('actualR351ReadyAppetiteSkips','actualR351FirstReadyOverride')}
 return {'environment':env,'arm':b['arm'],'actualR348PriorSmallPaidGraze':old,'actualNewAppetite':new,'actualAdjacentPotentialAppetiteOverridesNotProvenAvoidedMeals':return_row_count,'actualDistinctEligibleOwners':len(owners),'actualDistinctEligibleFounders':len(f0),'actualPotentialNeighborByFood':dict(foods),'actualPotentialNeighborByDay':dict(byday),'actualFirstResourceReadyOverride':first,'actualPriorMatchedMealIfObservedAtFirstOverride':matched,'actualPriorSameCompleteDailyPrefix':n,'actualSameOpeningSuppliedResourcesAndOriginalPerMealLedgerClosed':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='4a6478e8b50e193367467aed0dd82d17fcc36905594c402109ebcc89ab38ca12';hist=read(prior/'summary.json');results=[];binary=None
  for env in ('grassland','wetland'):
   for mode in ('near','broad'):
    f=raw/('r351-f0-'+env+'-ready-'+mode);seal(f);r=read(f/'comparison.json');assert r['actualSameOpeningSuppliedResourcesAndOriginalPerMealLedgerClosed'] and r['environment']==env and r['arm']==arm0+'-ready-'+mode
    assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
    prev=next(v for v in hist['actualTwoRealPaidSmallGrazeFields']if v['environment']==env);assert r['actualR348PriorSmallPaidGraze']==prev['actualPaidLowPlantPolicy'];results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualFourRealResourceReadyAppetiteFields':results,'actualOldR348FieldsNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
