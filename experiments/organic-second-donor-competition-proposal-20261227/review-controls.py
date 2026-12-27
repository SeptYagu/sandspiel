#!/usr/bin/env python3
"""Review only actual printed native controlled geometries."""
from pathlib import Path
import json,sys
p=Path(sys.argv[1]);tag='ACTUAL_DONOR_COMPETITION_CONTROL '
rows=[json.loads(l[len(tag):])for l in p.read_text().splitlines()if l.startswith(tag)]
assert len(rows)==64 and {(r['case'],r['seed'])for r in rows}=={(c,s)for c in range(4)for s in range(1,17)}
for r in rows:
 case=r['case'];pay=r['actualPaid'];obs=r['actualObservation']
 assert r['rngExact'] and len(r['materialLedger'])==2
 second=[p for p in pay if p['rootMineralBefore']==1];first=[p for p in pay if p['rootMineralBefore']==0]
 n1obs=[o for o in obs if o['kind']=='actual-second-payment'];later=[o for o in obs if o['kind']=='actual-later-zero-reserve-attempt']
 assert (len(second),len(first),len(n1obs),len(later))==[(1,0,1,1),(0,1,0,0),(1,1,1,1),(1,1,1,0)][case]
 for p in pay:
  assert p['rootMineralAfter']==p['rootMineralBefore']+1 and p['donorMineralBefore']==p['donorMineralAfter']+1
 if case in (0,2):
  l=later[0];assert l['actualNoOtherEligibleDonor']==(case==0)
  c=l['previouslyExhaustedPhysicalContacts'];assert len(c)==1 and c[0]['sameOneRealMineralDepleted'] and not c[0]['sameTrueOwner']
  assert l['tick']==n1obs[0]['tick']==pay[0]['tick']
 if case in (0,2,3):assert n1obs[0]['exhaustedLastRealN']==(case!=3)
print(json.dumps(dict(scope='actual paid physical control geometries only, not ordinary-world reproduction or realized priority gain',actualAll64IndependentControlsPass=True,actualObservedUnserved16=True,actualReversedOrderNeutral16=True,actualOtherDonorPaid16=True,actualNonExhaustedDonorNeutral16=True),indent=2))
