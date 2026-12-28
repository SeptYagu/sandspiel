#!/usr/bin/env python3
"""Actual paid grazing, the original 1200 tick Mite clock and actual birth identities. This does not confer physiological eligibility at a future tick."""
import json,collections,sys
from pathlib import Path
p=Path(sys.argv[1]);end=404399;R=json.loads((p/'actual-terminal-trial.json').read_text())['records'];children=collections.defaultdict(set)
for i,r in enumerate(R):
 if r['species']=='Mite'and r['parent']is not None:children[r['parent']].add(r['birth'])
links=[json.loads(x)for x in(p/'actual-proven-low-grazes.ndjson').read_text().splitlines()];ev=[v for z in links for v in z['actualPaidGrazes']];groups=collections.defaultdict(list);days=collections.Counter()
for v in ev:
 i,t,b=v['eater'],v['tick'],v['eaterBirthStamp'];assert b>0;offset=(b-1)*37*8%1200;s=t+(offset-t)%1200
 assert all(z%1200==offset for z in children[i]);a=v['eaterAfter'];assert a[1]>=72 and a[2]&15>0 and a[2]>>4>0
 groups[(i,s)].append(t);days[(t-1199+9599)//9600]+=1
c=collections.Counter()
for (i,s),v in groups.items():
 en=(R[i]['finish']or[end])[0];c['groupsOwnersFollowedToClock']+=int(s<=en);c['livingWithoutAdequateFollowupOrDiedBefore']+=int(s>en);c['sameClockAsActualPaidFeeding']+=int(s in v);c['actuallyProducedRealChildAtNextClock']+=int(s in children[i])
print(json.dumps(dict(actualPaymentCount=len(ev),explicitPaidBitesD10to20=sum(97199<g['tick']<=193199 for g in ev),groupNote='Distinct observed (mite owner, next scheduled clock). A ready resource state at feeding does not prove the future actual clock was eligible. Exact same-tick meal preempts later decision.',rawFeedingEventsOnTheOriginalMiteClock=sum(t==s for (i,s),v in groups.items()for t in v),distinctSubsequentOwnerClocks=len(groups),counts=c,dailyPayments=days),indent=2))
