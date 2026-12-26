"""Actual selected-seed-only appetite priority with independent existing R352 comparators."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare-seed-priority','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare-seed-priority')")
q={'__file__':str(Q),'__name__':'r348_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['42d0b8b7a08820b9db720222b2ada7b614c1cb9a','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='b450203502dc85b17b4cb31246eabd353133f730a2e5e06dda084f3d8f189a70'
seals={('grassland','near'):'efe0a1b18d518650a6a171d5d0689dcf63ddaf32b6601c4e2f00dba49ad14f5e',('grassland','broad'):'1598471ac338713b337c72cfafc2db598a8a5fb1ef2abe2bf67a09a3da326e90',('wetland','near'):'ecf6063a1433950df8fe995ee21bec927e0abc861c5d8ac1b896494dd5e654b2',('wetland','broad'):'a75272cdd18d5f4685af32da6d13a85cd40d08da8d1863624c97dc25eca6e32f'}
arm0='crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-'
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];mode_name=a['arm'].split('-')[-2];assert mode_name in ('near','broad')and a['arm']==arm0+mode_name+'-spare' and b['arm']==a['arm']+'-seed-priority';mode=5 if mode_name=='near'else 6
 assert digest(A/'evidence.sha256')==seals[env,mode_name] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True);old_comparison=read(A/'comparison.json');assert old==old_comparison['actualSpareMineralAppetite']
 assert 'actualR353FirstSeedPriorityProtected'not in a and 'actualR353SeedPriorityPotentialProtected'not in a
 seed_rows=b['actualR353SeedPriorityPotentialProtected'];first=b['actualR353FirstSeedPriorityProtected'];restore=b['actualR352SingleMineralAdjacentPotentialRestored'];roster={x['id']for x in b['founders']}
 def receipt(v,seed):
  m=v['actualMiteBefore'];t=v['actualTick'];stamp=v['actualBirthStamp'];p=v['actualMitePosition'];j=v['actualAdjacentPotentialFoodPosition'];food=v['actualAdjacentPotentialFoodBefore']
  assert v['actualAdultReady']and v['actualNoMealPaidByThisReceipt']and v['actualAppetiteMode']==mode and m['species']=='Mite'and 72<=m['ra']<=79 and m['rb']>>4==1 and m['rb']&15 and 3<=v['actualTemperature']<=42 and stamp>0
  wait=((stamp-1)*37*8%1200+1200-t%1200)%1200;assert wait==v['actualDistanceToNextBroodWindow']and wait>0 and (mode==6 or wait<=672)
  assert 0<=p<90000 and 0<=j<90000 and p!=j and max(abs(p//300-j//300),abs(p%300-j%300))<=1 and b['openingTick']<=t<=b['openingTick']+76800
  assert (food['species']in ('Seed','TreeSeed'))==seed
  if seed:assert v['actualProtectedSeedOwner']is not None
 actual=b['actualAllMiteMealReceipts'];lookup=collections.defaultdict(list)
 for v in actual:lookup[v['actualTick'],v['actualMite'],v['actualMitePosition'],v['actualFoodPosition']].append(v)
 def key(v):return (v['actualTick'],v['actualMite'],v['actualMitePosition'],v['actualAdjacentPotentialFoodPosition'])
 def same(v,r):return r['actualMiteBefore']==v['actualMiteBefore'] and r['actualFoodBefore']==v['actualAdjacentPotentialFoodBefore']
 seed_ids={};owners=set();f0=set();kinds=collections.Counter();last=b['openingTick']
 for v in seed_rows:
  receipt(v,True);t=v['actualTick'];assert last<=t;last=t;assert not lookup[key(v)],('unexpected exact same eater/tick/seed coordinate meal',v,lookup[key(v)])
  prey=v['actualProtectedSeedOwner'];seed_ids[prey]=min(t,seed_ids.get(prey,t));owners.add(v['actualMite']);kinds[v['actualAdjacentPotentialFoodBefore']['species']]+=1
  if v['actualMite']in roster:f0.add(v['actualMite'])
 restored=[];paid=collections.defaultdict(lambda:[0,0,0,0])
 for v in restore:
  receipt(v,False);rr=[r for r in lookup[key(v)]if same(v,r)];assert len(rr)==1
  r=rr[0];f=r['actualFoodBefore']['species'];gain=r['actualGainEWN'];assert gain[0]>0
  a0=paid[f];a0[0]+=1
  for i,x in enumerate(gain,1):a0[i]+=x
  restored.append(r)
 assert len({(r['actualMite'],r['actualTick'])for r in restored})==len(restored)
 actually_later_eaten=sorted({r['actualFoodIdentity']for r in actual if r['actualFoodBefore']['species']in ('Seed','TreeSeed')and not r['actualPartial']and r['actualFoodIdentity']in seed_ids and r['actualTick']>=seed_ids[r['actualFoodIdentity']]})
 n=9;prior_first=None
 if first is not None:
  receipt(first,True);assert seed_rows and seed_rows[0]==first;t=first['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for k,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [v for v in a[k]if v[tk]<t]==[v for v in b[k]if v[tk]<t]
  norm={k:v for k,v in first.items()if k!='actualProtectedSeedOwner'};norm['actualAppetiteMode']=mode-2
  prior=[v for v in old_comparison['actualMatchedRealImmediateMeals']if v['actualRestoredOpportunity']==norm];assert len(prior)==1
  prior_first=prior[0]['actualSameUpdatePaidMeal'];assert prior_first['actualFoodIdentity']==first['actualProtectedSeedOwner']and not prior_first['actualPartial']and prior_first['actualFoodBefore']['species']in ('Seed','TreeSeed')and prior_first['actualFoodAfter']['species']in ('Empty','Organic')and prior_first['actualGainEWN'][0]>0
 else:
  assert not seed_rows and daytable(A)==daytable(B)
  ignore=('actualR351ReadyAppetiteSkips','actualR351FirstReadyOverride','actualR352SingleMineralAdjacentPotentialRestored','actualR352FirstSingleMineralAppetiteRestored','actualR353FirstSeedPriorityProtected','actualR353SeedPriorityPotentialProtected')
  assert {k:v for k,v in a.items()if k not in ignore}=={k:(a['arm']if k=='arm'else v)for k,v in b.items()if k not in ignore}
 return {'environment':env,'arm':b['arm'],'actualPriorR352SameScope':old,'actualSelectedSeedAppetitePriority':new,'actualSeedPriorityPotentialUpdatesNotLifetimeSeedsSaved':len(seed_rows),'actualDistinctRealProtectedSeedOwners':len(seed_ids),'actualDistinctEaterOwners':len(owners),'actualDistinctF0Owners':len(f0),'actualPotentialByRealSeedType':dict(kinds),'actualPreviouslyProtectedSeedOwnersActuallyConsumedLaterOrSameTick':actually_later_eaten,'actualRemainingNonseedRestoredMeals':len(restored),'actualRemainingNonseedRestoredMealPaidEWNByFood':dict(paid),'actualFirstProtectedSeedPriority':first,'actualPriorSameStateFirstActualWholeSeedMeal':prior_first,'actualPriorSameCompleteDailyPrefix':n,'actualOriginalMaterialIdentityClosed':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='3775a4795662f9b20ef89dfacae44a46549e3a9b8e63eb048db079d58359bee6';hist=read(prior/'summary.json');results=[];binary=None
  for env in ('grassland','wetland'):
   for mode in ('near','broad'):
    f=raw/('r353-f0-'+env+'-ready-'+mode+'-spare-seed-priority');seal(f);r=read(f/'comparison.json');assert r['actualOriginalMaterialIdentityClosed']and r['environment']==env and r['arm']==arm0+mode+'-spare-seed-priority';assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
    prev=next(v for v in hist['actualFourNewSpareMineralAppetiteFields']if v['environment']==env and v['arm']==arm0+mode+'-spare');assert r['actualPriorR352SameScope']==prev['actualSpareMineralAppetite'];r['actualOriginalR348SameOpening']=prev['actualOriginalR348SameOpening'];r['actualPriorR351SameOpening']=prev['actualPriorR351SameScope'];results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualFourRealSelectedSeedPriorityFields':results,'actualOldR352R351R348NotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
