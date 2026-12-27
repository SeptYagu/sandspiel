#!/usr/bin/env python3
"""Actual #118 Soil support movement context, without claiming body eligibility."""
from pathlib import Path
import json,sys,hashlib
p=Path(sys.argv[1]);events=[]
dayfile=p/'actual-field/actual-g1-support-events.ndjson'
for d in (json.loads(l)for l in dayfile.read_text().splitlines()):
 for e in d['actualSupportObservation']['events']:
  if e['kind']=='actual-support-related-particle-move'and e['srcBefore']['cell'][0]==22:events.append(e)
assert len(events)==6
s=json.loads((p/'actual-support-summary.json').read_text());terminal={r['id']:r['finish']for r in s['actualPerG1']}
rows=[]
for e in events:
 assert e['actualMoveCommitted'] and e['srcBefore']['cell'][1:3]==[0,0] and e['dstBefore']['cell'][0]==0 and e['srcAfter']['cell'][0]==0
 h=300;src=e['src'];dst=e['dst'];dx=dst//h-src//h;assert abs(dx)==1 and dst-src==1+dx*h
 above=[id for id,j in e['actualNearbyG1Sites']if j+1==src and j//h==src//h]
 rows.append(dict(tick=e['nativeTickAtMove'],src=src,dst=dst,dx=dx,actualSource=e['srcBefore'],actualDestination=e['dstBefore'],actualAfter=e['dstAfter'],
  actualG1DirectlyAbove=above,actualTerminal=[dict(id=id,finish=terminal[id],ticksBefore=terminal[id][0]-e['nativeTickAtMove'])for id in above],
  actualNearbyG1=e['actualNearbyG1Sites'],actualOriginalBedCoordinates=e['actualOriginalPaidBedCoordinateG1Ids'],
  overheadBodyTargetNotObservedAtThisMove=True))
near=[x for r in rows for x in r['actualTerminal']if x['finish'][1]=='Detached'and 0<=x['ticksBefore']<=8]
assert [(x['id'],x['ticksBefore'])for x in near]==[(1102,1),(1484,6)]
print(json.dumps(dict(scope='Actual old direct Soil movements, not counterfactual eligibility; original #118 had connected tissue in some cases, destination above Soil not measured at move.',actualSoilMoves=len(rows),actualDirectBelowG1NearDetached=near,actualEventSHA256=hashlib.sha256(dayfile.read_bytes()).hexdigest(),rows=rows),indent=2))
