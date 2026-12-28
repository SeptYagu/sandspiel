"""Validate only this newly generated paired actual native physical checkpoint continuation."""
from pathlib import Path
import json,sys,hashlib,collections
p=Path(sys.argv[1]);H=lambda v:hashlib.sha256(json.dumps(v,separators=(',',':')).encode()).hexdigest()
def lines(f):return [json.loads(x)for x in (p/f).read_text().splitlines()]
B=1199;DL=331200;END=404399;restore_ticks=[B+7*9600,B+28*9600];expected=sorted([B,DL,*[B+d*9600 for d in range(1,43)]])
daily=lines('actual-layer-continuation-physical.ndjson');assert len(daily)==45 and [x['tick']for x in daily[:-1]]==expected
stock=daily[0]['wholeWaterAndQuarterMinerals'];previous=[0]*7;events=0
def decode_bank(bank,physical):
 words=bank['actualBankCheckpointWords'];assert len(words)%5==0 and H(words)==bank['actualPhysicalOnlyBankSHA']
 tick=physical['tick'];last=-1;grain=water=mineral=0
 for i,meta,born,q,w in zip(*(iter(words),)*5):
  assert all(isinstance(x,int)and 0<=x<=4294967295 for x in (i,meta,born,q,w))and last<i<600*600
  last=i;water+=w;mineral+=q
  if meta:
   assert meta>>16==1 and 0<=((meta>>8)&255)<=1 and 12<=(meta&255)<=100 and born<=tick
   grain+=1;water+=(meta>>8)&255;mineral+=1
  else:assert born==0 and(q>0 or w>0)
 assert grain<=4096 and mineral%4==0 and (grain,water,mineral)==(bank['actualLiveGrains'],bank['actualWaterInLayer'],bank['actualQuarterMineralInLayer'])
 assert [physical['stats'][25]+water,4*physical['stats'][26]+mineral]==stock
 c=bank['actualPhysicalCounters'];assert len(c)==7 and 4*c[0]==mineral+c[4] and c[2]+c[3]<=4*c[0]-grain and c[6]>=c[0]
 return grain,mineral,water,c
def decode_graph(words,actual):
 assert len(words)>=12 and words[:3]==[0x504c3101,300,300] and len(words)==12+2*words[3]
 assert all(isinstance(x,int) and 0<=x<=4294967295 for x in words)
 cs=[words[i]|words[i+1]<<32 for i in (4,6,8,10)]
 assert cs==[actual['actualInsertedEdges'],actual['actualInvalidatedEdges'],actual['actualAtomicProjections'],actual['actualDirectRestorations']]
 flags=bytearray(300*300);last=-1;edges=direct=0
 for i,mask in zip(*(iter(words[12:]),)*2):
  assert last<i<90000 and 1<=mask<=7;last=i;flags[i]=mask
  if mask&(1|4):assert i%300+1<300
  if mask&2:assert i+300<90000
  edges+=bool(mask&1)+bool(mask&2);direct+=bool(mask&4)
 assert cs[0]-cs[1]==edges and cs[3]<=2*cs[2]
 assert (edges,direct)==(actual['actualGraphEdges'],actual['actualDirectMarks'])
 assert hashlib.sha256(flags).hexdigest()==actual['physicalLinkSHA']
 return dict(actualGraphRows=words[3],actualGraphEdges=edges,actualDirectMarks=direct,actualGraphCheckpointWords=len(words))
for row in daily[:-1]:
 t=row['tick'];assert row['bothObserverless'] is True and row['referencePhysical']==row['restoredPhysical'] and row['referenceBank']==row['restoredBank'] and row['referenceGraph']==row['restoredGraph']
 assert row['wholeWaterAndQuarterMinerals']==stock and row['actualRestoreCount']==sum(x<=t for x in restore_ticks)
 assert row['actualEcologyChecks']==t//8-B//8 and events<=row['actualChangedEventChecks']<=row['actualEcologyChecks'];events=row['actualChangedEventChecks']
 assert row['referencePhysical']['tick']==t
 _,_,_,c=decode_bank(row['referenceBank'],row['referencePhysical']);assert all(a>=b for a,b in zip(c,previous));previous=c
 assert row['referenceGraph']['independentOwnerOracleFalseEdges']==0
assert daily[-1]==dict(kind='actual-complete',bothObserverless=True,actualRestoreCount=2,actualEcologyChecks=50400,actualChangedEventChecks=events,physicalLayerCodecResearchOnly=True,lastTick=END)
tx=lines('actual-layer-restore-transactions.ndjson');assert [r['actualTick']for r in tx]==restore_ticks;details=[]
for r in tx:
 t=r['actualTick'];d=next(x for x in daily[:-1]if x['tick']==t)
 assert r['actualCheckpointRehydrated']is True and r['actualObserverAbsent']is True and r['actualMalformedRestoresRejectedWithoutMutation']==7
 assert r['actualPhysicalBefore']==r['actualPhysicalAfter']==d['restoredPhysical']
 assert r['actualBankBefore']==r['actualBankAfter']==d['restoredBank']
 assert r['actualGraphBefore']==r['actualGraphAfter']==d['restoredGraph']
 bank=r['actualBankBefore'];g=r['actualGraphBefore'];assert r['actualPhysicalBankWords']==bank['actualBankCheckpointWords'] and r['actualPhysicalCounters']==bank['actualPhysicalCounters']
 assert r['actualWholeWaterQuarterMinerals']==stock
 grain,mineral,water,_=decode_bank(bank,r['actualPhysicalBefore']);assert grain>0 and mineral>grain and g['actualDirectMarks']>0 and g['actualGraphEdges']>0
 details.append(dict(actualTick=t,actualLivingGrains=grain,actualQuarterMineral=mineral,actualWater=water,actualBankCheckpointWords=len(r['actualPhysicalBankWords']),**decode_graph(r['actualOperationGraphWords'],g),actualMalformedRejectedWithoutMutation=7))
print(json.dumps(dict(scope='Actual research-only physical layer restore transactions at defined active stable dates; both no Trial same physical biology; raw decoder and exact continuing state, no public save migration or release.',actual44PhysicalCheckpointsExact=True,actualEcologyBoundaryComparisons=50400,actualChangedEventPhysicalComparisons=events,actualRestoreCount=2,actualMalformedRejected=sum(x['actualMalformedRejectedWithoutMutation']for x in details),actualRestoreDetails=details,actualWholeWaterAndQuarterMinerals=stock,actualFinalPhysicalCounters=previous),indent=2))
