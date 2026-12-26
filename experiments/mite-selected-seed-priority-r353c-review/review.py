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
SOURCE_HEAD='d47353a95906d99ec83dfcee5414b5a29effc9f1'
seals={('grassland','near'):'efe0a1b18d518650a6a171e5d0689dcf63ddaf32b6601c4e2f00dba49ad14f5e',('grassland','broad'):'1598471ac338713b337c72cfafc2db598a8a5fb1ef2abe2bf67a09a3da326e90',('wetland','near'):'ecf6063a1433950df8fe995ee21bec927e0abc861c5d8ac1b896494dd5e654b2',('wetland','broad'):'a75272cdd18d5f4685af32da6d13a85cd40d08da8d1863624c97dc25eca6e32f'}
arm0='crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-'
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];mode_name=a['arm'].split('-')[-2];assert mode_name in ('near','broad')and a['arm']==arm0+mode_name+'-spare' and b['arm']==a['arm']+'-seed-priority';mode=5 if mode_name=='near'else 6
 assert digest(A/'evidence.sha256')==seals[env,mode_name] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[SOURCE_HEAD,*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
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
 restored=[];hidden=[];paid=collections.defaultdict(lambda:[0,0,0,0])
 for v in restore:
  receipt(v,False);rs=lookup[key(v)];rr=[r for r in rs if same(v,r)]
  if len(rr)==0:
   # The originally observed visible target is Plant, but the real engine
   # consumes an independently tracked same-coordinate shared-bed Seed first.
   # This is an actual adverse paid whole Seed, NOT a preserved/Plant meal.
   assert len(rs)==1 and v['actualAdjacentPotentialFoodBefore']['species']=='Plant'
   r=rs[0];assert r['actualMiteBefore']==v['actualMiteBefore'] and r['actualFoodBefore']['species']=='Seed' and r['actualFoodIdentity'] is not None
   assert not r['actualPartial'] and r['actualFoodAfter']['species'] in ('Empty','Organic') and r['actualGainEWN'][0]>0 and r['actualGainEWN'][2]>0
   hidden.append({'actualVisiblePlantPotential':v,'actualWholeSharedSeedPaidMeal':r});continue
  assert len(rr)==1
  r=rr[0];f=r['actualFoodBefore']['species'];gain=r['actualGainEWN'];assert gain[0]>0
  a0=paid[f];a0[0]+=1
  for i,x in enumerate(gain,1):a0[i]+=x
  restored.append(r)
 assert len({(r['actualMite'],r['actualTick'])for r in restored})==len(restored)
 assert len(hidden)==int(env=='grassland' and mode_name=='broad') and len(restored)+len(hidden)==len(restore)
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
 return {'environment':env,'arm':b['arm'],'actualPriorR352SameScope':old,'actualSelectedSeedAppetitePriority':new,'actualSeedPriorityPotentialUpdatesNotLifetimeSeedsSaved':len(seed_rows),'actualDistinctRealProtectedSeedOwners':len(seed_ids),'actualDistinctEaterOwners':len(owners),'actualDistinctF0Owners':len(f0),'actualPotentialByRealSeedType':dict(kinds),'actualPreviouslyProtectedSeedOwnersActuallyConsumedLaterOrSameTick':actually_later_eaten,'actualRemainingNonseedRestoredMeals':len(restored),'actualVisiblePlantPotentialButPaidWholeSharedSeed':hidden,'actualRemainingNonseedRestoredMealPaidEWNByFood':dict(paid),'actualFirstProtectedSeedPriority':first,'actualPriorSameStateFirstActualWholeSeedMeal':prior_first,'actualPriorSameCompleteDailyPrefix':n,'actualOriginalMaterialIdentityClosed':True}
if __name__=='__main__':
 raw,previous,prior_summary,build,physical,out=map(Path,sys.argv[1:])
 native_hash='20636ba5c8c429dd9535192cfa325fe1c6c5239d4bba02ffb2bdc03b19aee867'
 actual_seals={('grassland','near'):'8d66af2a4418f0eaefe773249961e8006496b93a1b5bc0c6981df667e24e275e',('grassland','broad'):'8ca5a052017d2ed9eddeb768952b3dc3b85df8c2cc67ccbf109b5d6a3633564c',('wetland','near'):'5427b57d78f6ba2312638adc7676004fd14770f44ecaf9063919de20d1f71b33',('wetland','broad'):'748664ff186710e84a295d1a27dec2dc9b443da8ab15f87f38761c741eb50c25'}
 seal(build)
 assert digest(build/'evidence.sha256')=='da3140e04bd53f807987dbfebe8f9e2edefe607bc14bb7ea7ebd3ce48e13f3ea'
 assert (build/'source').read_text().splitlines()==[SOURCE_HEAD,*source[1:]] and digest(build/'sandtable-native')==native_hash
 observer=(build/'mite_window_observation.rs').read_text();assert 'A parked Seed is observed inside actual fauna::eat after' in observer
 import hashlib
 src=physical/'crate/src/shared_bed.rs';buf=src.read_bytes()
 assert hashlib.sha1(b'blob '+str(len(buf)).encode()+b'\0'+buf).hexdigest()=='42a6e3e1c1093708a7b7bac5e0a485023cbd2f82'
 assert 'u.cells[k].species!=Plant' in buf.decode() and 'q.cell.species==Seed' in buf.decode() and 'let host=pop(u,k);put(u,k,q);' in buf.decode() and 'let left=pop(u,k);put(u,k,host);'in buf.decode()
 assert digest(prior_summary/'summary.json')=='3775a4795662f9b20ef89dfacae44a46549e3a9b8e63eb048db079d58359bee6';hist=read(prior_summary/'summary.json');results=[]
 out.mkdir(exist_ok=True)
 for env in ('grassland','wetland'):
  for mode in ('near','broad'):
   A=previous/('r352-f0-'+env+'-ready-'+mode+'-spare');B=raw/('r353-f0-'+env+'-ready-'+mode+'-spare-seed-priority')
   seal(A);seal(B);assert digest(B/'evidence.sha256')==actual_seals[env,mode] and (B/'binary.sha256').read_text().strip()==native_hash
   r=pair(A,B)
   if env=='wetland':
    assert {k:v for k,v in r.items()if k!='actualVisiblePlantPotentialButPaidWholeSharedSeed'}==read(B/'comparison.json') and not r['actualVisiblePlantPotentialButPaidWholeSharedSeed']
   else:assert not (B/'comparison.json').exists()
   prev=next(v for v in hist['actualFourNewSpareMineralAppetiteFields']if v['environment']==env and v['arm']==arm0+mode+'-spare');assert r['actualPriorR352SameScope']==prev['actualSpareMineralAppetite'];r['actualOriginalR348SameOpening']=prev['actualOriginalR348SameOpening'];r['actualPriorR351SameOpening']=prev['actualPriorR351SameScope'];results.append(r)
   (out/(env+'-'+mode+'.json')).write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
 assert sum(len(r['actualVisiblePlantPotentialButPaidWholeSharedSeed'])for r in results)==1
 (out/'summary.json').write_text(json.dumps({'actualSource':SOURCE_HEAD,'actualSupplementOnlyWorkflowHead':os.environ['GITHUB_SHA'],'actualNativeBinary':native_hash,'actualFourRealSelectedSeedPriorityFields':results,'actualExactSharedSeedAdverseReceipts':1,'actualOldR352R351R348NotRerun':True,'actualR353PhysicalFieldsNotRerun':True,'actualOriginalWetChecksUnchanged':True,'actualOriginalGrassCheckerFailuresRetained':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')