"""Current actual native paid quarter witness identities and observer-absent full physical parity; no release or historical raw data."""
from pathlib import Path
import json,sys,collections,hashlib
P=Path(sys.argv[1]);END=404399;DL=331200;B=1199;D=9600
def rows(p,n):return [json.loads(x)for x in(p/n).read_text().splitlines()]
tr=json.loads((P/'actual-terminal-trial.json').read_text());assert not tr['no_expiry']and not tr['rest']and tr['cooldown']==0;R=tr['records'];assert all(q['species']=='Plant'and q['parent']is None and not q['arrival']and q['birth']==B for q in R[:100])
l=rows(P,'actual-witness-physical-lineage.ndjson');ss=l[:-1];assert len(ss)==44 and l[-1]['noExpiry']is False and l[-1]['individualF0']==100 and l[-1]['deadline']==DL and l[-1]['lastTick']==END and l[-1]['quarterBankStillResearchOnly'] and l[-1]['actualObserverlessQuarterPhysicalParity']
h=rows(P,'actual-observerless-quarter-parity.ndjson');assert len(h)==45
correct=sorted([B,DL,*[B+d*D for d in range(1,43)]]);assert [x['tick']for x in h[:-1]]==correct
H=lambda v:hashlib.sha256(json.dumps(v,separators=(',',':')).encode()).hexdigest()
previous=[0]*7;previousevents=0
for x,a in zip(h[:-1],ss):
 tick=x['tick'];assert x['observerlessHasNoTrial'] is True and a['physical']['tick']==tick
 assert x['witnessPhysical']==x['observerlessPhysical']==a['physical']
 assert x['witnessGraph']==x['observerlessGraph']==a['physicalLinkProof']
 assert x['witnessBank']==x['observerlessBank'];bank=x['witnessBank'];words=bank['actualBankCheckpointWords'];assert len(words)%5==0 and H(words)==bank['actualPhysicalOnlyBankSHA']
 last=-1;grain=0;water=0;mineral=0
 for k,meta,born,q,w in zip(*(iter(words),)*5):
  assert all(isinstance(v,int) and 0<=v<=4294967295 for v in (k,meta,born,q,w)) and last<k<600*600
  last=k;water+=w;mineral+=q
  if meta:
   assert meta>>16==1 and 0<=((meta>>8)&255)<=1 and 12<=(meta&255)<=100 and born<=tick
   grain+=1;water+=(meta>>8)&255;mineral+=1
  else:assert born==0 and (q>0 or w>0)
 assert grain<=4096 and mineral%4==0
 assert (grain,water,mineral)==(bank['actualLiveGrains'],bank['actualWaterInLayer'],bank['actualQuarterMineralInLayer'])
 assert [a['physical']['stats'][25]+water,4*a['physical']['stats'][26]+mineral]==x['wholeWaterAndQuarterMinerals']==a['wholeWaterAndQuarterMinerals']
 rr=a['quarter'];cs=bank['actualPhysicalCounters'];assert cs==[rr['actualPaidPackets'],rr['actualGrainMoves'],rr['actualGerminations'],rr['actualMiteQuarterMeals'],rr['actualQuarterMineralReturned'],rr['actualWaterReturned'],a['actualRuntimeLinkAdmissionChecks']]
 assert rr['actualLiveGrains']==grain and all(n>=o for n,o in zip(cs,previous));previous=cs
 assert x['actualEcologyChecks']==tick//8-B//8
 assert previousevents<=x['actualChangedEventChecks']<=x['actualEcologyChecks'];previousevents=x['actualChangedEventChecks']
assert h[-1]==dict(kind='actual-complete',observerlessHasNoTrial=True,actualEcologyChecks=END//8-B//8,actualChangedEventChecks=previousevents,physicalBankStillResearchOnly=True,lastTick=END)
assert l[-1]['actualEcologyChecks']==h[-1]['actualEcologyChecks']==50400 and l[-1]['actualChangedEventChecks']==previousevents>0
stock=ss[0]['wholeWaterAndQuarterMinerals'];assert stock==[ss[0]['physical']['stats'][25],4*ss[0]['physical']['stats'][26]]
assert all(v['wholeWaterAndQuarterMinerals']==stock and v['physicalLinkProof']['independentOwnerOracleFalseEdges']==0 for v in ss)
counts=[v['actualRuntimeLinkAdmissionChecks']for v in ss];pc=[v['quarter']['actualPaidPackets']for v in ss]
assert counts==sorted(counts)and pc==sorted(pc) and all(a>=b for a,b in zip(counts,pc))
assert counts[-1]==l[-1]['actualRuntimeLinkAdmissionChecks'] and pc[-1]==l[-1]['realPaidPacketCount']
q=json.loads((P/'actual-quarter-receipts.json').read_text());ps=q['actualAllPacketFundingRows'];fin=q['actualAllQuarterFinishRows'];rooted=q['actualAllRootedChildReceipts'];meals=q['actualAllActualQuarterMealReceipts'];alive=q['actualFinalIndependentPhysicalOwnerSlots']
ids={};parents=collections.Counter();age_counts=collections.Counter();oldfirst=None
for tick,site,parent,new,water,energy,residual,unused,W,N,E in ps:
 assert len(new)==len(water)==len(energy)==4 and len(set(new))==4
 assert W>0 and N==0 and sum(water)+residual==W and sum(energy)+unused==E and unused==0
 assert (W==1 and E>=48)or(W>=2 and E>=76)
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
o=dict(actualPaidPackets=len(ps),actualIndependentFourGrainIDs=len(ids),actualRuntimeLinkAdmissionChecks=counts[-1],actualAllSeedOwnersPaid=len(parents),actualF0ParentsPaid=len([i for i in parents if i<100]),actualF0QuarterSeedsByNormalDeadline=len(quarter_f0),allRealF0SeedsByNormalLimit=normal,actualNormalF0SeedGoalReached=normal>=1000,actualQuarterGerminations=len(germ),actualQuarterMiteMeals=len(meals),actualQuarterTerminalFates=collections.Counter(death.values()),actualQuarterLiveD42=len(alive),actualF0QuarterDirectGerminated=sum(i in germ for i in quarter_f0),allTrueG1Germinated=len(g1),allTrueG1AliveD42=sum(not v['finish']for v in g1.values()),allTrueG1SeedBirths=len(g1seed),allRealG2=len(g2),allMiteBirths=sum(v['parent']in mites and not v['arrival']for v in mites.values()),allMitesAliveD42=sum(not v['finish']for v in mites.values()),wholeWaterAndQuarterMineralClosed=stock,firstActualNewPacket=oldfirst,actualObserverlessD42PhysicalGraphExact=True,actualEcologyBoundaryComparisons=50400,actualChangedEventPhysicalComparisons=previousevents,finalActualGraph=ss[-1]['physicalLinkProof'],finalQuarter=ss[-1]['quarter'],physicalBankStillResearchOnly=True,notDedicated100MiteFounderGoal=True,notLIFE120=True)
words=q['actualFinalPhysicalCheckpointWords'];owned=q['actualFinalIndependentPhysicalOwnerSlots']
assert words==h[-2]['witnessBank']['actualBankCheckpointWords']
assert H([words,owned])==ss[-1]['quarter']['actualQuarterPhysicalAndIdentitySHA']
print(json.dumps(o,indent=2))
