from pathlib import Path
import json,hashlib,sys,collections
OLD='5548cfa0c9e2468d8f2d7223b7e242eab40bb03d'
SEALED={"13":{"0.json":"be49f4beff2a7229e2fdf03a59410425f81faa7414e1cff929de3a5533bcdd3d","1.json":"7706dfb1e9255840be143ee28507947d85e62d5a02e0405c51d1e91fc764fcdc","2.json":"579ffd72203343c17764c0a793c7e3436ed9c80fe4e13d64c1c1217add6dcecd","3.json":"b7ca4be62dbe21b2c81c7ed0b871c4f33d2af14de8072728c79d1a38f857b5a6","4.json":"683fe5575fe501cd9d0b935489d9eaa15599661c43b19410bfaa148c8c581344","5.json":"fa5aaa5c1a301e1300bc7f9d617b5510259eed80a40b272371aa979d8b5384ce","6.json":"9e75cc3d1bb6b402301db5bfb638bab837baf47737ef72fe424b1367ab3a6791","limits.json":"613a08f50436e890b5b446fd7bcec1ea919fbb2b24504d8368e75bd4e32c4eb6"},"14":{"0.json":"ecee6b4e15d425816f3075edeb9fabb320ceb079e2f7d9dfe1115ee838027c6a","1.json":"f9f39d9a4a9f05e57416bdd763c8795e8bc89f03b149b52beea904b344c8333e","2.json":"ba9e1750f915867f946e80f4e764880ef2499abe09e98d8b36c9fca30243b545","3.json":"9ae70caf6591ccb46922ee7043d25e931188b792303a678ba5b9cada53df1c72","4.json":"79109ede1e9a688856d657f46e6b8d1f65989e26d61ec96452e5f2fc4f64e78b","5.json":"abcbea1d5049e436a3a35e0405bafabb58ca17874afbca6b5d9c9a8b845bcd4d","6.json":"758edd5bf5c6651e49f1d37c8c1fc0279376ef12cc3a4bfb5e4bf64b21a30fe7","limits.json":"c6543511b613fbdf48f0cdc9a840ca17cd851134ec3e0e0f5db2028fb753001b"},"15":{"0.json":"d1f116a7e764c1d2432fd952aa2bc2fe9d87d9b5c3ca3e61df055c2ba7a2c69b","1.json":"54d045fea99a13d1a7502486a70ce3385593676e0fa465c711caefe758a4f488","2.json":"004c48aba74ec361263ac21d56369277583a5a30191d45ec388ea5cf7256a86d","3.json":"1f895563484eba4cf13b0a3fc1ffa09fdf8a82ca9e9373f9b3e704fcf87446bd","4.json":"bb65066c2ad999ebf87435f3ba1625c9694d5e2216c621a909f2ef11f40f0763","5.json":"edab573f02cca7305fbf1522d744227db73a24f74dd3ecdc4282eebb30b3968d","6.json":"0eb0763149a134a69e4671dd7cb1fc7050d8a1da7f1ad8df2ba58e216b6fc018","limits.json":"c6a190c3a700c784993e2a826031a70e4f17036c4a1c54a830709b554fe8c587"},"17":{"0.json":"8939039a4d6f7488d485360aeb53efa040f7734e3f1dadf29c299ba59dbaeea2","1.json":"7610307e0898f927be0b7b2e4890d74e259acb5efb7faac5d211ba3db24e3def","2.json":"af980418541dfb338d1826ec4a99ecdf32e55ac88690746de4f337470f9e99e9","3.json":"5c90ce9204e462be69ffad35b7105bdf1f65843b8f11470403db27069bcde84f","4.json":"95cbf59c8502fbbef2c8d7a9f24bbaa179ef69b288de5b5f1725b6012b56806d","5.json":"c3667f82af4d166f589faf15d93d0ac7a2bebfc7d90e7da6fc4b5fcb1013794c","6.json":"5c519ce1c22399ec51efe27ddeac697099de5c1995f5ed69d22306fdfe5aa7f7","limits.json":"7b18584e4c317978215b075d42c2f671f5bebaecc9d1dcf499fe64b41c12a4b4"},"18":{"0.json":"fb4c08eb65595e6dae2e48abbdd1dc0e61310247920397062bf12aacaa515e52","1.json":"353e871e74a115c6cd1c58b312828775f6e6d99cb217a9db20e77dae51e003e4","2.json":"5a42f9e0f5567898c7904bd61f11e109b29bc0e6469aa2b5e0f0dd0f8d7ca60b","3.json":"2957beae4f0b545ad5de1e10befa7dbf5782e21bae3216512ebd25d2e94bbfed","4.json":"29c0f3cd9e00216963595078a51b1875c43a30c1502e11d069dd2b96c95552dd","5.json":"084bedfdcb202b1ababf33265c22a192b7a8e7462e175362e76d33a9c96d1cab","6.json":"db1a4d34716b9b7daac58940241f28080a37826796f4ca2d6bc112afd9ac297d","limits.json":"b16639849c8787407236425ab8115b31609d8a1c7d82522de9e34ca4909b7aac"}}
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
read=lambda p:json.loads(p.read_bytes())
def world_metrics(state,limits,start):
 r=state['trial']['records'];pos=state['trial']['positions'];c=state['cells'];h=26
 f0={i for i,x in enumerate(r)if x['species']=='Plant'and x['parent']is None and not x['arrival']and x['birth']==start}
 m0={i for i,x in enumerate(r)if x['species']=='Mite'and x['parent']is None and not x['arrival']and x['birth']==start}
 assert len(f0)==25 and len(m0)==4 and len(c)==len(pos)==40*26
 seeds={i for i,x in enumerate(r)if x['species']=='Seed'and not x['arrival']and x['parent']in f0 and x['birth']<r[x['parent']]['birth']+limits[x['parent']][1]}
 g1={i for i,x in enumerate(r)if x['species']=='Plant'and x['parent']in seeds}
 allseeds={i for i,x in enumerate(r)if x['species']=='Seed'and x['parent']is not None and r[x['parent']]['species']=='Plant'}
 mites={i for i,x in enumerate(r)if x['species']=='Mite'and x['parent']is not None}
 def edges(i):return [i+1 if i%h+1<h else None,i-h if i>=h else None,i+h if i+h<len(c)else None,i-1 if i%h>0 else None]
 def ns(i):return [v for v in edges(i)if v is not None]
 rooted={i for i,v in enumerate(c)if v['species']=='Plant'and any(c[j]['species']in ('Soil','Organic')for j in edges(i)[:3]if j is not None)}
 queue=collections.deque(rooted)
 while queue:
  i=queue.popleft();own=pos[i];assert own is not None
  for j in ns(i):
   if j not in rooted and c[j]['species']=='Plant'and pos[j]==own:rooted.add(j);queue.append(j)
 edible={i for i in rooted if c[i]['ra']>=46 and any(c[j]['species']in ('Empty','Mite','Fungus')for j in ns(i))}
 cause=lambda p:dict(collections.Counter(r[i]['finish'][1]if r[i]['finish']else 'Alive' for i in p))
 return {'actualTrueDirectF0GrassSeedsWithinNormalLife':len(seeds),'actualTrueDirectF0SeedCauses':cause(seeds),'actualTrueDirectG1PlantBirths':len(g1),'actualDirectG1Causes':cause(g1),
 'actualLivingF0Grass':sum(r[i]['finish']is None for i in f0),'actualLivingG1Grass':sum(r[i]['finish']is None for i in g1),
 'actualDirectG1RootedOwners':len({pos[i]for i in rooted}&g1),'actualDirectG1EdibleOwners':len({pos[i]for i in edible}&g1),
 'actualDirectG1RootedEdibleCells':sum(pos[i]in g1 for i in edible),'actualAllRootedEdibleCells':len(edible),'actualF0RootedEdibleCells':sum(pos[i]in f0 for i in edible),
 'actualAllTrueParentGrassSeeds':len(allseeds),'actualAllTrueParentMiteOffspring':len(mites),'actualTrueMiteF0DirectOffspring':sum(r[i]['parent']in m0 for i in mites),
 'actualObservedF0GrassTicks':sum((r[i]['finish'][0]if r[i]['finish']else state['ticks'])-r[i]['birth']for i in f0),
 'actualObservedF0MiteTicks':sum((r[i]['finish'][0]if r[i]['finish']else state['ticks'])-r[i]['birth']for i in m0)}
def verify_old(old,seed):
 seal=SEALED[str(seed)];assert all(sha(old/n)==h for n,h in seal.items())
 lim=read(old/'limits.json');summ={};prev=None;run=None
 for j,d in enumerate((None,None,10,20,30,40,50)):
  q=read(old/f'{j}.json')
  if j==0:
   run=q['run'];prev=run['initial'];assert run['sha']==OLD and run['seed']==seed and run['season']==3 and not run['no_expiry']
  assert q['index']==j and q['run']==run and q['previous']==prev
  prev=sha(old/f'{j}.json');assert (old/f'{j}.sha256').read_text().strip()==prev
  if d is not None:summ[str(d)]=world_metrics(q['state'],lim,run['start'])
 return {'actualOldSource':OLD,'actualOldWorldSeals':seal,'actualOldSnapshots':summ,'actualOldNormalLimitPrefix':lim[:30],'actualOldOpeningState':read(old/'0.json')['state'],'actualOldLedger':run['ledger'],'actualOldStart':run['start']}
def verify_new(p,old):
 e=read(p/'experiment.json');assert e['actualBaseColdSource']==OLD and e['actualSingleReadySeedAppetiteFactor'] and e['actualInitialWorldWasRestoredNotRerun'] and e['actualOriginalProcessBoundariesPreserved']
 assert not e['actualNoExpiry'] and e['actualQuarterMode']==0 and not e['actualSharedBedTestFlag'] and e['actualLedger']==old['actualOldLedger']
 seed=e['actualSeed'];assert e['actualOriginalOpeningSegmentSHA']==old['actualOldWorldSeals']['0.json'] and e['actualOriginalStart']==old['actualOldStart']
 lim=read(p/'limits.json');assert lim[:30]==old['actualOldNormalLimitPrefix']
 records=read(p/'6.json')['state']['trial']['records'];assert len(lim)==len(records)
 days=[None,None,10,20,30,40,50];prev=e['actualOpeningStateSHA'];summ={}
 for j,row in enumerate(e['actualSevenNewChainStates']):
  f=p/row['file'];q=read(f)
  assert row['index']==q['index']==j and row['sha256']==sha(f)==(p/f'{j}.sha256').read_text().strip() and q['previous']==prev
  assert q['actualResearchHead']==e['actualResearchHead'] and q['actualBaseColdSource']==OLD and q['actualOriginalOpeningSegmentSHA']==e['actualOriginalOpeningSegmentSHA']
  assert q['actualOriginalStart']==e['actualOriginalStart'] and q['actualSeed']==seed and q['actualLedger']==e['actualLedger']
  assert q['state']['ticks']==row['actualTick'] and q['state']['trial']['no_expiry'] is False
  if j==0:assert q['state']==old['actualOldOpeningState']
  if days[j] is not None:summ[str(days[j])]=world_metrics(q['state'],lim,e['actualOriginalStart'])
  prev=sha(f)
 assert j==6 and prev==e['actualFinalHead']
 new_daily={}
 for q in e['actualExtraDailySnapshots']:
  f=p/q['file'];assert sha(f)==q['sha256'];state=read(f);assert state['ticks']==q['actualTick']==e['actualOriginalStart']+q['day']*9600
  new_daily[str(q['day'])]=world_metrics(state,lim,e['actualOriginalStart'])
 assert set(new_daily)==set(map(str,[*range(31,40),41,42]+(list(range(2,8))if e.get('actualSingleNewMildShelteredPaidBroodFactor')else [])))
 x=read(p/'appetite.json');assert x['actualSeedWaitEnabled'] and x['actualPassiveMealMeasurement'] and x['waitEventsNotDistinctSeedOrProofItWasSaved']
 total=0;seeds=set();mites=set();pairs=set()
 for row in x['actualWaitPairs']:
  m,s=row['actualMite'],row['actualSeed'];assert (m,s)not in pairs;pairs.add((m,s));seeds.add(s);mites.add(m)
  assert records[m]['species']=='Mite'and records[s]['species']=='Seed'
  assert row['actualSeedBirth']==records[s]['birth']and row['actualSeedParent']==records[s]['parent']and row['actualSeedFinish']==records[s]['finish']
  a,b=row['actualFirstMiteBefore'],row['actualFirstSeedBefore'];assert a['species']=='Mite'and b['species']=='Seed'
  assert 72<=a['ra']<=79 and a['rb']&15>0 and a['rb']>>4>0 and 3<=row['actualMiteTemp']<=42
  assert e['actualOriginalStart']<=row['actualFirstTick']<=row['actualLastTick']<=e['actualOriginalStart']+50*9600 and row['actualWaitEvents']>0
  total+=row['actualWaitEvents']
 assert total==x['actualWaitEventCount']
 consumed=set();needs=collections.Counter();ready_at_meal=0
 for row in x['actualUniqueConsumedSeeds']:
  s,m=row['actualSeed'],row['actualMite'];assert s not in consumed;consumed.add(s)
  assert records[m]['species']=='Mite'and records[s]['species']=='Seed'and records[s]['finish']==[row['tick'],'Eaten']
  assert row['actualSeedBirth']==records[s]['birth']and row['actualSeedParent']==records[s]['parent']
  a,b,c=row['actualMiteBefore'],row['actualSeedBefore'],row['actualMiteAfter'];assert a['species']==c['species']=='Mite' and b['species']=='Seed'
  assert type(row['actualMiteMatureBefore'])is bool and 0<row['actualMiteBirthStamp']<=65535
  need=(a['ra']<72,a['rb']&15==0,a['rb']>>4==0,not row['actualMiteMatureBefore'],not 3<=row['actualMiteTemperature']<=42)
  tag=','.join(k for k,v in zip(('energy','water','mineral','not-mature','unsuitable-temperature'),need)if v)or 'ready'
  needs[tag]+=1;ready_at_meal+=int(not any(need))
  assert c['ra']==min(100,a['ra']+30)
  assert (c['rb']&15)==(a['rb']&15)+min(b['rb']&15,6-(a['rb']&15))
  assert (c['rb']>>4)==(a['rb']>>4)+min((b['rb']>>4)+1,14-(a['rb']>>4))
 assert consumed=={i for i,r in enumerate(records)if r['species']=='Seed'and r['finish']and r['finish'][1]=='Eaten'}
 wait_seed_causes=dict(collections.Counter(records[s]['finish'][1]if records[s]['finish']else 'Alive' for s in seeds))
 return {'actualSeed':seed,'actualResearchHead':e['actualResearchHead'],'actualNewSnapshots':summ,'actualNewExtraDaySnapshotsNotOldReplay':new_daily,'actualOldSnapshots':old['actualOldSnapshots'],'actualOriginalExactSealedOpeningSHA':e['actualOriginalOpeningSegmentSHA'],'actualSevenTrueNewChainStates':True,'actualOldWorldHashes':old['actualOldWorldSeals'],'actualWaitEvents':total,'actualDistinctMiteSeedPairs':len(pairs),'actualDistinctSeedIdentitiesWaited':len(seeds),'actualDistinctMites':len(mites),'actualWaitedSeedObservedFinalCauses':wait_seed_causes,'actualAllRealGrassSeedEatenReceipts':len(consumed),'actualRealSeedMealPreNeedClasses':dict(needs),'actualStillReadyBeforeRealSeedMealCount':ready_at_meal,'actualAllRecordedSeedEatenCoveredAndPaid':True,'actualSameOpeningNotSameAfterIntervention':True,'actualNoClaimWaitedSeedsNecessarilySaved':True,'actualReferenceOnly25Grass4MiteFoundersPerWorld':True,'actualNoDefaultOrProduction':True}

R385={"13":{"actualSeedMeals":28,"actualWaitEvents":2,"comparisonSHA":"d80e2f2e391b7144ffa5373112b111433f54c0b072638f7f18774143442c6abb","memberCount":35,"rawAppetiteSHA":"6b1cb9a2eba1990a09967d8da78783dd622fa441a60a2510939459eeab277ff7","seal":"7f22dd94055e37f818d6967c2e0a8cebc2fae2a2b3bc55911649eb583e2b6c48"},"14":{"actualSeedMeals":35,"actualWaitEvents":3,"comparisonSHA":"c50db96b99cb55b42fd336e62cf2eb2ef42ceaac758c217f38b5a68033a7652d","memberCount":35,"rawAppetiteSHA":"889d80cf29ace5f9dc7f1449fde4976506d70d31bd6d74751d84332efc3df9b7","seal":"e2345eb04483b43bc566973f95073acb21219067915f74e4cdac84918440ea38"},"15":{"actualSeedMeals":51,"actualWaitEvents":6,"comparisonSHA":"63986048d2a9606fb31bf91b0f03da9e931d1282aafdf43cc86aeaecea7e36cf","memberCount":35,"rawAppetiteSHA":"2c97a5b62c5a9eb804b2fa836034d6ee8217ea350f838d46cfa304f109a7ee92","seal":"04687010ed08e7be1254b5fb13184c5d70659050a7b5b7986560955714490016"},"17":{"actualSeedMeals":34,"actualWaitEvents":3,"comparisonSHA":"aa816e4a283d995721791acd85249fb4ab0e3b70f4500545129747b6caf6722a","memberCount":35,"rawAppetiteSHA":"789f7c0e17d4d681060d111c4c7bcfedeb123f158e7a87b3f29739998cca7c64","seal":"c9d3c91fbc6043d89817dcb85c5c8db50e7b26737821ba28cfca23f9ef40c378"},"18":{"actualSeedMeals":36,"actualWaitEvents":21,"comparisonSHA":"894a70ae4b784e44c61a48f3d68c72565be06abf888cb266a648a01d814bfd77","memberCount":35,"rawAppetiteSHA":"89c28ca8b349a997d14e719cde942181cf598e62a40289df1533f861cd588846","seal":"de24920b963a8c21bda530f8ec01bc8036da3d1d0400e593e1a22c7d9b9aca68"}}
stamp=lambda tick:tick//1200%65535+1
def verified_cold_brood(p,base,r385):
 e=read(p/'experiment.json');assert e['actualSingleNewMildShelteredPaidBroodFactor'] and e['actualPreviousR385ResearchHead']=='c2d006ec924a343523d65a486b6650b49e78e0ea'
 now=verify_new(p,base);old_e=read(r385/'experiment.json');assert now['actualOriginalExactSealedOpeningSHA']==old_e['actualOriginalOpeningSegmentSHA']
 assert old_e['actualSeed']==now['actualSeed'] and old_e['actualResearchHead']=='c2d006ec924a343523d65a486b6650b49e78e0ea'
 for l in (r385/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha(r385/n.removeprefix('./'))==h
 m=R385[str(now['actualSeed'])];assert sha(r385/'evidence.sha256')==m['seal'] and sha(r385/'comparison.json')==m['comparisonSHA'] and sha(r385/'appetite.json')==m['rawAppetiteSHA']
 before=verify_new(r385,base);assert before==read(r385/'comparison.json')
 assert read(p/'0.json')['state']==read(r385/'0.json')['state']
 final=read(p/'6.json')['state'];records=final['trial']['records'];lim=read(p/'limits.json')
 f0={i for i,r in enumerate(records)if r['species']=='Mite'and r['parent']is None and not r['arrival']and r['birth']==e['actualOriginalStart']};assert len(f0)==4
 x=read(p/'cold-brood.json');assert x['actualMildShelteredPaidBroodEnabled'] and x['actualEveryBirthPaysExisting36EOneMineralAndRealWaterShare']and x['windowObservationNotProofAnyOtherOpportunityOrSurvivingOffspring']
 windows={};true_total=0;initial_windows=set();initial_ready=set()
 for w in x['actualReachedRealColdBroodWindowObservations']:
  i,t=w['actualParent'],w['tick'];r=records[i];true_total+=1;assert r['species']=='Mite'and r['birth']==w['actualParentNormalBirth']and r['parent']==w['actualParentParent']
  assert r['birth']<=t and(not r['finish']or r['finish'][0]>=t)
  st=w['actualStoredBirthStamp'];assert st==stamp(r['birth'])
  assert t%1200==((st-1)*37*8)%1200
  age=(stamp(t)+65535-st)%65535;jitter=(((st*0x97f4a7c1)&0xffffffff)>>16)%16;assert 2<=age<32+jitter
  a=w['actualMiteBefore'];assert a['species']=='Mite'and -4<=w['actualParentTemp']<=2 and type(w['actualWasResting'])is bool
  assert 0<=w['actualParentCoordinate']<40*26 and 0<=w['actualShelteredEmptyTargets']<=8
  assert w['actualResourceReady']==(a['ra']>=72 and a['rb']&15>0 and a['rb']>>4>0)
  key=i,t;windows.setdefault(key,[]).append(w)
  if i in f0:
   initial_windows.add(key)
   if w['actualResourceReady']and w['actualShelteredEmptyTargets']>0:initial_ready.add(key)
 babies=set();initial_paid=set();initial_child_causes=collections.Counter();actual_all_causes=collections.Counter()
 for r in x['actualColdPaidBirths']:
  p0,c,t=r['actualParent'],r['actualChild'],r['tick'];assert c not in babies;babies.add(c)
  assert (p0,t)in windows and any(w['actualResourceReady']and w['actualShelteredEmptyTargets']>0 for w in windows[p0,t])
  assert records[p0]['species']==records[c]['species']=='Mite' and records[c]['parent']==p0 and records[c]['birth']==t
  assert r['actualParentNormalBirth']==records[p0]['birth']and r['actualParentParent']==records[p0]['parent']and r['actualChildFinish']==records[c]['finish']
  assert r['actualParentBirthStampUnchanged']==stamp(records[p0]['birth']) and r['actualChildBirthStamp']==stamp(t)
  a,b,child=r['actualParentBefore'],r['actualParentAfter'],r['actualChildAtBirth'];assert a['species']==b['species']==child['species']=='Mite'
  assert a['ra']>=72 and a['rb']>>4>0 and a['rb']&15>0
  share=int(a['rb']&15>=2);assert b['ra']==a['ra']-36 and child['ra']==35
  assert b['rb']>>4==(a['rb']>>4)-1 and child['rb']>>4==0 and (b['rb']&15)==(a['rb']&15)-share and child['rb']&15==share
  assert -4<=r['actualParentTemperature']<=2 and -4<=r['actualDestinationBeforeTemperature']<=45
  u,v=r['actualParentCoordinate'],r['actualChildCoordinate'];assert 0<=u<1040 and 0<=v<1040 and u!=v and max(abs(u//26-v//26),abs(u%26-v%26))<=1
  assert r['actualRealDestinationNaturalBed']in ('Soil','Organic','Wood','Plant','Fungus','TreeRoot','TreeStem','TreeLeaf')
  cause=records[c]['finish'][1]if records[c]['finish']else 'Alive';actual_all_causes[cause]+=1
  if p0 in f0:
   assert t<records[p0]['birth']+lim[p0][1];initial_paid.add(c);initial_child_causes[cause]+=1
 direct={i for i,r in enumerate(records)if r['species']=='Mite'and r['parent']in f0}
 assert all(records[i]['birth']<records[records[i]['parent']]['birth']+lim[records[i]['parent']][1]for i in direct)
 assert initial_paid<=direct
 eligible={k for k,ws in windows.items()if any(w['actualResourceReady']and w['actualShelteredEmptyTargets']>0 for w in ws)}
 if not eligible:
  for j in range(7):assert read(p/f'{j}.json')['state']==read(r385/f'{j}.json')['state']
  for day in (*range(31,40),41,42):assert read(p/f'day-{day}.json')==read(r385/f'day-{day}.json')
  assert (p/'limits.json').read_bytes()==(r385/'limits.json').read_bytes()
 return {'actualSeed':now['actualSeed'],'actualResearchHead':now['actualResearchHead'],'actualR385BeforeResearchHead':before['actualResearchHead'],'actualSameSealedInitialPhysicalState':True,'actualReachedWindowEventRows':true_total,'actualDistinctReachedParentWindowPairs':len(windows),
  'actualReachableResourceReadyColdWindowPairs':len(eligible),'actualF0ReachedColdWindowPairs':len(initial_windows),'actualF0ResourceAndRealShelteredTargetReadyWindowPairs':len(initial_ready),
  'actualColdPaidBirthsAllGenerations':len(babies),'actualTrueColdPaidDirectF0Births':len(initial_paid),'actualAllTrueDirectMiteF0BirthsWithinOriginalNormalLife':len(direct),'actualColdPaidDirectF0ChildObservedCauses':dict(initial_child_causes),'actualAllColdPaidChildObservedCauses':dict(actual_all_causes),
  'actualExistingReal36EOneMineralAndWaterSharePaymentBirthVerified':True,'actualNoEligibleWindowAllPhysicalStatesExactlyPriorIfZero':not eligible,'actualOldSealedR385ComparisonSHA':m['comparisonSHA'],
  'actualBeforeR385Snapshots':before['actualNewSnapshots'],'actualNewR388Snapshots':now['actualNewSnapshots'],'actualBeforeR385ExtraDays':before['actualNewExtraDaySnapshotsNotOldReplay'],'actualNewR388ExtraDays':now['actualNewExtraDaySnapshotsNotOldReplay'],
  'actualBeforeSeedMeals':before['actualAllRealGrassSeedEatenReceipts'],'actualNewSeedMeals':now['actualAllRealGrassSeedEatenReceipts'],'actualNoOldSimulationReplayOrDefault':True}
def aggregate(rows,left,right,days):
 out={}
 for day in days:
  key=next(iter(rows[0][left].values()));metrics={}
  for k,v in key.items():
   if isinstance(v,int):metrics[k]=[sum(x[left][day][k]for x in rows),sum(x[right][day][k]for x in rows)]
   else:
    c=[]
    for name in (left,right):
     q=collections.Counter()
     for x in rows:q.update(x[name][day][k])
     c.append(dict(q))
    metrics[k]=c
  metrics['actualWorldsWithDirectG1EdibleAfterF0Gone']=[sum(x[fld][day]['actualLivingF0Grass']==0 and x[fld][day]['actualDirectG1EdibleOwners']>0 for x in rows)for fld in (left,right)]
  metrics['actualWorldsWithoutAnyRootedEdibleGrass']=[sum(x[fld][day]['actualAllRootedEdibleCells']==0 for x in rows)for fld in (left,right)]
  out[day]=metrics
 return out

R388={"13":{"seal":"eedd93622314cbb1826c9684dc15f8db340d40ee817d0deb7806acad9678686d","comparisonSHA":"2922ea2c55567013361e106bfaf54ecc81075fae6b1b01a6cd6f3a56e8d50823"},"14":{"seal":"f4057ec74bb610b69eb7e2aa6f737e8550b062230101393235aeb7a9277de1f4","comparisonSHA":"ea5751473b7f5fcdfe54b690c953915a9174eae81ac07109a134efa8f7436455"},"15":{"seal":"e1360b48dc295d4061a9bbe3c19a17ff60480118ae063a634b1a583ae1d22dc0","comparisonSHA":"2eb6423481eb1f2afdb497bced18da624411a34cba35dd54d388b6972b259263"},"17":{"seal":"ce63ccf43dbf13dae4d705e120af56b1d2d3a0a18999c9c537bd47ec5d26378a","comparisonSHA":"0e1fc48c7aa64939a9197f8f6dc3bd39fbbec11b4cf0fda9f20918066e9c05a7"},"18":{"seal":"5cf34ff9954da25b15a16cff13cb812aa2a4de4cb9d3863ec3b6e4c9f7ff7bb2","comparisonSHA":"7fd15f29a1e304fd1a83716fdaba8ae170dcd73d45c15f0c26730061c761343a"}}
NATURAL={'Soil','Organic','Wood','Plant','Fungus','TreeRoot','TreeStem','TreeLeaf'}
UNSUPPORTED={'Empty','Water','Steam','Cloud','Gas','Oil','Acid'}
def verified_r390(p,base,r385,r388):
 e=read(p/'experiment.json');assert e['actualSingleNewOrdinarySupportFallback'] and e['actualPreviousR388ResearchHead']=='2afd34b652fba5cdd6a474a9c5e18b61174a5511'
 now=verify_new(p,base);prior=verified_cold_brood(r388,base,r385);assert prior==read(r388/'comparison.json')
 for l in (r388/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha(r388/n.removeprefix('./'))==h
 m=R388[str(now['actualSeed'])];assert sha(r388/'comparison.json')==m['comparisonSHA'] and sha(r388/'evidence.sha256')==m['seal']
 assert read(p/'0.json')['state']==read(r388/'0.json')['state']
 f=read(p/'6.json')['state']['trial']['records'];lim=read(p/'limits.json')
 f0={i for i,r in enumerate(f)if r['species']=='Mite'and r['parent']is None and not r['arrival']and r['birth']==e['actualOriginalStart']};assert len(f0)==4
 x=read(p/'cold-brood.json');assert x['actualMildShelteredPaidBroodEnabled'] and x['actualOrdinarySupportFallbackEnabled'] and x['actualEveryBirthPaysExisting36EOneMineralAndRealWaterShare']
 windows={};reasons=collections.Counter();native_ready=set();ordinary_ready=set();f0_natural=set();f0_ordinary=set();f0windows=set()
 for w in x['actualReachedRealColdBroodWindowObservations']:
  t,i=w['tick'],w['actualParent'];p0=f[i];a=w['actualMiteBefore'];st=w['actualStoredBirthStamp']
  assert p0['species']==a['species']=='Mite' and p0['birth']==w['actualParentNormalBirth']and p0['parent']==w['actualParentParent']
  assert p0['birth']<=t and(not p0['finish']or p0['finish'][0]>=t) and st==stamp(p0['birth']) and t%1200==((st-1)*37*8)%1200
  age=(stamp(t)+65535-st)%65535;jitter=(((st*0x97f4a7c1)&0xffffffff)>>16)%16;assert 2<=age<32+jitter
  assert -4<=w['actualParentTemp']<=2 and type(w['actualWasResting'])is bool and 0<=w['actualParentCoordinate']<1040
  natural,ordinary,empty,mild,selected=(w[k]for k in ('actualShelteredEmptyTargets','actualOrdinaryNonNaturalSupportedTargets','actualEmptyAdjacentTargets','actualMildHazardSafeEmptyTargets','actualSelectedEligibleTargets'))
  assert 0<=natural+ordinary<=mild<=empty<=8 and selected==(natural or ordinary)
  ready=a['ra']>=72 and a['rb']&15>0 and a['rb']>>4>0;assert ready==w['actualResourceReady']
  k=(i,t);windows.setdefault(k,[]).append(w)
  if i in f0:
   f0windows.add(k)
   reason='+'.join(n for n,v in [('E<72',a['ra']<72),('W0',a['rb']&15==0),('N0',a['rb']>>4==0),('noNaturalOrOrdinaryTarget',selected==0)]if v)or 'eligible'
   reasons[reason]+=1
  if ready and natural:
   native_ready.add(k)
   if i in f0:f0_natural.add(k)
  if ready and not natural and ordinary:
   ordinary_ready.add(k)
   if i in f0:f0_ordinary.add(k)
 natural_births=set();ordinary_births=set();f0_natural_births=set();f0_ordinary_births=set();all_children=set();causes=collections.Counter()
 for z in x['actualColdPaidBirths']:
  i,c,t=z['actualParent'],z['actualChild'],z['tick'];assert c not in all_children;all_children.add(c)
  assert (i,t)in windows and f[c]['species']==f[i]['species']=='Mite' and f[c]['parent']==i and f[c]['birth']==t
  assert z['actualChildFinish']==f[c]['finish']and z['actualParentNormalBirth']==f[i]['birth']and z['actualParentParent']==f[i]['parent']
  a,b,child=z['actualParentBefore'],z['actualParentAfter'],z['actualChildAtBirth'];assert a['species']==b['species']==child['species']=='Mite'
  assert z['actualParentBirthStampUnchanged']==stamp(f[i]['birth']) and z['actualChildBirthStamp']==stamp(t)
  assert a['ra']>=72 and a['rb']>>4>0 and a['rb']&15>0
  share=int(a['rb']&15>=2);assert b['ra']==a['ra']-36 and child['ra']==35 and b['rb']>>4==(a['rb']>>4)-1 and child['rb']>>4==0 and (b['rb']&15)==(a['rb']&15)-share and child['rb']&15==share
  assert -4<=z['actualParentTemperature']<=2 and -4<=z['actualDestinationBeforeTemperature']<=45
  u,v=z['actualParentCoordinate'],z['actualChildCoordinate'];assert 0<=u<1040 and 0<=v<1040 and u!=v and max(abs(u//26-v//26),abs(u%26-v%26))<=1
  bed=z['actualRealDestinationNaturalBed']
  if bed in NATURAL:
   assert (i,t)in native_ready;natural_births.add(c)
   if i in f0:f0_natural_births.add(c)
  else:
   assert bed not in UNSUPPORTED and (i,t)in ordinary_ready;ordinary_births.add(c)
   if i in f0:f0_ordinary_births.add(c)
  if i in f0:
   assert t<f[i]['birth']+lim[i][1];causes[f[c]['finish'][1]if f[c]['finish']else 'Alive']+=1
 direct={i for i,r in enumerate(f)if r['species']=='Mite'and r['parent']in f0};assert f0_natural_births|f0_ordinary_births<=direct
 if not ordinary_ready:
  for j in range(7):assert read(p/f'{j}.json')['state']==read(r388/f'{j}.json')['state']
  for day in (*range(2,8),*range(31,40),41,42):assert read(p/f'day-{day}.json')==read(r388/f'day-{day}.json')
  assert (p/'limits.json').read_bytes()==(r388/'limits.json').read_bytes()
 return {'actualSeed':now['actualSeed'],'actualResearchHead':now['actualResearchHead'],'actualPriorR388ResearchHead':prior['actualResearchHead'],'actualSameSealedInitialPhysicalState':True,
 'actualReachedDistinctParentWindowPairs':len(windows),'actualF0ReachedDistinctWindowPairs':len(f0windows),'actualNaturalReadyPairs':len(native_ready),'actualOrdinaryFallbackReadyPairs':len(ordinary_ready),'actualF0NaturalReadyPairs':len(f0_natural),'actualF0OrdinaryFallbackReadyPairs':len(f0_ordinary),
 'actualNaturalPaidColdBirths':len(natural_births),'actualOrdinaryFallbackPaidColdBirths':len(ordinary_births),'actualF0NaturalPaidBirths':len(f0_natural_births),'actualF0OrdinaryFallbackPaidBirths':len(f0_ordinary_births),'actualAllTrueF0DirectBirths':len(direct),'actualF0ColdPaidChildCauses':dict(causes),'actualReachedF0Reasons':dict(reasons),
 'actualNaturalFirstAndRealSupportNoMaterialOrAgeChange':True,'actualNoFallbackEligibleAllOldPhysicsExactlyIfZero':not ordinary_ready,'actualBeforeR388Snapshots':prior['actualNewR388Snapshots'],'actualNewR390Snapshots':now['actualNewSnapshots'],'actualBeforeR388ExtraDays':prior['actualNewR388ExtraDays'],'actualNewR390ExtraDays':now['actualNewExtraDaySnapshotsNotOldReplay'],'actualBeforeSeedMeals':prior['actualNewSeedMeals'],'actualNewSeedMeals':now['actualAllRealGrassSeedEatenReceipts'],'actualNoPriorReplayOrDefault':True}
if sys.argv[1]=='field':
 p,old,r385,r388=map(Path,sys.argv[2:6]);seed=read(p/'experiment.json')['actualSeed'];base=verify_old(old,seed);v=verified_r390(p,base,r385,r388)
 (p/'comparison.json').write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
 raw,out=map(Path,sys.argv[2:4]);out.mkdir(exist_ok=True);rows=[]
 for d in sorted(raw.iterdir()):
  for l in (d/'evidence.sha256').read_text().splitlines():
   h,n=l.split(None,1);assert sha(d/n.removeprefix('./'))==h
  rows.append(read(d/'comparison.json'))
 assert len(rows)==5 and {x['actualSeed']for x in rows}=={13,14,15,17,18} and len({x['actualResearchHead']for x in rows})==1
 keys=['actualReachedDistinctParentWindowPairs','actualF0ReachedDistinctWindowPairs','actualNaturalReadyPairs','actualOrdinaryFallbackReadyPairs','actualF0NaturalReadyPairs','actualF0OrdinaryFallbackReadyPairs','actualNaturalPaidColdBirths','actualOrdinaryFallbackPaidColdBirths','actualF0NaturalPaidBirths','actualF0OrdinaryFallbackPaidBirths','actualAllTrueF0DirectBirths']
 v={'actualFiveNewIndependentFieldsVsR388':rows,'actualAggregateRealWindowAndBirthCounts':{k:sum(x[k]for x in rows)for k in keys},'actualMatchedOrdinaryCheckpointDays':aggregate(rows,'actualBeforeR388Snapshots','actualNewR390Snapshots',('10','20','30','40','50')),'actualMatchedExtraDailySnapshots':aggregate(rows,'actualBeforeR388ExtraDays','actualNewR390ExtraDays',tuple(map(str,[*range(2,8),*range(31,40),41,42]))),'actualNoOldBaselineReplayOrDefault':True}
 (out/'summary.json').write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
