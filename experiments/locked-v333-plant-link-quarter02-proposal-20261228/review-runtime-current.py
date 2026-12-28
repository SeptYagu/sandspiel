"""Independent current actual non-test WASM physical checkpoint verification."""
from pathlib import Path
import json,sys,hashlib
p=Path(sys.argv[1]);wasm=sys.argv[2]
H=lambda v:hashlib.sha256(json.dumps(v,separators=(',',':')).encode()).hexdigest()
read=lambda n:[json.loads(x)for x in (p/n).read_text().splitlines()]
rows=read('actual-runtime-physical.ndjson');tx=read('actual-runtime-restores.ndjson')
start=1199;stop=[start+7*9600,start+28*9600]
assert len(rows)==45 and [x['tick']for x in rows[:-1]]==sorted([start,331200,*[start+d*9600 for d in range(1,43)]])
assert rows[-1]==dict(kind='actual-complete',lastTick=404399,actualRestoreCount=2,defaultInactive=True,unsupportedActiveOldCoarseUndoRefused=True,wholeResetClearsRuntime=True,nonTestWasm=True,wasmSHA256=wasm)
assert [r['tick']for r in tx]==stop
stock=rows[0]['stock'];last=[0]*7
for r in rows[:-1]:
 a=r['physical'];b=r['bank'];g=r['graph'];assert r['tick']==a['tick'];assert r['stock']==stock;assert r['actualRestoreCount']==sum(t<=r['tick'] for t in stop)
 for field in ('cellsSha','birthSha','temperatureSha','windSha','burnSha'):assert len(a[field])==64
 words=b['actualBankCheckpointWords'];assert len(words)%5==0 and H(words)==b['actualPhysicalOnlyBankSHA']
 previous=-1;n=w=q=0
 for i,meta,born,minerals,water in zip(*(iter(words),)*5):
  assert previous<i<360000;previous=i;w+=water;q+=minerals
  if meta:
   assert meta>>16==1 and (meta>>8&255)<=1 and 12<=meta&255<=100 and born<=r['tick'];n+=1;q+=1;w+=meta>>8&255
  else:assert born==0 and (minerals or water)
 assert (n,w,q)==tuple(b[k] for k in ('actualLiveGrains','actualWaterInLayer','actualQuarterMineralInLayer'))
 c=b['actualPhysicalCounters'];assert len(c)==7 and all(x>=y for x,y in zip(c,last));last=c
 assert c[0]*4==q+c[4]and c[2]+c[3]<=c[0]*4-n and c[6]>=c[0]
 assert [a['stats'][25]+w,4*a['stats'][26]+q]==stock
 assert g['actualInsertedEdges']-g['actualInvalidatedEdges']==g['actualGraphEdges'] and g['actualDirectRestorations']<=2*g['actualAtomicProjections']
for x in tx:
 r=next(r for r in rows[:-1]if r['tick']==x['tick']);w=x['words'];assert len(w)>=33 and w[0]==0x51423101 and len(w)==21+w[1]+w[2]
 assert x['malformedRejected']==7 and x['actualRestored'] and x['completePhysicalUnchanged']
 assert w[21:21+w[1]]==r['bank']['actualBankCheckpointWords']
 assert [w[i]|w[i+1]<<32 for i in range(3,17,2)]==r['bank']['actualPhysicalCounters']
 assert [w[17]|w[18]<<32,w[19]|w[20]<<32]==stock
 g=r['graph'];graph=w[21+w[1]:];assert graph[:3]==[0x504c3101,300,300] and len(graph)==12+2*graph[3]
 assert [graph[i]|graph[i+1]<<32 for i in (4,6,8,10)]==[g[k]for k in ('actualInsertedEdges','actualInvalidatedEdges','actualAtomicProjections','actualDirectRestorations')]
 flags=bytearray(90000);last_index=-1;edges=direct=0
 for i,m in zip(*(iter(graph[12:]),)*2):
  assert last_index<i<90000 and 0<m<8;last_index=i;flags[i]=m;edges+=bool(m&1)+bool(m&2);direct+=bool(m&4)
 assert hashlib.sha256(flags).hexdigest()==g['physicalLinkSHA'] and (edges,direct)==(g['actualGraphEdges'],g['actualDirectMarks'])
 assert edges>0 and direct>0 and r['bank']['actualLiveGrains']>0 and r['bank']['actualQuarterMineralInLayer']>r['bank']['actualLiveGrains']
assert last[0] and last[2] and last[3]
print(json.dumps(dict(scope='Actual independent non-test WASM, explicit experimental activation, no publication, no whole-save or browser acceptance.',actualWasmSHA256=wasm,actual44Snapshots=True,actualRestoreCount=2,actualMalformedRejected=14,actualStock=stock,actualFinalPhysicalCounters=last,defaultInactive=True,activeOldCoarseUndoRefused=True,wholeResetClearsRuntime=True),indent=2))
