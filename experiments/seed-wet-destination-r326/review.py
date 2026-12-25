"""Actual existing occupied-bed egress restricted to real ready wet destination, same exact original baseline."""
from pathlib import Path
import hashlib,json,os,sys,importlib.util
read=lambda p:json.loads(p.read_bytes());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=['6723231959b0ebe9b0dd070cc12904b9670e48d4','e614268410156524599eac1d78f204b9e817d289','1ee5e966ff4c34e70884cc944ecb43ce88589757']
binary='345503ea83b6d6c24573c85bb54d4811f0225c70187b0169b451e084498f736b'
p=Path(__file__).resolve().parent.parent/'whole-seed-pocket-r316'/'review.py'
spec=importlib.util.spec_from_file_location('ordinary',p);old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
def root_snapshot(v):
 rows=v['actualRootReserveSnapshotDays'];assert len(rows)==len(v['days'])==57
 key=['actualLivingGrassCells','actualLivingGrassStoredNZero','actualPotentiallyEdibleLivingGrassCells','actualPotentiallyEdibleGrassStoredNZero','actualDirectRootContactsByTissue','actualHydratedNZeroRootTissues','actualHydratedNZeroRootOwners','actualHydratedNZeroRootsWithoutAnyWarmDirectSoilMineral','actualSuchDistinctOwners','actualSuchRootsWithWetContiguousSecondarySpareSoilMineral','actualSuchDistinctDeepOwners','actualDistinctSecondarySoilDonorCells','actualSuchRootsWithWetDirectSpareOrganicMineral','actualSuchDistinctOrganicOwners','actualDistinctOrganicDonorCells']
 def face3(i):return [j for j in (i+1 if i%450+1<450 else -1,i-450,i+450)if 0<=j<450**2]
 for i,(r,d)in enumerate(zip(rows,v['days'])):
  assert (r['day'],r['tick'])==(d['day'],d['tick'])==(i,d['tick']);k=[r[a]for a in key];assert all(isinstance(a,int) and a>=0 for a in k)
  l,ln,e,en,root,wet,wo,none,no,deep,do,dd,org,oo,od=k
  assert ln<=l and en<=e<=l and en<=ln and root<=l and no<=none<=wet<=ln and root>=wet>=wo and do<=deep<=none and oo<=org<=none and (deep==0)==(dd==0) and (org==0)==(od==0)
  buckets=r['actualOrganicDecayProgressBuckets_0_23_24_47_48_71_72plus'];assert len(buckets)==4 and all(a>=0 for a in buckets)and sum(buckets)==od
  for mode,ex,count in [('deep',r['actualSecondaryExample'],deep),('organic',r['actualOrganicExample'],org)]:
   assert (ex is None)==(count==0)
   if ex is None:continue
   rootcell=ex['rootCell'];assert rootcell['species']=='Plant' and rootcell['rb']&15>0 and rootcell['rb']>>4==0 and ex['owner']>=0
   if mode=='deep':
    assert ex['immediateSoil']in face3(ex['root']) and ex['secondarySoil']in face3(ex['immediateSoil'])
    a,b=ex['immediateCell'],ex['secondaryCell'];assert a['species']==b['species']=='Soil' and a['ra']==0 and a['rb']>0 and b['ra']>=2 and b['rb']>0 and ex['immediateHeat']>0 and ex['secondaryHeat']>0
   else:
    assert ex['organic']in face3(ex['root']);a=ex['organicCell'];assert a['species']=='Organic' and a['ra']&15>0 and a['ra']>>4>=2 and ex['organicHeat']>0
 return {'actualDailyReadOnlySnapshotCountsNotEvents':{k:sum(r[k]for r in rows)for k in key},'actualDailyMaximaNotAllTimeUnique':{k:max(r[k]for r in rows)for k in key},'actualDailyObservedOpportunitySamples':rows,'actualNoCounterfactualTransportOrFeedingClaim':True,'actualPriorSnapshotsUnknown':True}
def pair(A,B):
 a,b=read(A/'native.json'),read(B/'native.json');oa=old.check_observer(a,False);ob=old.check_observer(b,False)
 assert a['case']==b['case'] and a['arm']==b['arm'] and not a['untreated'] and not b['untreated']
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 assert (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binary
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 for k in ('opening','budget','identicalBrushPlacementSHA'):assert a[k]==b[k]
 assert [x[:2]for x in a['initialSeeds']]==[x[:2]for x in b['initialSeeds']] and a['days'][0]==b['days'][0]
 assert oa['actualSideDetourEnabled'] and ob['actualSideDetourEnabled'] and oa['actualFullBedDetourEnabled'] and ob['actualFullBedDetourEnabled']
 assert ob['actualOccupiedBedWetDestinationOnlyEnabled'] and 'actualOccupiedBedWetDestinationOnlyEnabled' not in oa
 rows=ob['actualOccupiedBedSideDetourReceipts'];ids=set();last=-1;shape=lambda c:(c['species'],c['ra'],c['rb'])
 for r in rows:
  t=r['actualTick'];assert t>=last and b['days'][0]['tick']<=t<=b['days'][-1]['tick'];last=t;ids.add(r['actualSeed'])
  assert len(set(r[k]for k in ('actualSeed','actualBlockingPlant','actualOccupiedBedSeed')))==3
  p,q,d,h,dx=(r[k]for k in ('actualSource','actualSide','actualDestination','actualBlocker','actualDx'))
  assert dx in (-1,1) and 0<=min(p,q,d,h)<=max(p,q,d,h)<450**2 and q==p+450*dx and d==q+1 and h==p+1 and p%450+1<450
  bef,now,target,left,side,host,held=(r[k]for k in ('actualSeedBefore','actualSeedAfter','actualDestinationBefore','actualDestinationAfterAtSource','actualSideBeforeAndAfter','actualBlockingPlantBeforeAndAfter','actualOccupiedBedSeedCell'))
  assert bef['species']==now['species']==held['species']=='Seed' and host['species']=='Plant' and shape(bef)==shape(now) and shape(target)==shape(left)
  assert side['species'] in ('Empty','Fungus') and target['species'] in ('Empty','Fungus')
  assert r['actualOccupiedBedSeedBirthStamp']>0 and r['actualRngUnchanged'] and r['actualIdentityAndHeatTransferred'] and r['actualOccupiedBedUnchanged']
  z=r['actualDestinationBedBefore'];assert r['actualProspectiveWetSeedSite']==0 and z['species'] in ('Soil','Organic')
  w,n=(z['rb'],z['ra'])if z['species']=='Soil' else (z['ra']&15,z['ra']>>4)
  assert w>0 and n>0 and r['actualDestinationBedHeat']>0 and 3<=r['actualSeedHeat']<=42
 assert len(ids)==ob['actualDistinctOccupiedBedMovedSeedIds']<=ob['actualDistinctOccupiedBedAttemptSeedIds']<=ob['actualOccupiedBedAttempts']<=ob['actualFullRejections']+ob['actualExistingGlobalCapRejections']
 counts=ob['actualProspectiveWetRouteCountsByExistingSeedSite'];unique=ob['actualDistinctProspectiveWetRouteIdsByExistingSeedSite']
 assert len(counts)==len(unique)==8 and counts[0]==len(rows) and all(0<=n<=c for n,c in zip(unique,counts))
 assert unique[0]==len(ids) and sum(counts)<=2*ob['actualOccupiedBedAttempts']
 first_rejected=ob['actualFirstRejectedPreviouslyOpenRoute'];assert (first_rejected is None)==(sum(counts[1:])==0)
 first=first_rejected['actualTick'] if first_rejected else None
 if first_rejected:
  assert first_rejected['actualExistingSeedSite'] in range(1,8) and first_rejected['actualSideAndTargetAlreadyPhysicallyOpen']
  # Strong pre-divergence match: the old real native world actually took
  # exactly the first route now denied, not a hypothetical alternate.
  keys=('actualTick','actualSeed','actualSource','actualDestination','actualDx')
  match=[r for r in oa['actualOccupiedBedSideDetourReceipts']if all(r[k]==first_rejected[k]for k in keys)]
  assert len(match)==1
 prefix=sum(d['tick']<(first if first is not None else b['days'][-1]['tick']+1)for d in a['days']);assert a['days'][:prefix]==b['days'][:prefix]
 if first is None:
  physical=lambda v:{k:d for k,d in v.items()if k not in ('r316','actualRootReserveSnapshotDays')}
  assert physical(a)==physical(b)
  extra={'actualProspectiveWetSeedSite','actualDestinationBedBefore','actualDestinationBedHeat'}
  assert oa['actualOccupiedBedSideDetourReceipts']==[{k:v for k,v in r.items()if k not in extra}for r in rows]
 direct={x[0]:x for x in b['newRealDirectSeeds']};children={x[1]:x for x in b['realGerminatedDirectChildren']};moved=sorted(ids&direct.keys())
 return {'case':a['case'],'replicate':a['arm'],'actualOld':old.metric(a),'actualNew':old.metric(b),'actualOldRepeatedLowBedFullAttemptsNotUnique':oa['actualPreviouslyFullHostAttempts'],'actualNewRepeatedLowBedFullAttemptsNotUnique':ob['actualPreviouslyFullHostAttempts'],'actualNewRealOccupiedBedAttempts':ob['actualOccupiedBedAttempts'],'actualNewDistinctOccupiedBedAttemptSeedIds':ob['actualDistinctOccupiedBedAttemptSeedIds'],'actualNewRealOccupiedBedMoves':len(rows),'actualNewDistinctOccupiedBedMovedIds':len(ids),'actualNewDirectMovedSeedOutcomes':[{'seed':i,'actualParent':direct[i][1],'actualChild':children.get(i)}for i in moved],
 'actualNewDirectMovedSeedCount':len(moved),'actualNewDirectMovedSeedGerminations':sum(i in children for i in moved),'actualNewDirectMovedSeedOwnAge7Root':sum(bool(children[i][4] and children[i][4][0])for i in moved if i in children),'actualNewDirectMovedSeedOwnAge7Edible':sum(bool(children[i][4] and children[i][4][1])for i in moved if i in children),'actualPriorSideMoves':len(oa['actualSeedSideDetourReceipts']),'actualNewOriginalSideMoves':len(ob['actualSeedSideDetourReceipts']),'actualEqualPhysicalDaysBeforeFirstPreviouslyTakenRouteDenied':prefix,'actualFirstPreviouslyTakenRouteDenied':first_rejected,'actualOldReallyTookFirstDeniedRoute':bool(first_rejected),'actualNewProspectiveWetRouteCountsByExistingSeedSite':counts,'actualNewDistinctProspectiveWetRouteIdsByExistingSeedSite':unique,'actualOldRealOccupiedBedMoves':len(oa['actualOccupiedBedSideDetourReceipts']),'actualWholeSeedMaterialParentAndPreviousClaimIntegrity':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);old.seal(A);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 elif sys.argv[1]=='root-summary':
  raw,out=map(Path,sys.argv[2:]);rows=[]
  for label in ('lake-s','grass-u'):
   for arm in ('replicate-a','replicate-b'):
    d=raw/('r326-field-'+label+'-'+arm);old.seal(d);v=read(d/'native.json');assert v['case']==label and v['arm']==arm;rows.append({'case':label,'replicate':arm,'actualSeparatePassiveRootMineralSnapshot':root_snapshot(v)})
  out.mkdir(parents=True,exist_ok=True);(out/'root-summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNewOnlyNoOldObserverOrRepeatedWorld':True,'actualIndependentDailyObserverNotEgressGate':True,'results':rows},indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:])
  assert sha(prior/'summary.json')=='2aca2ea15c4fabbe162e49c1a54b8fefe44d3973e702207196781a260250378a';hist=read(prior/'summary.json');assert hist['actualSource']==source[0] and hist['actualNativeBinarySHA']==binary and len(hist['results'])==4;rows=[];sig=None
  for label in ('lake-s','grass-u'):
   for arm in ('replicate-a','replicate-b'):
    d=raw/('r326-field-'+label+'-'+arm);old.seal(d);v=read(d/'comparison.json');assert v['case']==label and v['replicate']==arm and v['actualWholeSeedMaterialParentAndPreviousClaimIntegrity']
    assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    h=(d/'binary.sha256').read_text().strip();sig=h if sig is None else sig;assert h==sig
    p=next(x for x in hist['results']if x['case']==label and x['replicate']==arm);assert p['actualNew']==v['actualOld'];rows.append(v)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':sig,'actualNewOrdinaryWorlds':4,'actualOldFourReusedNotRerun':True,'exactPriorRun':51832243905,'actualMaterialLineagePaidAndOldClaimIntact':True,'noProductOrPublish':True,'results':rows},indent=2,sort_keys=True)+'\n')
