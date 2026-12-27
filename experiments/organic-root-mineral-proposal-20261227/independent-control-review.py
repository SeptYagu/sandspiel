#!/usr/bin/env python3
"""Read only actual compiled native OFF/ON controlled logs. Keep every fixture."""
import json,sys,collections
from pathlib import Path
def load(path):
 rows={}
 for line in Path(path).read_text().splitlines():
  if 'ORGANIC_ROOT_ACTUAL ' not in line:continue
  r=json.loads(line.split('ORGANIC_ROOT_ACTUAL ',1)[1]);k=(r['case'],r['seed']);assert k not in rows;rows[k]=r
 assert set(rows)=={(c,s)for c in range(16)for s in range(1,65)}
 return rows
off,on=map(load,sys.argv[1:3]);positive={0,1,2,10,13,14}
case=collections.defaultdict(collections.Counter)
for k,a in off.items():
 b=on[k];c=k[0];n=case[c];assert a['feature']==False and b['feature']==True
 assert not a['receiptPaid'] and b['receiptPaid']==(c in positive)
 for r in (a,b):
  assert (r['donorBefore'][1]>>4)-(r['donorAfter'][1]>>4)==int(r['receiptPaid'])
  assert (r['donorBefore'][1]&15)==(r['donorAfter'][1]&15)
  assert r['donorBefore'][2:]==r['donorAfter'][2:]
 assert a['stock']==b['stock']
 if c not in positive:assert {k:v for k,v in a.items()if k!='feature'}=={k:v for k,v in b.items()if k!='feature'},k;n['unchangedAllPhysicalReceiptControls']+=1
 if c in (13,14):assert b['donorAfter'][1]>>4==1
 n['actualOffNewSeeds']+=len(a['directTrueSeedIds']);n['actualOnNewSeeds']+=len(b['directTrueSeedIds'])
 n['actuallyPaidOrganicMineral']+=b['receiptPaid'];n['n']+=1
assert sum(r['actuallyPaidOrganicMineral']for r in case.values())==384
assert sum(r['unchangedAllPhysicalReceiptControls']for r in case.values())==640
assert sum(v['actualOnNewSeeds']-v['actualOffNewSeeds']for c,v in case.items()if c in positive)>0
print(json.dumps(dict(scope='actual independent controlled native fixed seeds OFF vs ON; candidate not formal',pairs=1024,actualPaid=384,fullyUnchangedControls=640,byCase={c:dict(v)for c,v in sorted(case.items())}),indent=2))
