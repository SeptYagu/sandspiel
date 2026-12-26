"""Actual same-paid-mineral living foliage alternative to whole selected seed with independent existing R352 comparators."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare-seed-priority','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare-seed-priority','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare-seed-alternative')")
q={'__file__':str(Q),'__name__':'r348_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source2=['42d0b8b7a08820b9db720222b2ada7b614c1cb9a','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
source3=['d47353a95906d99ec83dfcee5414b5a29effc9f1',*source2[1:]]
bin2='b450203502dc85b17b4cb31246eabd353133f730a2e5e06dda084f3d8f189a70'
bin3='20636ba5c8c429dd9535192cfa325fe1c6c5239d4bba02ffb2bdc03b19aee867'
seals2={'grassland':'1598471ac338713b337c72cfafc2db598a8a5fb1ef2abe2bf67a09a3da326e90','wetland':'a75272cdd18d5f4685af32da6d13a85cd40d08da8d1863624c97dc25eca6e32f'}
seals3={'grassland':'8ca5a052017d2ed9eddeb768952b3dc3b85df8c2cc67ccbf109b5d6a3633564c','wetland':'748664ff186710e84a295d1a27dec2dc9b443da8ab15f87f38761c741eb50c25'}
arm0='crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare'
def pair(A,C,B):
 seal(A);seal(C);a,c,b=read(A/'window.json'),read(C/'window.json'),read(B/'window.json');env=a['environment']
 assert env in seals2 and a['arm']==arm0 and c['arm']==arm0+'-seed-priority' and b['arm']==arm0+'-seed-alternative'
 assert digest(A/'evidence.sha256')==seals2[env] and digest(C/'evidence.sha256')==seals3[env]
 assert (A/'source').read_text().splitlines()==source2 and (C/'source').read_text().splitlines()==source3 and (A/'binary.sha256').read_text().strip()==bin2 and (C/'binary.sha256').read_text().strip()==bin3
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source2[1:]]
 common(A,B);common(C,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,prior,new=rich(A,'early',True),rich(C,'early',True),rich(B,'early',True)
 assert old==read(A/'comparison.json')['actualSpareMineralAppetite']
 assert not b['actualR353SeedPriorityPotentialProtected'] and b['actualR353FirstSeedPriorityProtected'] is None
 rows=b['actualR354TrueSeedAlternatives'];actual=b['actualAllMiteMealReceipts'];oldmeals=a['actualAllMiteMealReceipts']
 def lookup(M):
  d=collections.defaultdict(list)
  for r in M:d[r['actualTick'],r['actualMite'],r['actualMitePosition'],r['actualFoodPosition']].append(r)
  return d
 nlookup=lookup(actual);olookup=lookup(oldmeals);receipts=[];ids={};owners=set();f0=set();roster={x['id']for x in b['founders']};kinds=collections.Counter();last=b['openingTick']
 for v in rows:
  t=v['actualTick'];m=v['actualMiteBefore'];seed=v['actualSelectedSeedBefore'];alt=v['actualAlternativeBefore'];p=v['actualMitePosition'];i=v['actualSelectedSeedPosition'];j=v['actualAlternativePosition'];owner=v['actualMite'];stamp=v['actualBirthStamp']
  assert last<=t<=b['openingTick']+76800;last=t;assert v['actualAdultReady'] and v['actualNoMealPaidByThisReceipt'] and 72<=m['ra']<=79 and m['rb']>>4==1 and m['rb']&15 and 3<=v['actualTemperature']<=42
  wait=((stamp-1)*37*8%1200+1200-t%1200)%1200;assert wait==v['actualDistanceToNextBroodWindow'] and wait>0
  assert i!=j and all(0<=q<90000 and q!=p and max(abs(p//300-q//300),abs(p%300-q%300))<=1 for q in (i,j))
  assert seed['species']in('Seed','TreeSeed') and seed['rb']>>4==0 and alt['species']in('Plant','TreeLeaf') and alt['rb']>>4>0
  assert v['actualSelectedSeedMineralPayment']==v['actualAlternativeMineralPayment']==1
  if v['actualSelectedSeedWasShared']:assert seed['species']=='Seed' and v['actualVisibleSelectedSiteBefore']['species']=='Plant'
  else:assert v['actualVisibleSelectedSiteBefore']==seed
  assert not nlookup[t,owner,p,i]
  rr=nlookup[t,owner,p,j];assert len(rr)==1
  r=rr[0];assert r['actualMiteBefore']==m and r['actualFoodBefore']==alt and r['actualPartial'] and r['actualFoodAfter']['species']==alt['species'] and r['actualFoodAfter']['ra']>=22 and r['actualGainEWN'][0]>0 and r['actualGainEWN'][2]==1
  prey=v['actualSelectedSeedOwner'];ids[prey]=min(t,ids.get(prey,t));owners.add(owner);kinds[('shared-'if v['actualSelectedSeedWasShared']else'visible-')+seed['species']]+=1
  if owner in roster:f0.add(owner)
  receipts.append({'actualSelectedAlternativeOpportunity':v,'actualSameUpdatePaidLivingMeal':r})
 assert len({(r['actualSelectedAlternativeOpportunity']['actualMite'],r['actualSelectedAlternativeOpportunity']['actualTick'])for r in receipts})==len(receipts)
 actually_later_eaten=sorted({r['actualFoodIdentity']for r in actual if r['actualFoodBefore']['species']in('Seed','TreeSeed')and not r['actualPartial']and r['actualFoodIdentity']in ids and r['actualTick']>=ids[r['actualFoodIdentity']]})
 n=9;first_old=None
 if receipts:
  first=rows[0];t=first['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for k,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [v for v in a[k]if v[tk]<t]==[v for v in b[k]if v[tk]<t]
  rr=olookup[t,first['actualMite'],first['actualMitePosition'],first['actualSelectedSeedPosition']];assert len(rr)==1;first_old=rr[0]
  assert first_old['actualMiteBefore']==first['actualMiteBefore']and first_old['actualFoodBefore']==first['actualSelectedSeedBefore']and first_old['actualFoodIdentity']==first['actualSelectedSeedOwner']and not first_old['actualPartial']and first_old['actualGainEWN'][2]==first['actualSelectedSeedMineralPayment']
 else:
  assert daytable(A)==daytable(B)
  for k in ('actualAllMiteMealReceipts','actualLitterSupplements','actualWindowRows','founders','actualMiteDiscountReceipts','finalLedger','direct'):assert a[k]==b[k]
 return {'environment':env,'arm':b['arm'],'actualPriorR352SameOpening':old,'actualR353VisiblePrioritySameOpening':prior,'actualR354SamePaidMineralAlternative':new,'actualPaidLivingAlternativeUpdates':len(rows),'actualDistinctOriginalSelectedSeedOwners':len(ids),'actualDistinctMites':len(owners),'actualDistinctF0Mites':len(f0),'actualSelectedSeedTypes':dict(kinds),'actualPreviouslyAvoidedSeedOwnersActuallyConsumedLaterOrSameTick':actually_later_eaten,'actualMatchedPaidAlternativeReceipts':receipts,'actualPriorSameStateFirstRealWholeSeedBeforeSubstitution':first_old,'actualPriorSameCompleteDailyPrefix':n,'actualRealMineralAlternativeNoFreeResource':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,C,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,C,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,out=map(Path,sys.argv[2:]);results=[];binary=None
  for env in ('grassland','wetland'):
   f=raw/('r354-f0-'+env+'-broad-true-seed-alternative');seal(f);r=read(f/'comparison.json')
   assert r['environment']==env and r['arm']==arm0+'-seed-alternative' and r['actualRealMineralAlternativeNoFreeResource'] and (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source2[1:]]
   t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t;results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualTwoNewSamePaidMineralAlternativeFields':results,'actualPriorR352AndR353NotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
