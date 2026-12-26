"""Actual one-mineral appetite restoration with independent existing R351 comparators."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare')")
q={'__file__':str(Q),'__name__':'r348_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['333d4f10134fa7988cb26eb0dfd330772a09cb39','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='ad7c9393bf238c3cf050ca2577f5bcea0d260e8e0927951994494aa9a483b376'
seals={('grassland','near'):'2ebd480c87e43207392f6d7e6a38803bfb308455996e0ac456718d1581c996bd',('grassland','broad'):'7f1f13994d036fbe4bcfd3ded398e8beb06b00594f57a69e406ae9c624110b83',('wetland','near'):'1ed019b0288f13e84f0b2bd5d9c38ccc80e615da519030dddb0af53d8c2a55fa',('wetland','broad'):'f00b7f8db06b34e078361673871d931904ce1b6920555150004b1323c8da88eb'}
arm0='crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-'
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];mode_name=a['arm'].rsplit('-',1)[-1]
 assert mode_name in ('near','broad') and a['arm']==arm0+mode_name and b['arm']==a['arm']+'-spare'
 mode=3 if mode_name=='near'else 4
 assert digest(A/'evidence.sha256')==seals[env,mode_name] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True)
 assert 'actualR352FirstSingleMineralAppetiteRestored'not in a and 'actualR352SingleMineralAdjacentPotentialRestored'not in a
 rows=b['actualR352SingleMineralAdjacentPotentialRestored'];first=b['actualR352FirstSingleMineralAppetiteRestored'];supp=b['actualR351ReadyAppetiteSkips'];roster={x['id']for x in b['founders']}
 def receipt(r,adj,restored):
  assert r['actualAdultReady'] and r['actualNoMealPaidByThisReceipt'] and r['actualAppetiteMode']==mode
  m=r['actualMiteBefore'];t=r['actualTick'];stamp=r['actualBirthStamp'];pos=r['actualMitePosition'];j=r['actualAdjacentPotentialFoodPosition'];food=r['actualAdjacentPotentialFoodBefore']
  assert m['species']=='Mite' and 72<=m['ra']<=79 and m['rb']&15 and 3<=r['actualTemperature']<=42 and stamp>0 and 0<=pos<90000
  assert (m['rb']>>4==1 and r['actualDistanceToNextBroodWindow']>0)if restored else (m['rb']>>4>=2 or (m['rb']>>4==1 and r['actualDistanceToNextBroodWindow']==0))
  wait=((stamp-1)*37*8%1200+1200-t%1200)%1200;assert wait==r['actualDistanceToNextBroodWindow'] and (mode==4 or wait<=672)
  assert b['openingTick']<=t<=b['openingTick']+76800 and (j is None)==(food is None)
  if adj:assert j is not None
  if j is not None:
   assert 0<=j<90000 and j!=pos and max(abs(pos//300-j//300),abs(pos%300-j%300))<=1
   assert food['species']in ('Plant','Seed','Fungus','TreeSeed','TreeLeaf')
 actual=b['actualAllMiteMealReceipts'];lookup=collections.defaultdict(list)
 for r in actual:
  lookup[r['actualTick'],r['actualMite'],r['actualMitePosition'],r['actualFoodPosition']].append(r)
 owners=set();f0=set();foods=collections.Counter();paid=collections.defaultdict(lambda:[0,0,0,0]);bylineage=collections.Counter();matched=[];last=b['openingTick']
 for row in rows:
  receipt(row,True,True);t=row['actualTick'];assert last<=t;last=t
  key=(t,row['actualMite'],row['actualMitePosition'],row['actualAdjacentPotentialFoodPosition'])
  rr=[v for v in lookup[key]if v['actualMiteBefore']==row['actualMiteBefore']and v['actualFoodBefore']==row['actualAdjacentPotentialFoodBefore']]
  assert len(rr)==1,('single-mineral appetite real direct meal not uniquely proven',row,rr)
  r=rr[0];gain=r['actualGainEWN'];f=r['actualFoodBefore']['species'];assert gain[0]>0
  owners.add(row['actualMite']);f0.update([row['actualMite']]if row['actualMite']in roster else []);foods[f]+=1;bylineage[r['actualLineageCategory']]+=1
  item=paid[f];item[0]+=1
  for i,n in enumerate(gain,1):item[i]+=n
  matched.append({'actualRestoredOpportunity':row,'actualSameUpdatePaidMeal':r})
 assert len({(r['actualRestoredOpportunity']['actualMite'],r['actualRestoredOpportunity']['actualTick'])for r in matched})==len(matched)
 for r in supp:receipt(r,True,False)
 first_supp=b['actualR351FirstReadyOverride']
 if first_supp is not None:receipt(first_supp,False,False)
 n=9;first_old=[]
 if first is not None:
  receipt(first,False,True);t=first['actualTick'];assert not rows or t<=rows[0]['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for key,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
  norm={**first,'actualAppetiteMode':mode-2}
  first_old=[r for r in a['actualR351ReadyAppetiteSkips']if r==norm]
  if a['actualR351FirstReadyOverride']==norm and not first_old:first_old=[norm]
  if first['actualAdjacentPotentialFoodPosition']is not None:assert first_old,('first physical difference not old actual adjacent suppressed',first)
 else:
  assert not rows and daytable(A)==daytable(B)
  ignore=('actualR351ReadyAppetiteSkips','actualR351FirstReadyOverride','actualR352SingleMineralAdjacentPotentialRestored','actualR352FirstSingleMineralAppetiteRestored')
  assert {k:v for k,v in a.items()if k not in ignore}=={k:(a['arm']if k=='arm'else v)for k,v in b.items()if k not in ignore}
 return {'environment':env,'arm':b['arm'],'actualPriorR351SameScope':old,'actualSpareMineralAppetite':new,'actualRestoredOneMineralNativeFoodMeals':len(matched),'actualUniqueRestoredMealEaters':len(owners),'actualUniqueF0RestoredMealEaters':len(f0),'actualRestoredMealPaidEWNByFood':dict(paid),'actualRestoredMealsByRealLineage':dict(bylineage),'actualMatchedRealImmediateMeals':matched,'actualRetainedAppetiteSuppressionAdjacentPotentialNotMeals':len(supp),'actualSingleMineralDueAdjacentStillProtectedNotBirths':sum(v['actualMiteBefore']['rb']>>4==1 and v['actualDistanceToNextBroodWindow']==0 for v in supp),'actualFirstSingleMineralAppetiteRestored':first,'actualFirstOriginalR351SuppressionIfRecorded':first_old,'actualPriorSameCompleteDailyPrefix':n,'actualOriginalFullMaterialIdentityClosed':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='a176b8a2a1ecdc82b69e550ed49cccb9d48c15589bb247a8d6f1e441bc210b4f';hist=read(prior/'summary.json');results=[];binary=None
  for env in ('grassland','wetland'):
   for mode in ('near','broad'):
    f=raw/('r352-f0-'+env+'-ready-'+mode+'-spare');seal(f);r=read(f/'comparison.json');assert r['actualOriginalFullMaterialIdentityClosed'] and r['environment']==env and r['arm']==arm0+mode+'-spare'
    assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
    prev=next(v for v in hist['actualFourRealResourceReadyAppetiteFields']if v['environment']==env and v['arm']==arm0+mode);assert r['actualPriorR351SameScope']==prev['actualNewAppetite']
    r['actualOriginalR348SameOpening']=prev['actualR348PriorSmallPaidGraze'];results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualFourNewSpareMineralAppetiteFields':results,'actualOldR351AndR348FieldsNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
