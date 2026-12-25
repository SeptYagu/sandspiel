"""Actual one-pocket existing side path plus new occupied low-bed egress, strict old baseline reuse."""
from pathlib import Path
import hashlib,json,os,sys,importlib.util
read=lambda p:json.loads(p.read_bytes());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=['46db9c6c6685deaecedd390e95121940971b0a9d','e614268410156524599eac1d78f204b9e817d289','1ee5e966ff4c34e70884cc944ecb43ce88589757']
binary='178f330e621aa7c6cf451be081ef680cabdf397288020d27e5a1c98277354ef6'
p=Path(__file__).resolve().parent.parent/'whole-seed-pocket-r316'/'review.py'
spec=importlib.util.spec_from_file_location('ordinary',p);old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
def pair(A,B):
 a,b=read(A/'native.json'),read(B/'native.json');oa=old.check_observer(a,False);ob=old.check_observer(b,False)
 assert a['case']==b['case'] and a['arm']==b['arm'] and not a['untreated'] and not b['untreated']
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 assert (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binary
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 for k in ('opening','budget','identicalBrushPlacementSHA'):assert a[k]==b[k]
 assert [x[:2]for x in a['initialSeeds']]==[x[:2]for x in b['initialSeeds']] and a['days'][0]==b['days'][0]
 assert oa['actualSideDetourEnabled'] and ob['actualSideDetourEnabled'] and ob['actualFullBedDetourEnabled']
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
 assert len(ids)==ob['actualDistinctOccupiedBedMovedSeedIds']<=ob['actualDistinctOccupiedBedAttemptSeedIds']<=ob['actualOccupiedBedAttempts']<=ob['actualFullRejections']+ob['actualExistingGlobalCapRejections']
 first=rows[0]['actualTick'] if rows else None;prefix=sum(d['tick']<(first if first is not None else b['days'][-1]['tick']+1)for d in a['days']);assert a['days'][:prefix]==b['days'][:prefix]
 if first is None:
  physical=lambda v:{k:d for k,d in v.items()if k!='r316'}
  assert physical(a)==physical(b)
 direct={x[0]:x for x in b['newRealDirectSeeds']};children={x[1]:x for x in b['realGerminatedDirectChildren']};moved=sorted(ids&direct.keys())
 return {'case':a['case'],'replicate':a['arm'],'actualOld':old.metric(a),'actualNew':old.metric(b),'actualOldRepeatedLowBedFullAttemptsNotUnique':oa['actualPreviouslyFullHostAttempts'],'actualNewRepeatedLowBedFullAttemptsNotUnique':ob['actualPreviouslyFullHostAttempts'],'actualNewRealOccupiedBedAttempts':ob['actualOccupiedBedAttempts'],'actualNewDistinctOccupiedBedAttemptSeedIds':ob['actualDistinctOccupiedBedAttemptSeedIds'],'actualNewRealOccupiedBedMoves':len(rows),'actualNewDistinctOccupiedBedMovedIds':len(ids),'actualNewDirectMovedSeedOutcomes':[{'seed':i,'actualParent':direct[i][1],'actualChild':children.get(i)}for i in moved],
 'actualNewDirectMovedSeedCount':len(moved),'actualNewDirectMovedSeedGerminations':sum(i in children for i in moved),'actualNewDirectMovedSeedOwnAge7Root':sum(bool(children[i][4] and children[i][4][0])for i in moved if i in children),'actualNewDirectMovedSeedOwnAge7Edible':sum(bool(children[i][4] and children[i][4][1])for i in moved if i in children),'actualPriorSideMoves':len(oa['actualSeedSideDetourReceipts']),'actualNewOriginalSideMoves':len(ob['actualSeedSideDetourReceipts']),'actualEqualPhysicalDaysBeforeFirstNewMotion':prefix,'actualFirstNewMotionTick':first,'actualWholeSeedMaterialParentAndPreviousClaimIntegrity':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);old.seal(A);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:])
  assert sha(prior/'summary.json')=='7a9c668e58c0b7f03445984fc96494f583be1b0292af1c627ccf9b0d0a718d52';hist=read(prior/'summary.json');assert hist['exactCandidateSource']==source[0] and hist['actualNativeBinarySHA']==binary and len(hist['results'])==4;rows=[];sig=None
  for label in ('lake-s','grass-u'):
   for arm in ('replicate-a','replicate-b'):
    d=raw/('r323b-field-'+label+'-'+arm);old.seal(d);v=read(d/'comparison.json');assert v['case']==label and v['replicate']==arm and v['actualWholeSeedMaterialParentAndPreviousClaimIntegrity']
    assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    h=(d/'binary.sha256').read_text().strip();sig=h if sig is None else sig;assert h==sig
    p=next(x for x in hist['results']if x['case']==label and x['replicate']==arm);assert p['onePlusEffectiveSideRelease']==v['actualOld'];rows.append(v)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':sig,'actualNewOrdinaryWorlds':4,'actualOldFourReusedNotRerun':True,'exactPriorRun':51818804923,'actualMaterialLineagePaidAndOldClaimIntact':True,'noProductOrPublish':True,'results':rows},indent=2,sort_keys=True)+'\n')
