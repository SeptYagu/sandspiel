#!/usr/bin/env python3
"""Actual #118 geometry at germination only, not a movement-time eligibility claim."""
from pathlib import Path
import json,hashlib,sys
p=Path(sys.argv[1])
s=json.loads(p.read_text());assert s['actualDailyFullParity']==20 and s['all24G1OldTerminalRecordsExact']
rows=[]
for a in s['actualPerG1']:
 g=a['originalGermination'];c=g['immediateSiteContext']
 neigh={k:c[k]['cell'][0]if c[k] else None for k in ['above','left','right','below','belowTwo']}
 singleton=neigh['above']!=11 and all(neigh[k] not in(11,22,23)for k in ['left','right'])
 rows.append(dict(id=a['id'],duration=a['duration'],terminal=a['finish'][1],actualVisible=g['visibleDirect'],actualAtGermination=neigh,
   singletonNoSideSupportAtGermination=singleton,
   actualOldPredicateNoSharedClaimsAtGermination=g['oldOptionalFirmSeatActualAdmissionContext']['noSharedClaims'],
   actualRecordedMoves=a['actualDirectAnchorRemovalObservations']))
early=[r for r in rows if r['terminal']=='Detached' and r['duration']==8]
assert len(early)==8 and all(r['actualVisible'] and r['singletonNoSideSupportAtGermination']and r['actualOldPredicateNoSharedClaimsAtGermination'] for r in early)
print(json.dumps(dict(scope='Actual #118 germination context, not physical snapshot at later move; no prediction of carry eligibility or effect.',
 sourceSummarySHA256=hashlib.sha256(p.read_bytes()).hexdigest(),
 actualSingleStepDetachedAtBirthGeometry=len(early),rows=rows),indent=2))
