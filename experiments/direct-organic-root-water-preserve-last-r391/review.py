from pathlib import Path
import sys,json,hashlib
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_bytes())
def seal(p):
 for l in(p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha(p/n.removeprefix('./'))==h
def validate(r):
 f=r['actualQuarterBridgeFinalEvidence'];packets=f['actualAllPacketFundingRows'];ends=f['actualAllQuarterFinishRows'];roots=f['actualAllRootedChildReceipts'];meals=f['actualAllActualQuarterMealReceipts'];live=f['actualFinalIndependentPhysicalOwnerSlots'];words=f['actualFinalPhysicalCheckpointWords']
 mode=r['actualMode'];floor=2
 ids={};fromf0=0
 for tick,cell,parent,children,w,e,res_w,unused,head_w,head_n,head_e in packets:
  assert len(children)==len(w)==len(e)==4 and len(set(children))==4 and children==list(range(children[0],children[0]+4))
  assert 0<=parent<children[0] and 0<=cell<450*450 and head_n==0 and head_w>=floor and sum(w)+res_w==head_w and sum(e)+unused==head_e
  assert all(v in [0,1]for v in w) and all(v>=12 for v in e)
  assert head_w>=2 and head_e>=76
  turn=((tick//8)%4+cell%4)%4;extra=head_e-76
  assert mode in ('upper-operation-graph-cold-reserve-young-settle-organic-water','upper-operation-graph-cold-reserve-young-settle-organic-water-preserve-last') and unused==0
  want=[19+extra//2+int(extra%2!=0 and (j+4-turn)%4<(1-j+4-turn)%4)if j<2 else 19 for j in range(4)]
  if mode=='upper-wet-one' and w[0]!=w[1]:
   wet=0 if w[0] else 1;dry=1-wet
   if want[dry]>19:want[dry]-=1;want[wet]+=1
  assert e==want
  for child in children:
   assert child not in ids;ids[child]=(parent,tick)
   fromf0+=int(parent<100 and tick<r['actualNormalF0AssignedLifeLimitTicks'])
 terminals={};positions={}
 for id,parent,tick,cause,p,w in ends:
  assert id in ids and ids[id][0]==parent and ids[id][1]<=tick and id not in terminals
  assert 0<=p[0]<900 and 0<=p[1]<900 and w in [0,1]
  terminals[id]=(tick,cause)
 for p,id,parent in live:
  assert id in ids and ids[id][0]==parent and id not in terminals and id not in positions.values()
  assert 0<=p[0]<900 and 0<=p[1]<900 and tuple(p)not in positions
  positions[tuple(p)]=id
 assert len(terminals)+len(positions)==len(ids)
 assert len(words)%5==0
 physical=set();quarter=0;water=0;last=-1
 for index,meta,born,husk_q,husk_w in zip(*(iter(words),)*5):
  assert last<index<4*450*450;last=index
  if meta:
   assert meta>>16==1 and (meta>>8)&255 in [0,1] and 12<=meta&255<=100
   p=(index//900,index%900);physical.add(p);assert ids[positions[p]][1]==born
   quarter+=1;water+=(meta>>8)&255
  else:assert born==0 and (husk_q or husk_w)
  quarter+=husk_q;water+=husk_w
 assert physical==set(positions) and quarter%4==0
 rootids=set();mealids=set()
 for id,child,tick,land,bed,a,b in roots:
  assert terminals[id]==(tick,'Germinated') and id not in rootids and child>id and bed==land+1
  assert a['species']==b['species']=='Soil' and a['ra']==b['ra']+1 and a['rb']==b['rb']+1 and a['clock']==b['clock']
  rootids.add(id)
 for id,tick,cell,a,b,dw,donor_e in meals:
  assert terminals[id]==(tick,'Eaten') and id not in mealids and a['species']==b['species']=='Mite' and dw in [0,1] and donor_e>=12
  assert (b['rb']&15)-(a['rb']&15)==dw and b['rb']>>4==a['rb']>>4 and b['ra']==min(100,a['ra']+7)
  mealids.add(id)
 assert rootids=={i for i,(t,c)in terminals.items()if c=='Germinated'} and mealids=={i for i,(t,c)in terminals.items()if c=='Eaten'}
 d=r['actualDaily'][-1];k=d['actualQuarterPhysicalReceipt']
 assert [len(packets),len(ids),len(positions),len(roots),len(meals),quarter,water]==[k['actualPaidPackets'],k['actualIndependentPhysicalGrainBirths'],k['actualLiveGrains'],k['actualGerminations'],k['actualMiteQuarterMeals'],k['actualQuarterMineralInLayer'],k['actualWaterInLayer']]
 assert fromf0<=d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']
 return {'actualPackets':len(packets),'actualIndependentlyPaidPhysicalSeeds':len(ids),'actualTrueF0QuarterSeedsWithinNormalLife':fromf0,'actualQuarterGerminated':len(roots),'actualTrueQuarterMiteMeals':len(meals),'actualQuarterMineralReturned':k['actualQuarterMineralReturned'],'actualQuarterLiving':len(positions),'actualQuarterPhysicalIdentityReceiptComplete':True}

def appetite(r):
 f=r['actualFullAppetiteEvidence'];a=f['actualAllRealDetritalPayments'];withheld=f['actualAllDistinctWithheldSeedIDs'];last=r['actualDaily'][-1]['actualPaidAppetiteReceipt'];ids={i for row in r['actualQuarterBridgeFinalEvidence']['actualAllPacketFundingRows']for i in row[3]}
 assert len(withheld)==len(set(withheld)) and set(withheld)<=ids
 adjacent=0
 for owner,tick,j,m0,m1,o0,o1,near in a:
  assert owner>=0 and tick<=42*9600 and 0<=j<450*450 and m0['species']==m1['species']=='Mite' and o0['species']==o1['species']=='Organic'
  assert m0['ra']<72 and m1['ra']==m0['ra']+8 and m0['rb']==m1['rb'] and o1['ra']==o0['ra'] and o1['rb']==o0['rb']+4 and o0['rb']<=92
  adjacent+=int(near)
 assert [len(a),adjacent,len(withheld),f['actualRepeatedRawRejections']]==[last['actualDetritalEOnlyPayments'],last['actualDetritalPaymentsWithPhysicalAdjacentQuarter'],last['actualDistinctLiveSeedIDsEncounteredAndWithheldAtLeastOnce'],last['actualRepeatedWellFedQuarterRejections']]
 assert last['notTheNumberOfSavedSeeds']
 return last

def owner_shadow(r):
 f=r['actualOwnerShadow'];rows=f['actualRawFundedHeadEligibilityAttempts'];g=r['actualDirectVerticalEdgeAttemptReceipts'];marks=g['actualOperationDerivedProofAttempts'];graphs=g['actualR377IndependentOperationGraphAttemptProofs'];gated=r['actualMode'] in ('upper-operation-graph-cold-reserve-young-settle-organic-water','upper-operation-graph-cold-reserve-young-settle-organic-water-preserve-last')
 assert gated and not f['physicalAndRngPolicyUnchanged'] and f['sameStampIsNotAnIdentityProof'] and len(marks)==len(rows)==len(graphs)
 actual_paid=[];graph_paid=[];graph_attempts=0;eligible=0;denied=[];falsepositive=[];false_negative=[];distinct=set()
 for row,mark,graph in zip(rows,marks,graphs):
  tick,head,a,b,sa,sb,strict,n,occupied,w,m,e=row
  assert [tick,head,a,b,strict,n,occupied]==[mark[i]for i in (0,1,3,4,5,6,7)]
  assert 0<=tick<=42*9600 and 0<=head<450*450-1 and a is not None and b is not None
  assert 0<=sa<=65535 and 0<=sb<=65535 and 0<=n<=4096 and 0<=occupied<=4 and w>=2 and m==0 and e>=76
  assert (strict==a and a==b) if strict is not None else a!=b
  if graph is not None:
   kind,path,owners=graph;assert not mark[2] and strict is not None and all(i==strict for i in owners) and kind in (1,2,3)
   assert len(path)==4 and len(owners)==4 and path[0]==head
   if kind==1:assert path==[head,head+1,head,head+1]
   else:
    side=head+(-450 if kind==2 else 450)
    assert path==[head,side,side+1,head+1] and 0<=side<450*450-1 and side%450+1<450
   graph_attempts+=1
  if n+4>4096 or occupied:continue
  distinct.add((a,head))
  if strict is not None:
   eligible+=1
   if mark[2] or graph is not None:
    actual_paid.append([tick,head,strict])
    if graph is not None:graph_paid.append([tick,head,strict,graph[0]])
   else:denied.append([tick,head,strict])
  if mark[2] or graph is not None:assert strict is not None
  if sa==sb and strict is None:falsepositive.append((tick,head,a,b))
  if sa!=sb and strict is not None:false_negative.append((tick,head,a,b))
 packets=r['actualQuarterBridgeFinalEvidence']['actualAllPacketFundingRows']
 assert actual_paid==[p[:3]for p in packets] and len(actual_paid)==r['actualDaily'][-1]['actualQuarterPhysicalReceipt']['actualPaidPackets']
 assert graph_paid==g['actualR377OperationGraphActuallyPaidPackets']
 return {'actualFundedAttempts':len(rows),'actualPhysicallySpaceEligibleOwnerHeadPairs':len(distinct),'actualStrictWouldBeEligibleEventsInActualTrajectory':eligible,'actualRealPaidPacketEvents':len(actual_paid),'actualTrueUnmarkedSpaceEligibleDeniedByOperationProof':len(denied),'actualDistinctTrueUnmarkedOwnerHeadPairsDeniedByProof':len({(p,i)for t,i,p in denied}),'actualCoarseSameStampFalseEligibleAttempts':len(falsepositive),'actualDistinctFalseEligibleOwnerHeadPairs':len({(a,h)for t,h,a,b in falsepositive}),'actualCoarseDifferentStampFalseNegativeAttempts':len(false_negative),'actualDistinctFalseNegativeOwnerHeadPairs':len({(a,h)for t,h,a,b in false_negative}),'actualOfferAdmissionUsesOperationProof':gated,'actualGraphFundedAttemptsWithoutOldDirectProof':graph_attempts,'actualGraphPaidPacketEventsWithoutOldDirectProof':len(graph_paid),'actualDistinctGraphPaidHeadOwnerPairs':len({(h,p)for t,h,p,k in graph_paid}),'actualGraphPaidPathKindCounts':{str(k):sum(x[3]==k for x in graph_paid)for k in (1,2,3)},'notChangedPolicyCounterfactualOrCoarseFallbackCount':True}


def water_routes(r):
 f=r['actualWaterRouteShadow'];assert f['alternativeOneMoveAdjacentDrinkableIsHypothetical'] and f['exposedExistingWaterTargetNotRouteProof'] and f['noExtraRngOrWaterOrActualMovement']
 raw=f['actualRecordedSatedDryPaidQuarterMeals'];actual={id:(tick,i,a,b) for id,tick,i,a,b,dw,_ in r['actualQuarterBridgeFinalEvidence']['actualAllActualQuarterMealReceipts'] if a['ra']>=72 and a['rb']&15==0 and dw>0}
 assert len(raw)==len(actual) and set(a[0]for a in raw)==set(actual)
 one=0;exposed=0;distinct=set();soil=0;water=0
 for id,tick,i,a,b,falling,target,pairs in raw:
  assert actual[id]==(tick,i,a,b) and b['rb']&15==1
  x,y=divmod(i,450)
  exposed+=int(target is not None)
  if target is not None:assert 0<=target<450*450 and 0<sum(abs(v-w)for v,w in zip(divmod(target,450),(x,y)))<=4
  one+=int(bool(pairs));has_soil=False;has_water=False
  for dest,donor,source,temp in pairs:
   tx,ty=divmod(dest,450);dx,dy=divmod(donor,450)
   assert max(abs(x-tx),abs(y-ty))==1 and max(abs(dx-tx),abs(dy-ty))==1
   if falling:assert (tx,ty)==(x,y+1)
   assert source['species']=='Water' or source['species']=='Soil' and source['rb']>0 and temp>0
   has_soil|=source['species']=='Soil';has_water|=source['species']=='Water';distinct.add(donor)
  soil+=int(has_soil);water+=int(has_water)
 return {'actualSatedDryPaidQuarterMeals':len(raw),'actualMealsWithPreexistingExposedWaterTargetAtMostManhattan4':exposed,'actualMealsWithHypotheticalLegalOneMoveAdjacentDrinkable':one,'actualMealsWithHypotheticalOneMoveWetSoil':soil,'actualMealsWithHypotheticalOneMoveWater':water,'actualDistinctObservedPotentialDonorCells':len(distinct),'notActualAlternativeWaterTransferOrSeedsSaved':True}

def actual_root_energy(r):
 f=r['actualQuarterBridgeFinalEvidence'];roots={i:(child,tick,land,bed,a,b)for i,child,tick,land,bed,a,b in f['actualAllRootedChildReceipts']}
 grains={};surplus=0
 for t,head,parent,ids,w,e,rw,un,hw,hn,he in f['actualAllPacketFundingRows']:
  surplus+=he-76-un
  for i,em,wm in zip(ids,e,w):grains[i]=(parent,em,wm,t)
 q=r['actualRootEnergyLifetimeReceipts'];assert q['actualConserveAlreadyPaidHeadEnergy'] and q['actualActualUpperSlotPaidRemainder'] and q['actualR374WetUpperOnePaidRemainder']==(r['actualMode']=='upper-wet-one')
 rows=q['actualAllRootedChildInitialEnergyAndLifetime'];assert len(rows)==len(roots) and set(x['seed']for x in rows)==set(roots)
 byenergy={};f0=0
 for x in rows:
  i=x['seed'];child,tick,*_=roots[i];parent,e,w,source_tick=grains[i]
  assert x['actualRootedChild']==child and x['actualBirthTick']==tick
  cell=x['actualInitialPlant'];assert cell['species']=='Plant' and cell['ra']==e and cell['rb']==w+1
  end=x['actualEndTickAndCause'];observed=x['actualObservedTicks']
  assert observed==(end[0]if end else 42*9600)-tick and observed>=0
  b=byenergy.setdefault(str(e),[0,0,0]);b[0]+=1;b[1]+=int(end is None);b[2]+=observed
  f0+=int(parent<100 and source_tick<r['actualNormalF0AssignedLifeLimitTicks'])
 return {'actualPreviouslyUnusedHeadEnergyNowInRealSeeds':surplus,'actualGerminatedQuarterRoots':len(rows),'actualAdditionalInitialRootEnergyAgainstE19':sum(x['actualInitialPlant']['ra']-19 for x in rows),'actualDirectF0GerminatedQuarterRoots':f0,'actualRootedOffspringByInitialEnergyCountAliveObservedTicks':byenergy,'actualAtLeast22InitialRootE':sum(x['actualInitialPlant']['ra']>=22 for x in rows),'actualInitialEnergyAndLifetimeAreMeasuredNotCrossTrajectoryCausation':True}

def edge_proof(r):
 f=r['actualDirectVerticalEdgeAttemptReceipts'];rows=f['actualOperationDerivedProofAttempts'];q=r['actualOwnerShadow']['actualRawFundedHeadEligibilityAttempts'];gated=r['actualMode'] in ('upper-operation-graph-cold-reserve-young-settle-organic-water','upper-operation-graph-cold-reserve-young-settle-organic-water-preserve-last');assert f['observerNeverDecidesPhysicalEligibility']==(not gated) and f['actualOperationProofIsEligibilityGate']==gated and len(rows)==len(q)
 stat={k:0 for k in ('trueMarked','trueUnmarked','falseMarked','falseUnmarked')};distinct={k:set()for k in stat};bad=[]
 for a,b in zip(rows,q):
  tick,head,marked,owner,below,strict,n,occupied=a
  assert [tick,head,owner,below,strict,n,occupied]==[b[0],b[1],b[2],b[3],b[6],b[7],b[8]]
  if n+4>4096 or occupied:continue
  kind=('true' if strict is not None else 'false')+('Marked' if marked else 'Unmarked')
  stat[kind]+=1;distinct[kind].add((owner,head))
  if kind=='falseMarked':bad.append(a)
 daily=r['actualDaily'];assert all('actualDirectVerticalEdgeAudit'in x for x in daily)
 bad_daily=[(x['actualDay'],v)for x in daily for v in x['actualDirectVerticalEdgeAudit']['actualInvalidTrueOwnerEdges']]
 if gated:assert not bad and not bad_daily
 return {'actualAllFundedAttemptEvents':len(rows),'operationProofWasActualPhysicalGate':gated,'actualSpaceEligibleEventsByIndependentOwnerAndPureMark':stat,'actualDistinctOwnerHeadPairsByObservationClass':{k:len(v)for k,v in distinct.items()},'actualDistinctTrueEligibleOwnerHeadPairs':len(distinct['trueMarked']|distinct['trueUnmarked']),'actualDistinctTrueEligibleEverMarkedPairs':len(distinct['trueMarked']),'actualFalseMarkedRows':bad,'actualDailyInvalidMarkedEdgeRows':bad_daily,'actualCurrentMarkedEdgeCountByDay':[x['actualDirectVerticalEdgeAudit']['actualMarkedEdges']for x in daily],'notAllTickAuditOrProductionCorrectnessClaim':True}
def actual_projection(r):
 from collections import Counter
 f=r['actualR376AtomicProjectionEvidence'];assert f['actualAtomicHostRestoreEnabled'] and f['trueOwnerAuditDoesNotSelectRestoration']
 rows=f['actualProjectionRowsWithPreviouslyMarkedEndpoints'];assert f['actualAtomicProjectionTransactions']>=len(rows)
 saved=0;rest=0;blocked=0;distinct=set()
 for tick,host,kind,before,neighbor,after,owners in rows:
  assert 0<=tick<=42*9600 and 0<=host<450*450 and kind in (0,1,2)
  assert len(before)==len(neighbor)==len(after)==len(owners)==2 and any(before)
  for j in (0,1):
   saved+=int(before[j]);rest+=int(after[j]);blocked+=int(before[j] and neighbor[j])
   assert not after[j] or before[j] and not neighbor[j]
   if after[j]:
    assert owners[j] is not None and owners[j]>=0
    h=host-1 if j==0 else host
    assert h>=0 and h%450+1<450;distinct.add((h,owners[j]))
   else:assert owners[j] is None
 g=r['actualDirectVerticalEdgeAttemptReceipts'];allrows=g['actualOperationDerivedProofAttempts']
 restored=g['actualR376RestoredMarkFundedAttempts'];paid=g['actualR376RestoredPaidPacketEvents']
 actual_marked=Counter((t,h,p,n,o)for t,h,marked,a,b,p,n,o in allrows if marked)
 assert not (Counter(tuple(x)for x in restored)-actual_marked)
 expected=[]
 for t,h,p,n,o in restored:
  assert p is not None
  if n+4<=4096 and o==0:expected.append([t,h,p])
 assert paid==expected
 actual_pay=Counter(tuple(x[:3])for x in r['actualQuarterBridgeFinalEvidence']['actualAllPacketFundingRows'])
 assert not (Counter(tuple(x)for x in paid)-actual_pay)
 return {'actualAtomicTransactions':f['actualAtomicProjectionTransactions'],'actualPriorMarkedEdgeEvents':saved,'actualRestoredEdgeEvents':rest,'actualBlockedByTrueAdjacentMutation':blocked,'actualDistinctRestoredTrueHeadOwnerPairs':len(distinct),'actualRestoredCurrentEdgeCount':f['actualRestoredCurrentEdgeCount'],'actualRestoredMarkFundedAttempts':len(restored),'actualRestoredMarkActuallyPaidPackets':len(paid),'actualDistinctRestoredPaidHeadOwnerPairs':len({(h,p)for t,h,p in paid}),'notAllMissesCausedByProjectionOrCounterfactualClaim':True}
def continuity(r):
 ds=r['actualDaily'];food=[];g1=[];f0=[];rows=[]
 for d in ds:
  f=d['actualR377ContinuityResourceObservation'];gg=d['actualR377OperationGraphAudit']
  assert gg['actualOperationGraphEnabled'] and gg['graphOwnerAuditDoesNotChooseEdge'] and not gg['actualInvalidTrueOwnerGraphRows']
  assert gg['actualCurrentVegetativeGraphEdges']==gg['actualNewGraphEdgesInserted']-gg['actualGraphEdgesInvalidated']
  origins=f['actualRootedEdibleGrassCellsByOrigin'];assert len(origins)==5 and sum(origins)==d['actualAllRootedMatureFoodCells']
  rr=f['actualDirectG1RootedOwnerCellRows'];assert len(rr)==d['actualDirectG1Rooted'] and len(set(x[0]for x in rr))==len(rr) and f['actualDirectG1LivingOwners']>=len(rr)
  assert sum(x[1][1]>0 for x in rr)==d['actualDirectG1RootedEdible'] and sum(x[1][1]for x in rr)==origins[1]
  totals=[sum(x[1][i]for x in rr)for i in range(14)]
  for owner,v in rr:
   assert owner>=0 and len(v)==14 and v[0]>0 and v[0]==sum(v[1:4])
   assert all(0<=v[i]<=v[0]for i in (4,5,6,10)) and v[6]<=min(v[4],v[5]) and v[7]<=255*v[0] and v[8]<=15*v[0] and v[9]<=15*v[0] and v[12]<=v[11] and v[13]<=v[11]
  day=d['actualDay'];food.append(d['actualAllRootedMatureFoodCells']);g1.append(d['actualDirectG1RootedEdible']);f0.append(d['actualFounderLiving'])
  if day>=30:rows.append({'day':day,'foodByOrigin':origins,'directG1Living':f['actualDirectG1LivingOwners'],'G1Rooted':d['actualDirectG1Rooted'],'G1Edible':g1[-1],'F0':f0[-1],'actualG1RootedCellResourceTotals':totals})
 def runs(v,start):
  out=[]
  for i in range(start,len(v)):
   if v[i]!=0:continue
   if out and out[-1][1]+1==i:out[-1][1]=i
   else:out.append([i,i])
  return out
 last=max(i for i,v in enumerate(f0)if v)
 return {'actualDay30To42SampleMinimumFoodCells':min(food[30:]),'actualDay15To42ZeroFoodSampleRuns':runs(food,15),'actualLastObservedSampleWithF0Living':last,'actualAfterF0G1ZeroEdibleSampleRuns':runs(g1,last+1),'actualDay30To42RootedResourceAndOriginSamples':rows,'dailySamplesNotContinuousObservationOrCalories':True}
def g1_meals(r):
 x=r['actualR379WholeDirectG1MealObservation'];assert x['passiveNoDecisionOrRng'] and x['actualColdReserveFlag']
 rows=x['actualWholeDirectG1PlantTissueMeals'];seen=set();by_needs={'waterEmpty':0,'mineralEmpty':0,'someOtherAdjacentCell':0,'someQuarterContact':0}
 for m in rows:
  assert m['eventIsWholeTissueMealNotAlwaysWholeOwnerDeath'] and m['otherCellsAreHypotheticalAlternativesOnly']
  a,b,c=m['actualConsumerBefore'],m['actualPlantBefore'],m['actualConsumerAfterPayment']
  assert a['species']==c['species']=='Mite' and b['species']=='Plant'
  dw,dn=m['actualWaterPayment'],m['actualMineralPayment'];aw,an,bw,bn=a['rb']&15,a['rb']>>4,b['rb']&15,(b['rb']>>4)+1
  assert dw==min(bw,6-aw) and dn==min(bn,14-an) and c['rb']==((an+dn)<<4|(aw+dw))
  assert c['ra']==min(100,a['ra']+30) and m['actualRemainingLitterPacked']==((bn-dn)<<4|(bw-dw))
  assert 0<=m['actualF0Grandparent']<100 and m['actualSeedParent']<m['actualPlantOwner']
  assert all(k!=m['actualPlantTissueCell'] for k,_,_ in m['otherAdjacentFoodOrLitterCells'])
  seen.add(m['actualPlantOwner']);by_needs['waterEmpty']+=int(aw==0);by_needs['mineralEmpty']+=int(an==0)
  by_needs['someOtherAdjacentCell']+=int(bool(m['otherAdjacentFoodOrLitterCells']));by_needs['someQuarterContact']+=int(m['someCardinalQuarterContactNotProofOfOtherReachableMeal'])
 return {'actualWholeDirectG1TissueMealEvents':len(rows),'actualDistinctDirectG1PlantOwnersPaidWholeTissue':len(seen),'actualBeforeMealNeedsAndPossibleLocalFood':by_needs,'actualRawWholeDirectG1TissueMealRows':rows,'alternativeNotActualSubstitutionOrSavedOwner':True}
def settlement(r):
 x=r['actualR381YoungSettlementReceipts'];assert x['realMovementNotExtraEnergyOrResource'] and x['receiptDoesNotClaimOwnerSurvivedOrDecideMovement']
 rows=x['actualRealYoungSettlements'];owners=set();g1=set();f0=set();g1_end={}
 for m in rows:
  i=m['sourceCell'];assert 0<=i<450*450 and i%450+2<450 and m['actualDestination']==i+1 and m['actualSubstrate']==i+2
  assert m['actualPlantBeforeMove']['species']=='Plant' and m['actualBed']['species'] in ('Soil','Organic')
  o=m['independentOwnerAudit'];assert o is not None;owner=o['actualTrueOwner'];owners.add(owner)
  assert o['actualBirth']<=m['tick'] and m['actualPreservedBirthStamp']!=0
  if owner<100:f0.add(owner)
  f=o['actualSeedSourcePlant']
  if f is not None and f<100 and o['actualSeedBirth']<r['actualNormalF0AssignedLifeLimitTicks']:
   g1.add(owner);g1_end[str(owner)]=o['actualFinish']
 return {'actualSettlementEvents':len(rows),'actualDistinctPlantOwners':len(owners),'actualDistinctInitialF0Owners':len(f0),'actualDistinctDirectG1Owners':len(g1),'actualDirectG1OwnerOutcomes':g1_end,'actualSettlementsRaw':rows,'movementNotProofOfRescuedOwner':True}
def organic_water(r):
 x=r['actualR383OrganicRootWaterReceipts'];assert x['actualOrganicRootWaterEnabled'] and x['ownerAuditDoesNotSelectUptakeOrClaimSurvival']
 rows=x['actualAllWaterPaymentRows'];assert x['actualPaidWaterUnits']==len(rows)
 counts={};donors=set();daily=[0]*43;lost_wet=lost_wet_mineral=lost_wet_fungal=0
 for tick,i,j,owner,pw0,pw1,dw0,dw1,pn,dn,decay,temp,other_wet,fungal in rows:
  assert 0<=i<450*450 and 0<=j<450*450 and ((j==i+1 and i%450+1<450)or abs(i-j)==450)
  assert 0<=pw0<6 and pw1==pw0+1 and 0<dw0<=15 and dw1==dw0-1 and 0<=pn<=14 and 0<=dn<=15 and 0<=decay<=255 and temp>0
  assert owner is not None and 0<=tick<=42*9600 and type(other_wet)is bool and type(fungal)is bool
  if dw1==0 and not other_wet and 5<=temp<=45:
   lost_wet+=1;lost_wet_mineral+=int(dn>0);lost_wet_fungal+=int(fungal)
  counts[owner]=counts.get(owner,0)+1;donors.add(j);daily[min(tick//9600,42)]+=1
 owners=x['actualWaterByTrueOwner'];assert len(owners)==len(counts) and {q['actualRecipient']:q['actualPaidWaterUnits']for q in owners}==counts
 direct=[v for v in owners if v['actualSeedSourcePlant'] is not None and v['actualSeedSourcePlant']<100 and v['actualSeedBirth']<r['actualNormalF0AssignedLifeLimitTicks']]
 founder=[v for v in owners if v['actualRecipient']<100]
 assert sum(daily)==len(rows)
 return {'actualWaterTransferEvents':len(rows),'actualDistinctDonorCellPositionsNotDistinctMaterials':len(donors),'actualWaterPaidByDay':daily,'actualDistinctRecipientOwners':len(owners),'actualDirectG1RecipientOwners':len(direct),'actualDirectG1PaidWaterUnits':sum(v['actualPaidWaterUnits']for v in direct),'actualF0PaidWaterUnits':sum(v['actualPaidWaterUnits']for v in founder),'actualDirectG1ReceiptAndObservedFinishRows':direct,'actualReceiptsRemovingLastWetPrerequisiteForTemperatureEligibleOrganicDecay':lost_wet,'actualSuchReceiptsWithStoredMineral':lost_wet_mineral,'actualSuchReceiptsWithAdjacentFungus':lost_wet_fungal,'notActualDelayedDecayCausationBecauseLaterWorldCanChange':True,'realWaterResourceMovedNotCreatedOrDistinctNewSupply':True,'notClaimOfRescuedOwner':True}
def species_observation(p,r):
 old=read(p/'old-actual-daily-species.json');h=old['originalResultSHA']
 expected={'r373-external-grass-000':'4a7c55ca920476d2afd812ed469bb29e8832bbd63aa491c8d982d3c1e3fe1df1','r373-external-wet-001':'739c31d87e149538f61514b7ac929ba95f30340e3f4f952be25a4296500d65ec'}
 assert h==expected[r['actualSeed']]
 new=[{'day':x['actualDay'],'tick':x['actualTick'],'species':x['actualSpeciesCounts']}for x in r['actualDaily']]
 prior=old['actualOldDailySpeciesRows'];assert len(prior)==len(new)==43 and prior[0]==new[0]
 for j,(a,b) in enumerate(zip(prior,new)):
  assert a['day']==b['day']==j and a['tick']==b['tick']==j*9600
  assert len(a['species'])==len(b['species']) and all(isinstance(v,int) and v>=0 for v in a['species']+b['species'])
 # These are actual daily cell counts, not true birth counts or actual calories.
 # Exact species enum: Water=3, Plant=11, Mite=15, Fungus=18, Seed=19,
 # Soil=22, Organic=23, Predator=24.
 ids={'water':3,'plant':11,'mite':15,'fungus':18,'seed':19,'soil':22,'organic':23,'predator':24}
 return {'actualOldAndNewDailySpeciesCells':{name:[[x['species'][k],y['species'][k]]for x,y in zip(prior,new)]for name,k in ids.items()},
  'actualOldAndNewLateCellDays':{name:[sum(x['species'][k]for x in prior[15:]),sum(x['species'][k]for x in new[15:])]for name,k in ids.items()},
  'actualOldAndNewTerminalCells':{name:[prior[-1]['species'][k],new[-1]['species'][k]]for name,k in ids.items()},
  'sameExactOpeningAndPriorResultSHA':h,'dailyCellSamplesNotActualBirthsOrNutrition':True,'notExtraAcceptanceGate':True}
def field(p):
 r=read(p/'result.json');ds=r['actualDaily'];mode=r['actualMode'];assert mode in ('upper-operation-graph-cold-reserve-young-settle-organic-water','upper-operation-graph-cold-reserve-young-settle-organic-water-preserve-last')
 assert r['actualExactOpeningSHA256']==sha(p/'opening.json') and r['actual100DirectPlantPaletteFounders'] and r['actualNormalAge'] and r['actualNoFurtherPaintOrSyntheticNutrition']
 assert not r['actualOnlyExistingPaidDetritalEnergyFeature'] and r['actualNoDetritalEnergyFeature']
 w=read(p/'opening.json');sel=w['selectionCandidates'];assert sel==r['actualFreshGeometrySelection'] and sel==read(p/'opening.json.eligible.json')
 assert len(sel)==r['actualSelectedCandidateIndex']+1 and sel[-1]['seed']==r['actualSeed'] and sel[-1]['eligibleSpacing3']>=100
 assert all(x['eligibleSpacing3']<100 for x in sel[:-1])
 ledger=r['actualInitialCombinedWaterQuarterMinerals'];assert len(ds)==43 and ds[0]['actualFounderLiving']==100
 for day,d in enumerate(ds):
  assert d['actualDay']==day and d['actualTick']==day*9600 and d['actualCombinedWaterQuarterMinerals']==ledger
  k=d['actualQuarterPhysicalReceipt'];coarse=d['actualCoarseMaterialLedger']
  assert [coarse[0]+k['actualWaterInLayer'],4*coarse[1]+k['actualQuarterMineralInLayer']]==ledger and k['actualIndependentPhysicalGrainBirths']==4*k['actualPaidPackets']
  assert len(d['actualTrueDirectSeedByFounder'])==100 and sum(d['actualTrueDirectSeedByFounder'])==d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife'] and d['actualFounderLiving']+sum(d['actualFounderEndCauses'].values())==100
  assert d['actualDirectG1RootedEdible']<=d['actualDirectG1Rooted']<=d['actualDirectG1Plants']<=d['actualTrueDirectSeedsGerminated']
 evidence=validate(r);real=appetite(r);assert real['actualDetritalEOnlyPayments']==real['actualDetritalPaymentsWithPhysicalAdjacentQuarter']==0
 v=ds[-1];keys=['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife','actual100FounderObservedTicks','actualFounderLiving','actualFounderEndCauses','actualTrueDirectSeedsGerminated','actualTrueDirectSeedsEaten','actualDirectG1Plants','actualDirectG1Rooted','actualDirectG1RootedEdible','actualAllRootedMatureFoodCells','actualMiteTrueBirths','actualPredatorTrueBirths','actualActualMiteMealCount','actualAllTrueParentGrassSeeds','actualNaturalArrivals']
 metrics={k:v[k]for k in keys};metrics['actualLateRootedEdibleGrassCellDays']=sum(d['actualAllRootedMatureFoodCells']for d in ds[15:])
 original=read(p/'original-comparison.json');assert original['actualMode']=='upper-operation-graph-cold-reserve-young-settle' and original['actualSeed']==r['actualSeed']
 assert original['actualOpeningSHA']==r['actualExactOpeningSHA256'] and original['actualInitialPhysicalIdentitySHA']==ds[0]['actualCompleteCombinedPhysicalIdentitySHA'] and original['actualInitialLedger']==ledger
 expected={'r373-external-grass-000':'221165e2f0b69db6cd9a8eb72af9940764b9bc68b135ed2e29468f0a33e03d8b','r373-external-wet-001':'9d8176649c689642079384a4cc6698762217a5ab24724d67874663babeaefd9b'}
 assert sha(p/'original-comparison.json')==expected[r['actualSeed']]
 shifts=0
 for tick,cell,_,_,w,e,_,_,hw,_,he in r['actualQuarterBridgeFinalEvidence']['actualAllPacketFundingRows']:
  turn=((tick//8)%4+cell%4)%4;extra=he-76
  old=[19+extra//2+int(extra%2!=0 and (j+4-turn)%4<(1-j+4-turn)%4)if j<2 else 19 for j in range(4)]
  if w[0]!=w[1] and e!=old:
   assert mode=='upper-wet-one';shifts+=1
 return {'actualMode':mode,'actualSeed':r['actualSeed'],'actualOpeningSHA':r['actualExactOpeningSHA256'],'actualInitialPhysicalIdentitySHA':ds[0]['actualCompleteCombinedPhysicalIdentitySHA'],'actualInitialLedger':ledger,'actualSource':(p/'source').read_text().splitlines(),'actualBinary':(p/'binary.sha256').read_text().strip(),'actualFreshGeometrySelection':sel,'actualPaidQuarterEvidence':evidence,'actualPaidAppetiteEvidence':real,'actualRootEnergyEvidence':actual_root_energy(r),'actualPureOperationEdgeProof':edge_proof(r),'actualIdentityEligibilityEvidence':owner_shadow(r),'actualMetrics':metrics,'actualWithinNormalDirectF0Target':v['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']>=1000,'actualWetUpperOneShiftPacketsInThisTrajectory':shifts,'actualShiftedAlreadyPaidEnergy':shifts,'actualOriginalUpperFieldComparison':original,'actualAtomicHostProjectionEvidence':actual_projection(r),'actualContinuityResources':continuity(r),'actualWholeG1MealEvidence':g1_meals(r),'actualYoungRealBedSettlementEvidence':settlement(r),'actualOrganicRootWaterEvidence':organic_water(r),'actualSpeciesCellDayObservation':species_observation(p,r),'actualNoHistoricalReplayOrDefaultRelease':True}

R383B={"r373-external-wet-001":{"seal":"7d081c8e39d574a840b7e87ae9637a90046f9cc17395df48725c108f49878091","comparisonSHA":"66299417d35d780da81191a9b58246ecd8086cd8eab609233931e2880f3fa026"},"r373-external-grass-000":{"seal":"5688d6b4ae25bace61c6694bc68b0fbf383b135a65789062480269d2b6e31992","comparisonSHA":"84e64b70f2da405a3ed9d7a17fcf5c4c6483c9e0423cff98a78dbcaa38414573"}}
def actual_declines(r):
 x=r['actualR391LastWetReceipts'];assert x['actualPreserveLastDecayWaterEnabled'] and x['declineNotActualDecayOrSavedOwnerCausation']
 rows=x['actualOwnerDonorPairs'];seen=set();owners=set();donors=set();total=0
 for q in rows:
  o,j,i=q['actualOwner'],q['actualDonorCoordinate'],q['actualFirstPlantCoordinate'];assert o is not None and (o,j)not in seen
  seen.add((o,j));owners.add(o);donors.add(j);total+=q['actualEvents']
  assert q['actualEvents']>0 and 0<=q['actualFirstTick']<=q['actualLastTick']<=42*9600
  assert 0<=i<450*450 and 0<=j<450*450 and ((j==i+1 and i%450+1<450)or abs(i-j)==450)
  assert 0<=q['actualFirstDonorMinerals']<=15 and 0<=q['actualFirstDonorDecay']<=255 and 5<=q['actualFirstDonorTemp']<=45 and type(q['actualFirstAdjacentFungus']) is bool
 assert total==x['actualDeclinedEvents']
 return {'actualDeclinedEvents':total,'actualOwnerDonorPairs':len(seen),'actualDistinctRecipientOwners':len(owners),'actualDistinctDonorCoordinatesNotDistinctMaterial':len(donors),'noActualDecayOrSavedOwnerCausation':True}
def new_compare(p):
 q=field(p);assert q['actualMode']=='upper-operation-graph-cold-reserve-young-settle-organic-water-preserve-last'
 rd=actual_declines(read(p/'result.json'));assert q['actualOrganicRootWaterEvidence']['actualReceiptsRemovingLastWetPrerequisiteForTemperatureEligibleOrganicDecay']==0
 old=read(p/'prior-r383b-comparison.json');m=R383B[q['actualSeed']];assert sha(p/'prior-r383b-comparison.json')==m['comparisonSHA']
 assert q['actualOpeningSHA']==old['actualOpeningSHA'] and q['actualInitialPhysicalIdentitySHA']==old['actualInitialPhysicalIdentitySHA'] and q['actualInitialLedger']==old['actualInitialLedger']
 old_days=read(p/'prior-r383b-day-physical-hashes.json');assert old_days['actualPriorComparisonSHA']==m['comparisonSHA']
 actual_days=[x['actualCompleteCombinedPhysicalIdentitySHA'] for x in read(p/'result.json')['actualDaily']]
 assert len(actual_days)==len(old_days['actualDailyPhysicalIdentitySHA'])==43
 if rd['actualDeclinedEvents']==0:assert actual_days==old_days['actualDailyPhysicalIdentitySHA']
 return {'actualNewVerifiedField':q,'actualPriorR383bComparisonSHA':m['comparisonSHA'],'actualPriorR383bEvidenceSeal':m['seal'],'actualPreserveLastWetReceipt':rd,'actualSameExactOpeningAndMaterialIdentity':True,'actualZeroLastWetPrerequisiteRemoval':True,'actualNoOldWorldReplay':True,'actualPairedMetricsVsR383b':{k:[old['actualMetrics'][k],q['actualMetrics'][k]]for k in old['actualMetrics']}}
if sys.argv[1]=='field':
 p,prior=map(Path,sys.argv[2:4]);seal(prior);old=field(prior);assert old==read(prior/'comparison.json')
 m=R383B[old['actualSeed']];assert sha(prior/'evidence.sha256')==m['seal'] and sha(prior/'comparison.json')==m['comparisonSHA']
 (p/'prior-r383b-comparison.json').write_bytes((prior/'comparison.json').read_bytes())
 hashes=[x['actualCompleteCombinedPhysicalIdentitySHA']for x in read(prior/'result.json')['actualDaily']]
 (p/'prior-r383b-day-physical-hashes.json').write_text(json.dumps({'actualPriorComparisonSHA':m['comparisonSHA'],'actualPriorResultSHA':sha(prior/'result.json'),'actualDailyPhysicalIdentitySHA':hashes},sort_keys=True,indent=2)+'\n')
 q=new_compare(p);(p/'comparison.json').write_text(json.dumps(q,sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
 raw,out=map(Path,sys.argv[2:4]);out.mkdir(exist_ok=True);rows=[]
 for p in sorted(raw.iterdir()):
  seal(p);q=new_compare(p);assert q==read(p/'comparison.json');rows.append(q)
 assert len(rows)==2 and len({x['actualNewVerifiedField']['actualSeed']for x in rows})==2 and len({tuple(x['actualNewVerifiedField']['actualSource'])for x in rows})==1
 (out/'summary.json').write_text(json.dumps({'actualTwoIndependentNewFieldsVsR383b':rows,'actualTotalPreservedLastWetEvents':sum(x['actualPreserveLastWetReceipt']['actualDeclinedEvents']for x in rows),'actualAllRealFieldPaymentsKeepLastWetPrerequisite':True,'actualOtherFactorNotRequirement':True,'actualNoDefaultOrOldReplay':True},sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
