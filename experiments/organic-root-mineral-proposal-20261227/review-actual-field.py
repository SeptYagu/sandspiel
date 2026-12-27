#!/usr/bin/env python3
"""Actual native only. Do not require a favorable outcome; retain all rows."""
from pathlib import Path
import json,sys,collections,statistics,hashlib
d=Path(sys.argv[1]);ref=Path(sys.argv[2])
rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
a=rows(d/'actual-native-lineage.ndjson');old=rows(ref);payments=rows(d/'actual-organic-payment-days.ndjson')
assert a[-1]['kind']=='actual-complete' and a[-1]['newCandidateActualNativeOnly'] and not a[-1]['noExpiry']
assert a[-1]['oldStockD0Exact'] and a[-1]['observerOffOnD1Exact']
ac=[r for r in a if r['kind']in ('actual-native-D0','actual-native-day')];st=[r for r in old if r['kind']in ('actual-native-D0','actual-native-day')]
assert len(ac)==len(st)==40 and len(payments)==39
assert ac[0]==st[0]
off=[r for r in a if r['kind']=='actual-native-D1-observer-off'];assert len(off)==1 and off[0]['physical']==ac[1]['physical']
for x,y in zip(ac,st):
 assert x['physical']['tick']==y['physical']['tick']
 assert sum(x['physical']['water'])==sum(y['physical']['water']) and sum(x['physical']['minerals'])==sum(y['physical']['minerals'])
 assert x['physical']['stats'][25:27]==y['physical']['stats'][25:27]
owners=collections.Counter();daily=[]
for p,x,y in zip(payments,ac[1:],st[1:]):
 assert p['endTick']==x['physical']['tick'] and p['paid']==len(p['actualPayments'])
 for r in p['actualPayments']:
  assert p['startTick']<r['tick']<=p['endTick'] and r['rootMineralBefore']==0 and r['rootMineralAfter']==1
  assert r['donorMineralBefore']==r['donorMineralAfter']+1 and r['donorWater']>0 and r['rootWater']>0 and r['donorTemperature']>0
  owners[r['owner']]+=1
 def measure(r):
  ph=r['physical'];l=r['lineage']
  return dict(F0SeedsByDeadline=l['directF0SeedCountByNormalDeadline'],allParentSeeds=l['allParentTrueSeedIds'],F0Alive=l['maternalLiveIndividualCount'],
      directF0Germinated=sum(l['directF0SeedGerminatedByMother']),rootedG1=len(l['rootedSampledG1Ids']),grass=ph['stats'][11],
      mites=ph['stats'][15],fungus=ph['stats'][18],predator=ph['stats'][24],animalBirth=ph['birth'])
 daily.append(dict(tick=p['endTick'],actualOrganicPayments=p['paid'],originalStock=measure(y),newNative=measure(x)))
assert sum(owners.values())==a[-1]['actualPaidOrganicMinerals']
terminal=json.loads((d/'actual-terminal-trial.json').read_text());records=terminal['records']
assert [r['finish']for r in records[:100]]==ac[-1]['lineage']['motherFinish']
assert all(r['species']=='Plant' and r['parent'] is None and not r['arrival'] and r['birth']==1199 for r in records[:100])
actual_ids=[(i,r['parent'],r['birth'],r['finish'])for i,r in enumerate(records)if r['species']=='Seed' and r['parent'] is not None and r['parent']<100]
observed=[(r['seedId'],r['parentF0'],r['birthTick'],r['finish'])for r in ac[-1]['lineage']['directF0SeedIds']]
assert actual_ids==observed
def finish(x):
 v=x[-1]['lineage'];assert all(s is not None for s in v['motherFinish'])
 lives=[(s[0]-1199)/9600 for s in v['motherFinish']]
 return dict(lifeMean=statistics.mean(lives),lifeMedian=statistics.median(lives),causes=dict(collections.Counter(s[1]for s in v['motherFinish'])),
  directSeeds=v['directF0SeedCountByNormalDeadline'],allParentSeeds=v['allParentTrueSeedIds'],perMother=v['directF0SeedByMother'],
  germinated=sum(v['directF0SeedGerminatedByMother']),uniqueRootedG1Ever=len(set().union(*(set(r['lineage']['rootedSampledG1Ids'])for r in x))),rootedAtEnd=len(v['rootedSampledG1Ids']))
s=finish(st);n=finish(ac)
print(json.dumps(dict(scope='actual native candidate vs already archived exact actual stock native; no candidate WASM replay yet; no qualification',
 oldNativeSHA256=hashlib.sha256(ref.read_bytes()).hexdigest(),nativeDailyCheckpoints=40,actualPaidMinerals=sum(owners.values()),
 actualPaidMineralsToF0=sum(v for k,v in owners.items()if k<100),distinctF0RecipientMothers=sum(k<100 for k in owners),
 perOwnerActualPayments=dict(owners),daily=daily,stock=s,candidate=n,pairedMotherSeedGain=sum(b>a for a,b in zip(s['perMother'],n['perMother'])),
 pairedMotherSeedLoss=sum(b<a for a,b in zip(s['perMother'],n['perMother']))),indent=2))
