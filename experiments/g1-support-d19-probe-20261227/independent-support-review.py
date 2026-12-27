#!/usr/bin/env python3
"""Read actual support/germination/movement evidence, no inferred cell transfer."""
from pathlib import Path
import sys,json,hashlib,collections
D=Path(sys.argv[1]);R=Path(sys.argv[2])
rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
actual=rows(D/'actual-probe-physical-lineage.ndjson');old=rows(R/'native-reference.ndjson')
ar=[a for a in actual if a['kind']in('actual-probe-D0','actual-probe-day')]
nr=[a for a in old if a['kind']in('actual-native-D0','actual-native-day')][:20]
assert len(ar)==len(nr)==20 and actual[-1]['allActualDailyCandidateMatches']==20 and actual[-1]['observerOffOnD1']
assert actual[-1]['lastTick']==183599 and actual[-1]['actualDetachedG1']==21
for a,b in zip(ar,nr):assert a['physical']==b['physical']and a['lineage']==b['lineage']
c=[a for a in actual if a['kind']=='actual-probe-D1-observer-off'];assert len(c)==1 and c[0]['physical']==ar[1]['physical']
t=json.loads((D/'actual-D19-trial.json').read_text());o=json.loads((R/'terminal-trial.json').read_text())
rec=t['records'];orec=o['records']
ids={i for i,r in enumerate(orec)if r['species']=='Plant'and r['parent']is not None and orec[r['parent']]['species']=='Seed' and orec[r['parent']]['parent'] is not None and orec[r['parent']]['parent']<100}
assert ids==set(actual[-1]['actualG1Ids']) and len(ids)==24
for i in ids:assert rec[i]==orec[i]and rec[i]['finish'] is not None
days=rows(D/'actual-g1-support-events.ndjson');assert len(days)==19
events=[];visits=collections.defaultdict(lambda:[0,0])
for a,b,c in zip(days,ar[:-1],ar[1:]):
 assert a['startTick']==b['physical']['tick']and a['endTick']==c['physical']['tick']
 data=a['actualSupportObservation']
 for k,v in data['actualRootPassTissueVisits'].items():
  k=int(k);assert k in ids and len(v)==2 and all(isinstance(n,int)and n>=0 for n in v)
  for i in range(2):visits[k][i]+=v[i]
 for e in data['events']:
  tick=e.get('tick',e.get('nativeTickAtMove'))
  assert a['startTick']<=tick<=a['endTick']
  events.append(e)
typ=collections.Counter(e['kind']for e in events)
germ={};emerge={};roots=collections.defaultdict(list);detach=collections.defaultdict(list);moves=[]
def wn(c):
 return (c[2],c[1])if c[0]==22 else (c[1]&15,c[1]>>4)
for n,e in enumerate(events):
 e=dict(e,eventOrdinal=n)
 kind=e['kind']
 if kind=='actual-support-related-particle-move':
  assert e['actualMoveCommitted']
  # Actual passed native material vs actual after movement, including heat.
  pre=e['srcBefore'];post=e['dstAfter'];other=e['srcAfter'];d=e['dstBefore']
  assert post['cell'][0]==e['originalMovePassedCell'][0]and other['cell'][0]==(e['originalSwapPassedCell'][0]if e['swap']else 0)
  assert post['temperature']==pre['temperature']and other['temperature']==d['temperature']
  if e['originalMovePassedCell'][0] in(22,23):
   assert post['cell'][:3]==e['originalMovePassedCell'][:3]
  if e['swap']and e['originalSwapPassedCell'][0]in(22,23):
   assert other['cell'][:3]==e['originalSwapPassedCell'][:3]
  if e['actualNearbyG1Sites']:
   assert set(e['actualNearbyG1Ids'])=={k for k,j in e['actualNearbyG1Sites']}
  moves.append(e);continue
 id=e['g1Id'];assert id in ids
 if kind=='actual-germination':
  assert id not in germ;germ[id]=e
  r=rec[id];seed=rec[r['parent']];assert e['seedId']==r['parent'] and e['parentF0']==seed['parent'] and e['tick']==r['birth']==seed['finish'][0] and seed['finish'][1]=='Germinated'
  assert e['projectedOrVisibleSite']==seed['endpoint'][0]
  assert e['actualSeedBefore'][:3]==[19,seed['endpoint'][1]['ra'],seed['endpoint'][1]['rb']]
  before=e['actualBedBefore'];after=e['actualBedAfter'];assert before[0]==after[0]in(22,23)
  w,n=wn(before);aw,an=wn(after);assert [w-aw,n-an]==[e['paidWater'],e['paidMineral']]
  assert e['immediateSiteContext']['below']['site']==e['paidBedSite']
  f=e['oldOptionalFirmSeatActualAdmissionContext']
  assert f['allWouldAdmit']==all(f[k]for k in('paidVisibleLitter','spentLitter','hydratedPlant','firmSoilBelow','openLateral','noSharedClaims','noHazard'))
 elif kind=='actual-hidden-emergence':
  assert id not in emerge and not germ[id]['visibleDirect'];assert e['actualEmergenceSite']+1==e['restoredHostSite']==germ[id]['projectedOrVisibleSite']
  emerge[id]=e
 elif kind=='actual-root-pass-context':roots[id].append(e)
 elif kind=='actual-detached-tissue-commit':detach[id].append(e)
 else:raise ValueError(kind)
assert set(germ)==ids and set(emerge)=={id for id,e in germ.items()if not e['visibleDirect']}
assert len([id for id in ids if rec[id]['finish'][1]=='Detached'])==21
summaries=[];counts=collections.Counter()
for id in sorted(ids):
 r=rec[id];g=germ[id];t0=r['birth'];t1,why=r['finish'];dt=t1-t0
 early=[p for p in roots[id]if p['tick']<=t1]
 terminal=[p for p in detach[id]if p['actualWholeG1Finish']is not None]
 assert len(terminal)==int(why=='Detached')
 if terminal:
  q=terminal[0];assert q['actualWholeG1Finish']==r['finish'];assert any(p['tick']==q['tick']and p['site']==q['site']and not p['rootedOriginalComputed'] and p['eventOrdinal']<q['eventOrdinal']for p in roots[id])
    # Exact actual direct contact removal: there was a live G1 actual site
    # immediately above or beside the support source and that actual support
    # material left it; no claim this was unique cause or the initial parcel.
 rel=[m for m in moves if (id in m['actualNearbyG1Ids']or id in m['actualOriginalPaidBedCoordinateG1Ids']) and t0<=m['nativeTickAtMove']<=t1
      and (not terminal or m['eventOrdinal']<terminal[0]['eventOrdinal'])]
 anch=[]
 for m in rel:
  src=m['src'];after=m['srcAfter']['cell'][0]
  if m['srcBefore']['cell'][0]not in(22,23)or after in(22,23):continue
  rooted_sites=[j for k,j in m['actualNearbyG1Sites']if k==id and (src==j+1 and src//300==j//300 or abs(src-j)==300)]
  if rooted_sites:anch.append(dict(eventOrdinal=m['eventOrdinal'],tick=m['nativeTickAtMove'],actualSrc=src,actualDst=m['dst'],siteOfLivingG1=rooted_sites,actualMaterial=m['srcBefore']['cell'][0],materialRemaining=after))
 counts['germinatedOrganic']+=g['actualBedBefore'][0]==23;counts['germinatedSoil']+=g['actualBedBefore'][0]==22
 counts['actualHiddenEmergence']+=id in emerge;counts['oldFirmSeatActualStateWouldAdmit']+=g['oldOptionalFirmSeatActualAdmissionContext']['allWouldAdmit']
 counts['actualDetached']+=why=='Detached'
 if why=='Detached':
  counts['detachedWithDirectActualAnchorRemovalBeforeDeath']+=bool(anch)
  counts['detachedOldFirmSeatWouldAdmitAtGermination']+=g['oldOptionalFirmSeatActualAdmissionContext']['allWouldAdmit']
  counts['detachedNoSuchDirectActualAnchorRemovalObserved']+=not bool(anch)
 summaries.append(dict(id=id,seedId=g['seedId'],parentF0=g['parentF0'],birth=t0,finish=r['finish'],duration=dt,originalGermination=g,actualHiddenEmergence=emerge.get(id),
   priorActualUnrootedRootContexts=[p for p in early if not p['rootedOriginalComputed']],actualRootPassTissueVisits=visits[id],
   actualSupportRelatedMovements=len(rel),actualDirectAnchorRemovalObservations=anch))
print(json.dumps(dict(scope='actual candidate D19 unchanged native physics, direct germination payment and support moves; no change to rules or proven mitigation',
 actualDailyFullParity=20,actualD1ObserverOffOn=True,all24G1OldTerminalRecordsExact=True,eventsByKind=dict(typ),counts=dict(counts),
 actualPerG1=summaries,actualEventsSHA256=sha(D/'actual-g1-support-events.ndjson')),indent=2))
