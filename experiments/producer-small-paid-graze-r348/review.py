"""Actual paid smaller low-vitality foliage meal; original isolated-last R344 raw only."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze')")
q={'__file__':str(Q),'__name__':'r348_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['a701406cdb6dcfcef0eb47c0a3116724586bc359','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='be46f510d0292992b432dbfca3a2df16abd982c10fb5ec79ebd3de2372d768d8'
seals={'grassland':'8a49af23139928a549abeb4f36a413d23c849e38d8bfcf212c9d29ba7e1a73f4','wetland':'01d4cbd6382814fb7995746c6780e22c9703dcb639814980634c1f333ec92ea7'}
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];assert a['arm']=='crown-wet-litter-near-detrital-energy-mineral-isolated-last' and b['arm']==a['arm']+'-small-graze'
 assert digest(A/'evidence.sha256')==seals[env] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True);all_rows=b['actualAllMiteMealReceipts'];rows=[r for r in all_rows if 'actualR348PaidLowPlant'in r]
 assert rows==[r for r in all_rows if r['actualPartial']and r['actualFoodBefore']['species']=='Plant'and r['actualFoodBefore']['ra']<46]
 by=collections.Counter();eaters=set();plants=set();paid=0
 for r in rows:
  m,z,c,f=(r[k]for k in ('actualMiteBefore','actualMiteAfter','actualFoodBefore','actualFoodAfter'));w=r['actualR348PaidLowPlant']
  assert c['species']==f['species']=='Plant' and 23<=c['ra']<46 and m['species']==z['species']=='Mite' and m['rb']>>4>0
  bite=min(24,100-m['ra'],c['ra']-22);assert bite>0 and z['ra']==m['ra']+bite>=72 and f['ra']==c['ra']-bite>=22
  assert (z['rb']&15)>0 and z['rb']>>4>0 and (m['rb']&15 or c['rb']&15)
  assert w['actualPaidEnergy']==bite==r['actualGainEWN'][0] and w['actualRemainingLiveEnergy']==f['ra'] and w['actualPlantOwnerPreserved']==r['actualFoodIdentity'] and r['actualFoodIdentity']is not None
  assert f['clock']==c['clock'];by[r['actualLineageCategory']]+=1;paid+=bite;eaters.add(r['actualMite']);plants.add(r['actualFoodIdentity'])
 first=rows[0]if rows else None;n=9;first_old=None
 if first:
  t=first['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for key,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
  keys=('actualTick','actualMite','actualFoodIdentity','actualMitePosition','actualFoodPosition','actualMiteBefore','actualFoodBefore')
  match=[r for r in a['actualAllMiteMealReceipts']if all(r[k]==first[k]for k in keys)];assert len(match)==1 and not match[0]['actualPartial'];first_old=match[0]
 else:
  assert daytable(A)==daytable(B) and a=={k:(a['arm']if k=='arm'else v)for k,v in b.items()}
 return {'environment':env,'actualR344PriorIsolatedLastMineral':old,'actualPaidLowPlantPolicy':new,'actualNewSmallPaidPlantMeals':len(rows),'actualDistinctEaters':len(eaters),'actualDistinctImmediatePreservedPlantOwners':len(plants),'actualRealEnergyDebitedAndReceived':paid,'actualNewSmallPaidByLineageNotBirths':dict(by),'actualFirstNewPaidGraze':first,'actualSameStateOriginalWholeMeal':first_old,'actualPriorSameCompleteDailyPrefix':n,'actualRealPaymentAndImmediateIdentityNotClaimLaterSurvival':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='4a6ca7fe0eddf971f5f12b0fa62d29dbe07b18915e208d235006296f1f4d3ac0';hist=read(prior/'summary.json');results=[];binary=None
  for env in ('grassland','wetland'):
   f=raw/('r348-f0-'+env+'-energy-mineral-small-graze');seal(f);r=read(f/'comparison.json');assert r['actualRealPaymentAndImmediateIdentityNotClaimLaterSurvival'] and r['environment']==env
   assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
   t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
   prev=next(v for v in hist['actualTwoTrueNewPaidLastMineralFields']if v['environment']==env);assert r['actualR344PriorIsolatedLastMineral']==prev['actualNewIsolatedLastMineral'];results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualTwoRealPaidSmallGrazeFields':results,'actualOldR344FieldsNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
