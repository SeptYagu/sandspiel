#!/usr/bin/env python3
"""Independently enforce real same-root prefix across source versions before D42."""
from pathlib import Path
import json,sys,hashlib
P,R=map(Path,sys.argv[1:3]);rows=lambda q:[json.loads(l)for l in q.read_text().splitlines()]
actual=rows(P/'actual-root-prefix.ndjson');old=[x for x in rows(R/'native-reference.ndjson')if x['kind']in ('actual-native-D0','actual-native-day')]
pays=rows(P/'actual-root-prefix-payments.ndjson');oldp=rows(R/'prior-organic-payments.ndjson')
assert len(actual)==5 and len(pays)==3 and actual[-1]['kind']=='actual-root-prefix-complete'
assert actual[:4]==old[:4] and pays==oldp[:3]
assert [x['physical']['tick']for x in actual[:4]]==[1199,10799,20399,29999]
tot=sum(x['paid']for x in pays);maternal=sum(r['owner']<100 for x in pays for r in x['actualPayments'])
assert tot>0 and maternal>0 and actual[-1]['actualPaidOrganicMinerals']==tot and actual[-1]['actualPaidF0Minerals']==maternal
assert all(x['paid']==len(x['actualPayments'])for x in pays)
print(json.dumps(dict(scope='actual current-v331 root-only D0-D3 native cross-source reference qualification only, no new root-only D42',actualRootD0D3AndPaidReceiptsExact=True,actualRootPrefixCheckpoints=4,actualRootPrefixPaidTotal=tot,actualRootPrefixPaidF0Minerals=maternal,
 lastTick=actual[-1]['lastTick'],oldRootD42NotRerun=True,actualPrefixSHA256=hashlib.sha256((P/'actual-root-prefix.ndjson').read_bytes()).hexdigest()),indent=2))
