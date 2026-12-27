#!/usr/bin/env python3
import collections,json,sys,hashlib
from pathlib import Path
d=Path(sys.argv[1]); days=[json.loads(x)for x in (d/'actual-founder-gate-census.ndjson').read_text().splitlines()]
phys=[json.loads(x)for x in (d/'actual-probe-physical-lineage.ndjson').read_text().splitlines()]
trial=json.loads((d/'actual-D26-terminal-trial.json').read_text()); rec=trial['records'];end=phys[-2];assert end['physical']['tick']==250799
assert len(days)==26 and not trial['no_expiry']
assert all(r['species']=='Plant' and r['parent'] is None and not r['arrival'] and r['birth']==1199 for r in rec[:100])
assert [r['finish'] for r in rec[:100]]==end['lineage']['motherFinish']
genuine=[(i,r['parent'],r['birth'],r['finish']) for i,r in enumerate(rec) if r['species']=='Seed' and r['parent'] is not None and r['parent']<100]
logged=[(r['seedId'],r['parentF0'],r['birthTick'],r['finish'])for r in end['lineage']['directF0SeedIds']]
assert genuine==logged and len(genuine)==230
ids=[(s['seed_id'],s['parent'],s['tick'])for d in days for s in d['actualSeedReceipts']]
assert sorted(ids)==[(i,p,t)for i,p,t,f in genuine]
all_seed_records=[r for r in rec if r['species']=='Seed' and r['parent'] is not None and rec[r['parent']]['species']=='Plant']
assert len(all_seed_records)==end['lineage']['allParentTrueSeedIds']==283
for i in end['lineage']['rootedSampledG1Ids']:
 assert rec[i]['species']=='Plant'
assert all(p is None or (isinstance(p,int) and 0<=p<len(rec)) for p in trial['positions'])
assert all(s['allChecksValid'] and len(s['completeParentRows'])==100 for s in days)
def counts(lo,hi,which,mask):
 byowner=collections.Counter();byday={}
 for d in days[lo-1:hi]:
  v={r['id']:dict(r[which]['mask']).get(mask,0)for r in d['completeParentRows']}
  byowner.update(v);byday[d['day']]=sum(v.values())
 return dict(count=sum(byowner.values()),motherCount=sum(n>0 for n in byowner.values()),daysCount=sum(n>0 for n in byday.values()),
             allMothers=[dict(id=i,count=byowner[i])for i in range(100)],allDays=byday)
zero=days[5:20]
assert all(not d['actualSeedReceipts'] for d in zero)
assert all(p['lineage']['maternalLiveIndividualCount']==100 for p in phys if p['kind']=='actual-probe-day' and 6<=(p['physical']['tick']-1199)//9600<=20)
term_visits=sum(r['terminal']['visits']for d in zero for r in d['completeParentRows'])
side_visits=sum(r['side']['visits']for d in zero for r in d['completeParentRows'])
no_mineral=sum(r['terminal']['zeroMineral']for d in zero for r in d['completeParentRows'])
timing_only=sum(v for d in zero for r in d['completeParentRows'] for mask,v in r['terminal']['mask'] if mask!=0 and mask&255==0)
r=dict(scope='independent actual terminal Trial identity and stalled-interval distribution; counts are visits, not births',
 terminalTrialSHA256=hashlib.sha256((Path(sys.argv[1])/'actual-D26-terminal-trial.json').read_bytes()).hexdigest(),
 terminalTick=end['physical']['tick'],terminalTrialRecords=len(rec),positions=len(trial['positions']),
 actualDirectSeedIdsMatched=len(genuine),actualAllParentSeeds=len(all_seed_records),actualRootedD26=end['lineage']['rootedSampledG1Ids'],
 timeWindowDays=[6,20],trueDirectSeeds=0,liveMothersOnEachDailyCheckpoint=100,
 actualTerminalVisits=term_visits,actualSideVisits=side_visits,terminalOnlyTimingBlocked=timing_only,actualTissueMineralZeroVisits=no_mineral,
 fractionActualTissueMineralZero=no_mineral/term_visits,
 terminalOverheadOnly=counts(6,20,'terminal',128),terminalBelowOnly=counts(6,20,'terminal',32),
 sideMineralOnly=counts(6,20,'side',8),sideTargetOnly=counts(6,20,'side',16),
 sideOriginalGrowthDrawPassed=sum(r['side']['originalGrowthDrawPassed']for d in zero for r in d['completeParentRows']),
 sideOriginalActualTargetSome=sum(r['side']['actualTargetSome']for d in zero for r in d['completeParentRows']),
 sideOriginalSeedDrawEligible=sum(r['side']['actualSeedDrawEligible']for d in zero for r in d['completeParentRows']),
 sideOriginalSeedDrawSelected=sum(r['side']['actualSeedSelected']for d in zero for r in d['completeParentRows']))
assert (r['terminalOverheadOnly']['count'],r['terminalOverheadOnly']['motherCount'],r['terminalOverheadOnly']['daysCount'])==(35277,100,15)
assert (r['sideMineralOnly']['count'],r['sideMineralOnly']['motherCount'],r['sideMineralOnly']['daysCount'])==(897645,50,15)
assert timing_only==0
print(json.dumps(r,indent=2,sort_keys=True))
