"""Actual one-pocket effective side-release fields versus exact R316b one-pocket fields, R319 context."""
from pathlib import Path
import importlib.util,hashlib,json,os,sys
read=lambda p:json.loads(p.read_bytes());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
prior_source=['b03cd193792a561db0993b77c28a6aea4dc3b314','e614268410156524599eac1d78f204b9e817d289','1ee5e966ff4c34e70884cc944ecb43ce88589757']
prior_bin='b197e4a033437044ba537c2e05083d8e540e15ca538a608d174b77fc97fd028c'
path=Path(__file__).resolve().parent.parent/'whole-seed-pocket-r316'/'review.py'
spec=importlib.util.spec_from_file_location('actual_older_pair',path);old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)

def pair(A,B):
 a,b=read(A/'native.json'),read(B/'native.json');oa=old.check_observer(a,False);ob=old.check_observer(b,False)
 assert a['case']==b['case'] and a['arm']==b['arm'];assert a['untreated'] and not b['untreated']
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 assert (A/'source').read_text().splitlines()==prior_source and (A/'binary.sha256').read_text().strip()==prior_bin
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*prior_source[1:]]
 for tag in ('opening','budget','identicalBrushPlacementSHA'):assert a[tag]==b[tag]
 assert [x[:2]for x in a['initialSeeds']]==[x[:2]for x in b['initialSeeds']] and a['days'][0]==b['days'][0]
 rows=ob['actualSeedSideDetourReceipts'];assert ob['actualSideDetourEnabled'] and len(rows)<=ob['actualSeedCollisionWithOpenCoarseSide']
 ids=set();last=-1;n=b['opening']['n'];assert n==450
 shape=lambda c:(c['species'],c['ra'],c['rb'])
 for r in rows:
  t=r['actualTick'];assert last<=t;last=t;assert b['days'][0]['tick']<=t<=b['days'][-1]['tick']
  id=r['actualSeed'];blocker=r['actualBlockingSeed'];other=r['actualDestinationOriginalIdentity'];assert id!=blocker;ids.add(id)
  src,side,dst,block,dx=(r[k]for k in ('actualSource','actualSide','actualDestination','actualBlocker','actualDx'))
  assert dx in (-1,1) and all(0<=q<n*n for q in (src,side,dst,block));assert src%n+1<n and side%n==src%n
  assert side==src+dx*n and dst==side+1 and block==src+1
  bef,now,target,left,open_side,obstacle=(r[k]for k in ('actualSeedBefore','actualSeedAfter','actualDestinationBefore','actualDestinationAfterAtSource','actualSideBeforeAndAfter','actualBlockingSeedBeforeAndAfter'))
  assert bef['species']==now['species']==obstacle['species']=='Seed'
  assert shape(bef)==shape(now);assert shape(target)==shape(left)
  assert open_side['species'] in ('Empty','Fungus') and target['species'] in ('Empty','Fungus')
  assert (other is None)==(target['species']=='Empty');assert other not in (id,blocker)
  assert r['actualRngUnchanged'] and r['actualIdentityAndHeatTransferred']
 assert len(ids)==ob['actualDistinctSideDetourSeedIds']<=ob['distinctActualSeedCollisionIds']
 first=rows[0]['actualTick']if rows else b['days'][-1]['tick']+1
 # A current-tick snapshot may occur on a boundary before or after the physical
 # move depending on the engine; comparison strictly before is independent of that.
 prefix=sum(d['tick']<first for d in a['days']);assert a['days'][:prefix]==b['days'][:prefix]
 if not rows:
  phys=lambda v:{k:x for k,x in v.items()if k not in ('r316','untreated')}
  assert phys(a)==phys(b)
 direct={x[0]:x for x in b['newRealDirectSeeds']};children={x[1]:x for x in b['realGerminatedDirectChildren']};direct_detoured=sorted(ids&set(direct))
 values=[{'actualSeed':id,'actualParent':direct[id][1],'actualBirth':direct[id][2],'actualFinish':direct[id][3],'actualTrueDirectChild':children.get(id)}for id in direct_detoured]
 a1,b1=old.metric(a),old.metric(b)
 return {'case':b['case'],'replicate':b['arm'],'exactPhysicalDayPrefixBeforeFirstActualDetour':prefix,'actualFirstDetourTick':first if rows else None,
  'actualSideMotionEvents':len(rows),'actualDistinctSideMovedSeeds':len(ids),'actualDirectSeedIdsThatMoved':len(direct_detoured),
  'actualDirectMovedSeedGerminations':sum(id in children for id in direct_detoured),'actualDirectMovedSeedRootedAtOwnAge7':sum(bool(children[id][4] and children[id][4][0])for id in direct_detoured if id in children),
  'actualDirectMovedSeedEdibleAtOwnAge7':sum(bool(children[id][4] and children[id][4][1])for id in direct_detoured if id in children),
  'actualDirectMovedTrueSeedOutcomes':values,'priorOne':a1,'onePlusEffectiveSideRelease':b1,
  'priorOnePhysical':{k:v for k,v in oa.items()if k not in ('actualAdmissions','actualFinishes')},
  'newPhysical':{k:v for k,v in ob.items()if k not in ('actualAdmissions','actualFinishes','actualSeedSideDetourReceipts')},
  'actualMaterialLineageAndSourceVerified':True}

if __name__=='__main__':
 if sys.argv[1]=='pair':
  a,b=map(Path,sys.argv[2:]);old.seal(a);v=pair(a,b);(b/'comparison.json').write_text(json.dumps(v,indent=2,sort_keys=True)+'\n')
 elif sys.argv[1]=='summary':
  raw,previous,earlier_side,out=map(Path,sys.argv[2:]);assert sha(previous/'summary.json')=='37ebdc60381752dd7e9fad61e4488e194bf68e3b4c5d2501e7ba61ae1d229253';hist=read(previous/'summary.json')
  assert hist['source']==prior_source and hist['actualNativeBinarySHA']==prior_bin and len(hist['results'])==4
  assert sha(earlier_side/'summary.json')=='d67c81180cc4f8be3e3e1915475706c6901d9cee985c2bda1c967e46b81587d0';side=read(earlier_side/'summary.json');assert side['exactCandidateSource']=='4ab1350639cbaf1c248bbcdce015703f848fae37' and side['actualNewIndependentCandidateWorlds']==4
  rows=[];native=None
  for label in ('lake-s','grass-u'):
   for arm in ('replicate-a','replicate-b'):
    d=raw/('r320-field-'+label+'-'+arm);old.seal(d);v=read(d/'comparison.json');assert v['case']==label and v['replicate']==arm and v['actualMaterialLineageAndSourceVerified']
    assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*prior_source[1:]];sig=(d/'binary.sha256').read_text().strip();native=sig if native is None else native;assert sig==native
    q=next(q for q in hist['results']if q['case']==label and q['replicate']==arm);assert q['control']==v['priorOne']
    x=next(x for x in side['results']if x['case']==label and x['replicate']==arm);assert x['priorOne']==q['control'] and x['priorFour']==q['candidate']
    v['priorFour']=q['candidate'];v['priorFourPlusEffectiveSideRelease']=x['fourPlusEffectiveSideRelease'];rows.append(v)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualNewIndependentCandidateWorlds':4,'actualPriorEightWorldsReusedNotRerun':True,'actualPriorR319FourWorldsReusedNotRerun':True,'exactOriginalPriorRun':51813284456,'exactCandidateSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':native,'actualTrueMaterialAndLineage':True,'noDefaultOrPublicationChange':True,'results':rows},indent=2,sort_keys=True)+'\n')
 else:raise SystemExit(2)
