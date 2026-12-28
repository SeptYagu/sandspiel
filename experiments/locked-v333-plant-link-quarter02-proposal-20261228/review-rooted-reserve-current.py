"""Actual native reserve branch replacement of a genuinely selected seed, exact real debits and owner IDs. Current only, no release."""
from pathlib import Path
import json,sys,collections
P=Path(sys.argv[1]);END=404399;DL=331200;B=1199;D=9600
def rows(p,n):return [json.loads(x)for x in(p/n).read_text().splitlines()]
tr=json.loads((P/'actual-terminal-trial.json').read_text());assert not tr['no_expiry']and not tr['rest']and tr['cooldown']==0;R=tr['records'];assert all(q['species']=='Plant'and q['parent']is None and not q['arrival']and q['birth']==B for q in R[:100])
l=rows(P,'actual-quarter-physical-lineage.ndjson');ss=l[:-1];assert len(ss)==44 and l[-1]['noExpiry']is False and l[-1]['individualF0']==100 and l[-1]['deadline']==DL and l[-1]['lastTick']==END and l[-1]['quarterBankStillResearchOnlyNotObserverFree']
h=rows(P,'actual-ordinary-link-observer-pair.ndjson');assert len(h)==4
for d,v in enumerate(h):
 assert v['day']==d and v['actualObserverOffHasNoTrial']is True and v['physical']['tick']==B+d*D and v['independentLinksObserverOn']==v['independentLinksObserverOff']
 assert v['independentLinksObserverOn']['independentOwnerOracleFalseEdges']==0
stock=ss[0]['wholeWaterAndQuarterMinerals'];assert stock==[ss[0]['physical']['stats'][25],4*ss[0]['physical']['stats'][26]]
assert all(v['wholeWaterAndQuarterMinerals']==stock and v['physicalLinkProof']['independentOwnerOracleFalseEdges']==0 for v in ss)
counts=[v['actualRuntimeLinkAdmissionChecks']for v in ss];pc=[v['quarter']['actualPaidPackets']for v in ss]
assert counts==sorted(counts)and pc==sorted(pc) and all(a>=b for a,b in zip(counts,pc))
assert counts[-1]==l[-1]['actualRuntimeLinkAdmissionChecks'] and pc[-1]==l[-1]['realPaidPacketCount']
q=json.loads((P/'actual-quarter-receipts.json').read_text());ps=q['actualAllPacketFundingRows'];fin=q['actualAllQuarterFinishRows'];rooted=q['actualAllRootedChildReceipts'];meals=q['actualAllActualQuarterMealReceipts'];alive=q['actualFinalIndependentPhysicalOwnerSlots']
ids={};parents=collections.Counter();age_counts=collections.Counter();oldfirst=None;low_wet=[]
for tick,site,parent,new,water,energy,residual,unused,W,N,E in ps:
 assert len(new)==len(water)==len(energy)==4 and len(set(new))==4
 assert W>0 and N==0 and sum(water)+residual==W and sum(energy)+unused==E and unused==0
 assert W>=1 and E>=48
 if W>=2 and E<76:
  assert W>=4 and water==[1,1,1,1] and max(energy)-min(energy)<=1 and all(12<=v<=19 for v in energy)
  low_wet.append((tick,parent,new,W,E))
 assert all(x in (0,1)for x in water)and all(x>=12 for x in energy)
 assert R[parent]['species']=='Plant'and R[parent]['birth']<=tick<=(R[parent]['finish']or[END])[0]
 oldfirst=tick if oldfirst is None else min(oldfirst,tick)
 for i,w,e in zip(new,water,energy):
  r=R[i];assert i not in ids and r['species']=='Seed'and r['parent']==parent and r['birth']==tick and not r['arrival']
  ids[i]=(parent,tick,w,e);parents[parent]+=1
  if parent<100 and tick<=DL:age_counts['F0DirectByNormalDeadline']+=1
assert len(ps)==pc[-1]and len(ids)==4*len(ps)
death={}
for i,m,t,c,pos,left in fin:
 assert i in ids and i not in death and ids[i][0]==m and R[i]['finish']==[t,c] and 0<=left<=ids[i][2] and len(pos)==2
 death[i]=c
assert len(death)+len(alive)==len(ids)
assert len({x[1]for x in alive})==len(alive)
for pos,i,m in alive:assert i in ids and ids[i][0]==m and R[i]['finish'] is None
assert set(ids)==set(death)|{x[1]for x in alive}
germ={}
for i,child,t,site,bed,b,a in rooted:
 assert death[i]=='Germinated' and i not in germ and R[i]['finish']==[t,'Germinated'] and R[child]['species']=='Plant'and R[child]['parent']==i and R[child]['birth']==t
 assert b['species']==a['species']=='Soil' and b['ra']==a['ra']+1 and b['rb']==a['rb']+1
 germ[i]=child
assert set(germ)=={i for i,z in death.items()if z=='Germinated'}
paid_meal=set()
for i,t,site,a,b,dw,eg in meals:
 assert i not in paid_meal and death[i]=='Eaten' and R[i]['finish']==[t,'Eaten'] and a['species']==b['species']=='Mite'
 assert eg==ids[i][3] and 0<=dw<=ids[i][2] and a['rb']>>4==b['rb']>>4 and (a['rb']&15)+dw==b['rb']&15 and b['ra']==min(100,a['ra']+min(eg,7));paid_meal.add(i)
assert paid_meal=={i for i,z in death.items()if z=='Eaten'}
f0s={i:r for i,r in enumerate(R)if r['species']=='Seed'and r['parent']in range(100)};normal=sum(r['birth']<=DL for r in f0s.values());assert normal==ss[-1]['lineage']['directF0SeedCountByNormalDeadline'];g1={i:v for i,v in enumerate(R)if v['species']=='Plant'and v['parent']in f0s};g1seed={i:v for i,v in enumerate(R)if v['species']=='Seed'and v['parent']in g1};g2={i:v for i,v in enumerate(R)if v['species']=='Plant'and v['parent']in g1seed};mites={i:v for i,v in enumerate(R)if v['species']=='Mite'}
quarter_f0={i for i,(p,t,_,_)in ids.items()if p<100 and t<=DL};assert len(quarter_f0)==age_counts['F0DirectByNormalDeadline']
o=dict(actualPaidPackets=len(ps),actualIndependentFourGrainIDs=len(ids),actualRuntimeLinkAdmissionChecks=counts[-1],actualAllSeedOwnersPaid=len(parents),actualF0ParentsPaid=len([i for i in parents if i<100]),actualF0QuarterSeedsByNormalDeadline=len(quarter_f0),allRealF0SeedsByNormalLimit=normal,actualNormalF0SeedGoalReached=normal>=1000,actualQuarterGerminations=len(germ),actualQuarterMiteMeals=len(meals),actualQuarterTerminalFates=collections.Counter(death.values()),actualQuarterLiveD42=len(alive),actualF0QuarterDirectGerminated=sum(i in germ for i in quarter_f0),allTrueG1Germinated=len(g1),allTrueG1AliveD42=sum(not v['finish']for v in g1.values()),allTrueG1SeedBirths=len(g1seed),allRealG2=len(g2),allMiteBirths=sum(v['parent']in mites and not v['arrival']for v in mites.values()),allMitesAliveD42=sum(not v['finish']for v in mites.values()),wholeWaterAndQuarterMineralClosed=stock,firstActualNewPacket=oldfirst,actualOrdinaryObserverOnOffD3PhysicalGraphExact=True,finalActualGraph=ss[-1]['physicalLinkProof'],finalQuarter=ss[-1]['quarter'],notPublicObserverFreeQuarterBank=True,notDedicated100MiteFounderGoal=True,notLIFE120=True)
low_ids={i for _,_,new,_,_ in low_wet for i in new}
low_f0={i for tick,parent,new,_,_ in low_wet if parent<100 and tick<=DL for i in new}
o.update(actualNewLowWetPaidPackets=len(low_wet),actualNewLowWetPaidF0Packets=sum(parent<100 and tick<=DL for tick,parent,_,_,_ in low_wet),actualNewLowWetQuarterIDs=len(low_ids),actualNewLowWetF0DirectNormalIDs=len(low_f0),actualNewLowWetFirstPaidTick=min((tick for tick,_,_,_,_ in low_wet),default=None),actualNewLowWetFates=collections.Counter(death.get(i,'AliveD42')for i in low_ids),actualNewLowWetTrueGerminations=sum(i in germ for i in low_ids),actualNewLowWetMeals=sum(i in paid_meal for i in low_ids))
reserve=q['actualReserveBranchPacketFundingRows'];reserve_ids=set();reserve_f0=set();fund={tuple(new):(tick,site,parent,water,energy,residual,unused,W,N,E)for tick,site,parent,new,water,energy,residual,unused,W,N,E in ps}
root_proofs={tuple(row[4]):row for row in q['actualRootedReserveBranchProofRows']}
assert len(root_proofs)==len(q['actualRootedReserveBranchProofRows'])
attempts=q['actualReserveBranchNativeAttemptRows']
attempt_keys={(tick,source,target,parent): (WNE,claims,linked,support,direct,graph,paid) for tick,source,target,parent,WNE,claims,linked,support,direct,graph,paid in attempts}
assert len(attempt_keys)==len(attempts)
paid_attempts={key for key,val in attempt_keys.items()if val[-1]}
all_reserve_keys={(tick,source,target,parent)for tick,source,target,parent,*_ in reserve}
assert paid_attempts==all_reserve_keys
for (tick,source,target,parent),(WNE,claims,linked,support,direct,graph,paid)in attempt_keys.items():
 assert R[parent]['species']=='Plant' and R[parent]['birth']<=tick<=(R[parent]['finish']or[END])[0]
 assert source!=target and (target==source-1 and source%300>0 or source%300==target%300 and abs(source//300-target//300)==1)
 if support:
  bed,cell,temp=support
  assert cell['species']in('Soil','Organic')and temp>0 and (bed//300==source//300 and bed==source+1 or bed%300==source%300 and abs(bed//300-source//300)==1)
v=ss[-1]['physical']['seed'];side=sum(v[k]for k in range(3,len(v),3))
assert side==len(attempts)+3*len(reserve)
rooted_ids=set();native_energy_ids=set();native_energy_packets=[];native_energy_f0=set()
for tick,source,target,parent,new,before,three,after,direct,graph in reserve:
 W,N,E=three
 assert before['species']==after['species']=='Plant'and W>=2 and N>0 and E>=77
 assert after['ra']==E-48 and after['rb']==(((N-1)<<4)|(W-1))
 assert source!=target and (target==source-1 and source%300>0 or source%300==target%300 and abs(source//300-target//300)==1)
 assert (tick,source,target,parent)in attempt_keys
 wne,claims,linked,support,actual_direct,actual_graph,paid=attempt_keys[(tick,source,target,parent)]
 assert paid and wne==three and claims and (actual_direct,actual_graph)==(direct,graph)
 if tuple(new)in root_proofs:
  tt,si,tj,p,root_ids,bk,cell,temp=root_proofs[tuple(new)]
  assert (tt,si,tj,p,root_ids)==(tick,source,target,parent,new) and support==[bk,cell,temp]
  assert not (linked and (direct or graph is not None))
  assert cell['species']in('Soil','Organic')and temp>0
  rooted_ids.update(new)
 else:assert linked and (direct or graph is not None)
 a=fund[tuple(new)];assert a[:3]==(tick,target,parent) and sum(a[3])==1 and a[4]==[12]*4 and a[5:]==(0,0,1,0,48)
 assert not(reserve_ids&set(new));reserve_ids.update(new)
 if parent<100 and tick<=DL:reserve_f0.update(new)
 if E<85:
  native_energy_packets.append((tick,source,target,parent,new,three))
  native_energy_ids.update(new)
  if parent<100 and tick<=DL:native_energy_f0.update(new)
o.update(actualReserveBranchPaidPackets=len(reserve),actualReserveBranchF0PaidPackets=sum(parent<100 and tick<=DL for tick,_,_,parent,*_ in reserve),actualReserveBranchTrueGrains=len(reserve_ids),actualReserveBranchTrueF0NormalGrains=len(reserve_f0),actualReserveBranchGrainFates=collections.Counter(death.get(i,'AliveD42')for i in reserve_ids),actualReserveBranchGerminated=sum(i in germ for i in reserve_ids),actualReserveBranchMiteMeals=sum(i in paid_meal for i in reserve_ids),actualTerminalPaidPackets=len(ps)-len(reserve))
assert len(rooted_ids)==4*len(root_proofs)
block_counts=collections.Counter()
for key,(wne,claims,linked,support,direct,graph,paid)in attempt_keys.items():
 W,N,E=wne
 if paid:reason='actual_paid'
 elif W<2:reason='W_below_2'
 elif N==0:reason='N_empty'
 elif E<77:reason='E_below_native_77'
 elif not claims:reason='source_or_target_claim'
 elif not(linked and (direct or graph is not None))and support is None:reason='no_actual_link_or_warm_root'
 else:reason='other_actual_refusal'
 block_counts[reason]+=1
o.update(actualBranchSeedAttemptCount=len(attempts),actualBranchSeedAttemptFirstRecordedGateCounts=block_counts,actualRootedReserveNewPackets=len(root_proofs),actualRootedReserveNewF0Packets=sum(row[3]<100 and row[0]<=DL for row in root_proofs.values()),actualRootedReserveTrueGrainIDs=len(rooted_ids),actualRootedReserveTrueF0NormalIDs=len(rooted_ids&reserve_f0),actualRootedReserveGrainFates=collections.Counter(death.get(i,'AliveD42')for i in rooted_ids))
o.update(actualNativeEnergyReservePaidPackets=len(native_energy_packets),actualNativeEnergyReserveF0PaidPackets=sum(p<100 and t<=DL for t,_,_,p,_,_ in native_energy_packets),actualNativeEnergyReserveTrueGrainIDs=len(native_energy_ids),actualNativeEnergyReserveTrueF0NormalIDs=len(native_energy_f0),actualNativeEnergyReserveGrainFates=collections.Counter(death.get(i,'AliveD42')for i in native_energy_ids),actualNativeEnergyReserveTrueGerminations=sum(i in germ for i in native_energy_ids),actualNativeEnergyReserveMiteMeals=sum(i in paid_meal for i in native_energy_ids),actualNativeEnergyReserveRootedPackets=sum(tuple(row[4]) in root_proofs for row in native_energy_packets),actualNativeEnergyReserveFirstTick=min((row[0]for row in native_energy_packets),default=None))
# The existing appetite gate is not a germination or animal-count correction.
# A refusal row is one real contact; one grain or mite can recur.
refusals=q['actualRealPaidNeedRefusals'];refused=set();consumers=set();before_n=collections.Counter()
for i,parent,mite,tick,site,b,pos,E,W,born in refusals:
 assert i in ids and ids[i]==(parent,born,W,E) and R[i]['birth']==born
 assert R[i]['species']=='Seed' and R[i]['parent']==parent and born<=tick<=(R[i]['finish']or[END])[0]
 assert mite in mites and mites[mite]['birth']<=tick<=(mites[mite]['finish']or[END])[0]
 assert b['species']=='Mite' and b['ra']>=72 and (b['rb']&15)>0
 assert len(pos)==2 and 0<=pos[0]<600 and 0<=pos[1]<600 and 0<=site<90000
 assert abs(site//300-pos[0]//2)+abs(site%300-pos[1]//2)==1
 before_n[b['rb']>>4]+=1;refused.add(i);consumers.add(mite)
# Every actually committed quarter meal must still be a real resource need.
assert all(b['ra']<72 or (b['rb']&15)==0 for _,_,_,b,*_ in meals)
o.update(actualNeedRefusalContactEvents=len(refusals),actualNeedRefusalDistinctGrainIDs=len(refused),actualNeedRefusalOriginalF0NormalGrainIDs=len(refused&quarter_f0),actualNeedRefusalNewEnergyReserveGrainIDs=len(refused&native_energy_ids),actualNeedRefusalDistinctMites=len(consumers),actualNeedRefusalContactMineralBefore=before_n,actualNeedRefusalDistinctGrainFates=collections.Counter(death.get(i,'AliveD42')for i in refused),actualNeedRefusalDistinctGrainGerminations=len(refused&set(germ)),actualNeedRefusalDistinctGrainLaterMeals=len(refused&paid_meal),actualNeedRefusalFirstTick=min((r[3]for r in refusals),default=None))
# Separate real coarse producer contacts; repeated rows are not new plant IDs.
plant_refusals=q['actualReadyPlantRefusalRows'];plant_ids=set();ready_mite_ids=set()
for mite,plant,tick,source,target,a,b in plant_refusals:
 assert mite in mites and R[plant]['species']=='Plant'and R[mite]['species']=='Mite'
 assert mites[mite]['matured'] and R[mite]['birth']<=tick<=(R[mite]['finish']or[END])[0]
 assert R[plant]['birth']<=tick<=(R[plant]['finish']or[END])[0]
 assert a['species']=='Mite'and b['species']=='Plant'and 72<=a['ra']<=79 and (a['rb']&15)>0 and a['rb']>>4>0
 assert 0<=source<90000 and 0<=target<90000 and max(abs(source//300-target//300),abs(source%300-target%300))==1
 plant_ids.add(plant);ready_mite_ids.add(mite)
plant_f0={i for i in plant_ids if i<100};plant_g1=plant_ids&set(g1)
fate=lambda i:R[i]['finish'][1]if R[i]['finish']else'AliveD42'
o.update(actualReadyPlantRefusalContactEvents=len(plant_refusals),actualReadyPlantRefusalDistinctPlants=len(plant_ids),actualReadyPlantRefusalDistinctF0=len(plant_f0),actualReadyPlantRefusalDistinctG1=len(plant_g1),actualReadyPlantRefusalDistinctMites=len(ready_mite_ids),actualReadyPlantRefusalActualF0Contacts=sum(row[1]<100 for row in plant_refusals),actualReadyPlantRefusalActualG1Contacts=sum(row[1]in g1 for row in plant_refusals),actualReadyPlantRefusalWeakPlantContacts=sum(row[6]['ra']<23 for row in plant_refusals),actualReadyPlantRefusalDistinctPlantFates=collections.Counter(fate(i)for i in plant_ids),actualReadyPlantRefusalDistinctG1Fates=collections.Counter(fate(i)for i in plant_g1),actualReadyPlantRefusalDistinctF0Fates=collections.Counter(fate(i)for i in plant_f0),actualReadyPlantRefusalFirstTick=min((row[2]for row in plant_refusals),default=None))
print(json.dumps(o,indent=2))
