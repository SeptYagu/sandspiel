"""Actual later-young low energy route versus immutable R333, only the genuinely affected lake A."""
from pathlib import Path
import os,json,hashlib,sys,importlib.util,collections
read=lambda p:json.loads(p.read_bytes());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
source=['010aef9d5f6c965f80e73c68ca90cdedeb602d82','e614268410156524599eac1d78f204b9e817d289','1ee5e966ff4c34e70884cc944ecb43ce88589757']
binary='3597141a3756ff816db0f8c38b19db7fb14d4ecfcf87a9dbacf1c0e84d119d5d'
P=Path(__file__).resolve().parent
spec=importlib.util.spec_from_file_location('ordinary',P.parent/'whole-seed-pocket-r316'/'review.py');old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
spec=importlib.util.spec_from_file_location('reserve_snapshot',P.parent/'seed-wet-destination-r326'/'review.py');prior=importlib.util.module_from_spec(spec);spec.loader.exec_module(prior)
def face3(i):return [j for j in (i+1 if i%450+1<450 else -1,i-450,i+450)if 0<=j<450**2]
def pair(A,B):
 a,b=read(A/'native.json'),read(B/'native.json');oa=old.check_observer(a,False);ob=old.check_observer(b,False)
 assert a['case']==b['case']and a['arm']==b['arm']and not a['untreated']and not b['untreated']
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes();assert (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binary and (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 for k in ('opening','budget','identicalBrushPlacementSHA'):assert a[k]==b[k]
 assert [x[:2]for x in a['initialSeeds']]==[x[:2]for x in b['initialSeeds']]and a['days'][0]==b['days'][0]
 assert oa['actualOccupiedBedWetDestinationOnlyEnabled']and ob['actualOccupiedBedWetDestinationOnlyEnabled'] and oa['actualFullBedDetourEnabled']and ob['actualFullBedDetourEnabled']
 # New root supply may change future geometry; any actual wet egress must
 # satisfy the unchanged already paid physical seed constraints.
 for r in ob['actualOccupiedBedSideDetourReceipts']:
  p,q,d,h,dx=(r[k]for k in ('actualSource','actualSide','actualDestination','actualBlocker','actualDx'));assert dx in(-1,1)and q==p+450*dx and d==q+1 and h==p+1
  assert len({r[k]for k in ('actualSeed','actualBlockingPlant','actualOccupiedBedSeed')})==3
  bef,now=r['actualSeedBefore'],r['actualSeedAfter'];assert (bef['species'],bef['ra'],bef['rb'])==(now['species'],now['ra'],now['rb'])and bef['species']=='Seed'
  assert r['actualRngUnchanged']and r['actualIdentityAndHeatTransferred']and r['actualOccupiedBedUnchanged']and r['actualProspectiveWetSeedSite']==0
  z=r['actualDestinationBedBefore'];assert z['species']in('Soil','Organic');w,n=(z['rb'],z['ra'])if z['species']=='Soil'else(z['ra']&15,z['ra']>>4);assert w>0 and n>0 and r['actualDestinationBedHeat']>0
 receipts=b['actualSecondaryRootMineralReceipts'];last=-1;owners=set();donors=set();known={r[0]:('original',r[2],r[3])for r in b['originalParents']};known.update({r[0]:('direct-child',r[2],r[3])for r in b['realGerminatedDirectChildren']});counts=collections.Counter()
 for r in receipts:
  t=r['actualTick'];assert t>=last and b['days'][0]['tick']<=t<=b['days'][-1]['tick'];last=t;i,j,k=r['root'],r['immediateSoil'],r['secondarySoil'];assert j in face3(i)and k in face3(j)and len({i,j,k})==3
  x,y,c,d,e=r['rootBefore'],r['rootAfter'],r['immediateBeforeAfter'],r['secondaryBefore'],r['secondaryAfter'];assert x['species']==y['species']=='Plant'and c['species']==d['species']==e['species']=='Soil'
  assert x['rb']&15>0 and x['rb']>>4==0 and y['rb']>>4==1 and x['rb']&15==y['rb']&15 and (x['ra'],x['clock'])==(y['ra'],y['clock'])
  assert c['ra']==0 and c['rb']>0 and r['immediateHeat']>0 and d['ra']>=2 and d['rb']>0 and r['secondaryHeat']>0 and d['ra']==e['ra']+1 and e['ra']>=1 and (d['rb'],d['clock'])==(e['rb'],e['clock'])
  assert [r['actualTransferredMineral'],r['actualTransferredWater'],r['actualTransferredEnergy']]==[1,0,0]and r['actualRandomStateUnchanged']and r['actualRootBirthStamp']>0
  assert ((t//1200+1+65535-r['actualRootBirthStamp'])%65535)>=1
  owner=r['actualRootOwner'];assert owner>=0;owners.add(owner);donors.add(k)
  if owner in known:
   kind,birth,finish=known[owner];assert birth<=t and (finish is None or t<=finish[0]);assert r['actualRootBirthStamp']==birth//1200+1;counts[kind]+=1
  else:counts['other-actual-root-owner-not-classified']+=1
 assert sum(counts.values())==len(receipts)
 skip=b['actualYoungSecondaryRootRefusals'];first_skip=skip['actualFirstPreviouslyEligibleYoungRouteRefused'];assert (first_skip is None)==(skip['actualRepeatedYoungEligibleRouteRefusalsNotTransfers']==0);assert 0<=skip['actualDistinctYoungRootOwnersRefused']<=skip['actualRepeatedYoungEligibleRouteRefusalsNotTransfers']
 first_high=skip['actualFirstHighEnergyLaterRefusal'];assert (first_high is None)==(skip['actualHighEnergyLaterRepeatedRefusals']==0)
 assert 0<=skip['actualHighEnergyLaterDistinctOwners']<=skip['actualHighEnergyLaterRepeatedRefusals']<=skip['actualRepeatedYoungEligibleRouteRefusalsNotTransfers']
 new_later_young=[r for r in receipts if 1<=((r['actualTick']//1200+1+65535-r['actualRootBirthStamp'])%65535)<4]
 assert all(r['rootBefore']['ra']<77 for r in new_later_young)
 first_new=first_high['actualTick']if first_high else None
 if first_high:
  assert 1<=first_high['actualAgePhase']<4 and first_high['actualExistingSeedEnergyThreshold']==77 and first_high['rootBefore']['ra']>=77
  keys=('actualTick','actualRootOwner','root','rootBefore','immediateSoil','immediateBeforeAfter','immediateHeat','secondarySoil','secondaryBefore','secondaryHeat','actualRootBirthStamp')
  assert len([r for r in a['actualSecondaryRootMineralReceipts']if all(r[k]==first_high[k]for k in keys)])==1
 prefix=sum(d['tick']<(first_new if first_new is not None else b['days'][-1]['tick']+1)for d in a['days'])
 assert a['days'][:prefix]==b['days'][:prefix] and a['actualRootReserveSnapshotDays'][:prefix]==b['actualRootReserveSnapshotDays'][:prefix]
 if first_new is not None:
  assert [r for r in a['actualSecondaryRootMineralReceipts']if r['actualTick']<first_new]==[r for r in receipts if r['actualTick']<first_new]
 else:
  norm=dict(b);norm['actualYoungSecondaryRootRefusals']={k:v for k,v in skip.items()if k not in ('actualHighEnergyLaterRepeatedRefusals','actualHighEnergyLaterDistinctOwners','actualFirstHighEnergyLaterRefusal')};assert a==norm
 ra,rb=prior.root_snapshot(a),prior.root_snapshot(b)
 return {'case':a['case'],'replicate':a['arm'],'actualOld':old.metric(a),'actualNew':old.metric(b),'actualOldPaidSecondaryRootTransfers':len(a['actualSecondaryRootMineralReceipts']),'actualPaidSecondaryRootTransfers':len(receipts),'actualDistinctRealRootOwners':len(owners),'actualDistinctSecondarySoilPositions':len(donors),'actualPaidTransferByKnownRootGenerationNotAll':dict(counts),'actualFirstNewYoungRouteRefused':first_skip,'actualNewLaterYoungPaidCount':len(new_later_young),'actualNewLaterYoungDistinctOwners':len({r['actualRootOwner']for r in new_later_young}),'actualFirstNewLaterYoungPaid':new_later_young[0]if new_later_young else None,'actualRepeatedYoungRouteRefusalsNotTransfers':skip['actualRepeatedYoungEligibleRouteRefusalsNotTransfers'],'actualDistinctYoungOwnersRefused':skip['actualDistinctYoungRootOwnersRefused'],'actualEqualPhysicalAndPassiveDaysBeforeFirstHighEnergyLaterRefusal':prefix,'actualNoHighLaterChangeEntireActualRawEqual':not bool(first_high),'actualHighEnergyLaterRepeatedRefusals':skip['actualHighEnergyLaterRepeatedRefusals'],'actualHighEnergyLaterDistinctOwners':skip['actualHighEnergyLaterDistinctOwners'],'actualFirstHighEnergyLaterRefusal':first_high,'actualFirstPaidTransfer':receipts[0]if receipts else None,'actualRealRootIdentityMaterialAndRngPreserved':True,'actualOldPassiveRootSnapshotTotals':ra['actualDailyReadOnlySnapshotCountsNotEvents'],'actualNewPassiveRootSnapshotTotals':rb['actualDailyReadOnlySnapshotCountsNotEvents']}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);old.seal(A);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')


 else:
  assert sys.argv[1]=='summary';raw,prev,out=map(Path,sys.argv[2:])
  assert sha(prev/'summary.json')=='690ad92362ecf6d5f45d875a0cee59611ae72574be00c858592e26c882cdadef'
  h=read(prev/'summary.json');assert h['actualSource']==source[0]and h['actualNativeBinarySHA']==binary and len(h['results'])==2
  d=raw/'r336-field-lake-s-replicate-a';old.seal(d);v=read(d/'comparison.json');assert v['case']=='lake-s'and v['replicate']=='replicate-a'and v['actualRealRootIdentityMaterialAndRngPreserved'];assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
  q=next(x for x in h['results']if x['replicate']=='replicate-a');assert q['actualNew']==v['actualOld']
  v['actualPriorWholeYoungGuard']=q['actualOld'];v['actualPriorBroadRootBaseline']=q['actualPriorBroadRootBaseline'];v['actualPriorNoSecondaryRootBaseline']=q['actualPriorNoSecondaryRootBaseline']
  b=next(x for x in h['results']if x['replicate']=='replicate-b');assert b['actualNoNewLaterYoungRouteEntireRawEqual'] and b['actualNewLaterYoungPaidCount']==0 and b['actualOld']==b['actualNew']
  grass=h['actualOriginalNoNewWorldsForTwoGrassWithZeroPriorYoungRoutes'];assert len(grass)==2 and all(x['actualNoSkippedRouteEntirePhysicalAndPaidReceiptEqual']for x in grass)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':(d/'binary.sha256').read_text().strip(),'actualOnlyAffectedLakeAWorld':v,'actualOtherLakeAndTwoGrassHistoricalNoNewPathNotFreshRun':[b,*grass],'actualRealMaterialIdentity':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
