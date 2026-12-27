from pathlib import Path
import sys,json,collections,hashlib
p=Path(sys.argv[1]);s=json.loads((p/'actual-support-summary.json').read_text())
ev=[e for d in (json.loads(l) for l in (p/'actual-field/actual-g1-support-events.ndjson').read_text().splitlines()) for e in d['actualSupportObservation']['events']]
rawMoves=[e for e in ev if e['kind']=='actual-support-related-particle-move']
assert len(rawMoves)==40 and all(e['actualMoveCommitted'] and e['srcAfter']['cell'][0]==0 and e['dstAfter']['cell'][:3]==e['originalMovePassedCell'][:3] for e in rawMoves)
A=s['actualPerG1'];D=[a for a in A if a['finish'][1]=='Detached']
assert len(A)==24 and len(D)==21 and all(a['originalGermination']['visibleDirect'] for a in A)
rows=[]
for a in A:
 g=a['originalGermination'];i=a['id'];bed=g['paidBedSite'];tt,why=a['finish']
 rel=a['actualDirectAnchorRemovalObservations']
 actual=[]
 for r in rel:
  e=ev[r['eventOrdinal']]
  assert e['actualMoveCommitted'] and i in e['actualNearbyG1Ids'] and e['srcBefore']['cell'][0] in (22,23) and e['srcAfter']['cell'][0]==0
  assert r['actualSrc']==e['src'] and r['actualDst']==e['dst'] and r['tick']==e['nativeTickAtMove']
  actual.append({**r,'ticksBeforeTerminal':tt-r['tick'],'originalPaidBedCoordinate':e['src']==bed,'verticalDownward':e['dst']==e['src']+1,
                 'directlyBelowLivingG1':any(e['src']==j+1 and e['src']//300==j//300 for j in r['siteOfLivingG1']),
                 'sourceCellBefore':e['srcBefore']['cell'],'destinationBefore':e['dstBefore']['cell']})
 unrooted=a['priorActualUnrootedRootContexts']
 assert all(not e['rootedOriginalComputed'] and not e['directAnchor'] for e in unrooted)
 if why=='Detached':assert unrooted
 last=max(actual,key=lambda r:r['eventOrdinal']) if actual else None
 rows.append(dict(id=i,birth=a['birth'],terminal=a['finish'],duration=a['duration'],germinationBedSpecies=g['actualBedBefore'][0],
   belowBedAtGerminationSpecies=g['actualPaidBedContext']['below']['cell'][0],
   oldSeatActualGateFailures=[k for k,v in g['oldOptionalFirmSeatActualAdmissionContext'].items() if k!='allWouldAdmit' and not v],
   actualDirectAnchorRemovals=actual,lastObservedAnchorRemoval=last,unrootedTissueCount=len(unrooted)))
d=[r for r in rows if r['terminal'][1]=='Detached']
assert all(r['germinationBedSpecies']==23 for r in d)
close=[r for r in d if r['lastObservedAnchorRemoval'] and r['lastObservedAnchorRemoval']['ticksBeforeTerminal']<=8]
immediate=[r for r in d if r['duration']==8]
assert len(close)==17 and len(immediate)==8 and all(any(x['originalPaidBedCoordinate'] and x['verticalDownward'] and x['directlyBelowLivingG1'] and x['actualMaterial']==23 for x in r['actualDirectAnchorRemovals']) for r in immediate)
print(json.dumps(dict(scope='Observed support/material changes only. Original bed coordinate is not persistent material identity. No counterfactual benefit assumed.',
 rows=rows,counters=dict(
 actualG1Terminal=dict(collections.Counter(r['terminal'][1] for r in rows)),
 actualDetachedGerminationBed=dict(collections.Counter(r['germinationBedSpecies'] for r in d)),
 actualDetachedBelowBedAtGermination=dict(collections.Counter(r['belowBedAtGerminationSpecies'] for r in d)),
 actualDetachedOldSeatFailedCriteria=dict(collections.Counter(k for r in d for k in r['oldSeatActualGateFailures'])),
 actualMovesByMaterial=dict(collections.Counter(e['srcBefore']['cell'][0] for e in rawMoves)),
 actualMovesBodyPlant=sum(e['srcBefore']['cell'][0]==11 for e in rawMoves),
 actualDetachedAnyDirectAnchorRemoval=sum(bool(r['lastObservedAnchorRemoval']) for r in d),
 actualDetachedLastAnchorRemovalWithin8=len(close),
 actualD19DetachedWithin8AfterGerminationAndOriginalBedDown=len(immediate),
 actualDetachedLastRemovalDirectlyBelowLivingG1=sum(r['lastObservedAnchorRemoval']['directlyBelowLivingG1'] for r in d if r['lastObservedAnchorRemoval']),
 actualDetachedLastRemovalWithin8DirectlyBelowLivingG1=sum(r['lastObservedAnchorRemoval']['directlyBelowLivingG1'] for r in close),
 actualDetachedLastRemovalWithin8OrganicVerticalDown=sum(r['lastObservedAnchorRemoval']['actualMaterial']==23 and r['lastObservedAnchorRemoval']['verticalDownward'] and r['lastObservedAnchorRemoval']['directlyBelowLivingG1'] for r in close),
 actualDetachedNoObservedDirectAnchorRemoval=[r['id'] for r in d if not r['lastObservedAnchorRemoval']],
 actualUnrootedTissueWithoutDirectAnchor=sum(r['unrootedTissueCount']for r in d),
 actualNonDetachedWithObservedAnchorRemoval=[r['id']for r in rows if r['terminal'][1]!='Detached' and r['lastObservedAnchorRemoval']]),
 actualRawInputsSHA256={n:hashlib.sha256((p/n).read_bytes()).hexdigest() for n in ['actual-support-summary.json','actual-field/actual-g1-support-events.ndjson','actual-field/actual-D19-trial.json','actual-field/actual-probe-physical-lineage.ndjson']}),indent=2))
