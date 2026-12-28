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
q=json.loads((P/'actual-quarter-receipts.json').read_text())
from audit_self_funded_quarter_payments import audit_payments
v=ss[-1]['physical']['seed'];side=sum(v[k]for k in range(3,len(v),3))
payment=audit_payments(q,R,300,DL,END,pc[-1],side)
assert payment['actualRealF0DirectNormal']==ss[-1]['lineage']['directF0SeedCountByNormalDeadline']
o=dict(actualPaymentProof=payment,actualObserverlessD42PhysicalGraphExact=True,
       actualEcologyBoundaryComparisons=50400,actualChangedEventPhysicalComparisons=previousevents,
       wholeWaterAndQuarterMineralClosed=stock,finalActualGraph=ss[-1]['physicalLinkProof'],
       finalQuarter=ss[-1]['quarter'],physicalBankStillResearchOnly=True,notDedicated100MiteFounderGoal=True,notLIFE120=True)
words=q['actualFinalPhysicalCheckpointWords'];owned=q['actualFinalIndependentPhysicalOwnerSlots']
assert words==h[-2]['witnessBank']['actualBankCheckpointWords']
assert H([words,owned])==ss[-1]['quarter']['actualQuarterPhysicalAndIdentitySHA']
print(json.dumps(o,indent=2))
