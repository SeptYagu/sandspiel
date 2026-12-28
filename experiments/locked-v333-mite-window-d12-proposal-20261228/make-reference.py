import json,sys,hashlib
from pathlib import Path
def h(v):return hashlib.sha256(json.dumps(v,sort_keys=True,separators=(',',':')).encode()).hexdigest()
P=Path(__file__).parent;d={}
for label,run,folder,arm,art in [('prior',52195602557,'sand-locked-v333-fresh02-run133-actual-20261228','second',18010028692),('new',52196980580,'sand-locked-v333-paid-graze02-run134-actual-20261228','actual-field',18010877306)]:
 p=P.parent/folder/'grass-300'/arm;cut=116399
 rr=[json.loads(z) for z in(p/'actual-native-lineage.ndjson').read_text().splitlines()];st=[q for q in rr if q['kind']in ('actual-native-D0','actual-native-day')and q['physical']['tick']<=cut];org=[json.loads(z)for z in(p/'actual-organic-payment-days.ndjson').read_text().splitlines()][:12];R=json.loads((p/'actual-terminal-trial.json').read_text())['records']
 ids=[i for i,r in enumerate(R)if r['birth']<=cut];assert ids==list(range(len(ids)))and len(st)==13 and len(org)==12
 pp=[[r['species'],r['parent'],r['birth'],r['arrival'],r['finish'] if r['finish']and r['finish'][0]<=cut else None]for r in R[:len(ids)]]
 children=[i for i,r in enumerate(R)if r['species']=='Mite'and r['parent']is not None and 97199<r['birth']<=cut]
 d[label]=dict(run=run,artifact=art,completeOriginalStateAndLineage=[h(z)for z in st],completeOriginalOrganicPayments=[h(z)for z in org],fullOriginalProjectedEveryPhysicalIdentity=h(pp),realChildIDsAcrossWindow=h(children),numRealChildren=len(children))
print(json.dumps(d,indent=2))
