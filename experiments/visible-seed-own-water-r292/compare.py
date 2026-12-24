from pathlib import Path
from hashlib import sha256
import os,sys,json
from audit import audit
case=sys.argv[1];dg=lambda p:sha256(p.read_bytes()).hexdigest();read=lambda p:json.loads(p.read_bytes())
def seal(p):
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in d and not Path(n).is_absolute() and '..'not in Path(n).parts and dg(p/n)==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 return d
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout']
if case=='summary':
 A,B=map(Path,sys.argv[2:]);r=[]
 for c in cases:
  d=A/('r292-'+c);seal(d);x=read(d/'result.json');assert x['source']==os.environ['GITHUB_SHA'] and x['case']==c;r.append(x)
 assert sum(v['previousActualHistoricalCalibrationReused']for v in r)==1
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'previousBroadSource':'cb58f6ebb70af8bca56cf271a7923e577049cea2','actualNewNativeWorlds':4,'previousActualHistoricalCalibrationReused':True,'noNewCalibrationWorld':True,'realMealEventCountsNotEnergy':True,'actualProductRuleActiveInIsolatedBranch':True,'noDeployment':True,'cases':r},indent=2,sort_keys=True)+'\n');sys.exit()
A,C,B=map(Path,sys.argv[2:]);assert case in cases;seal(A);seal(C);locks=read(Path(__file__).with_name('historical-lock.json'));L=locks[case]
for f,k in [('base.json','baseSHA'),('opening.json','openingSHA'),('source','sourceSHA')]:assert dg(A/f)==L[k]
for f,k in [('active.json','broadActiveSHA'),('opening.json','broadOpeningSHA'),('source','broadSourceSHA'),('result.json','broadResultSHA')]:assert dg(C/f)==L[k]
assert (A/'source').read_text().splitlines()[0]=='7967a4609604d0c0a9b698bb1341eff3a0eb774c'
assert (C/'source').read_text().splitlines()==['cb58f6ebb70af8bca56cf271a7923e577049cea2','4f24cbec46af9ea18c52b8e720d1f0852f692b21']
o=read(A/'base.json');assert o['r239']['mode']=='base' and not o['r239']['packets'];r0=audit(o)
broad=read(C/'active.json');rb=audit(broad,'active',o);old_result=read(C/'result.json');assert old_result['source']=='cb58f6ebb70af8bca56cf271a7923e577049cea2' and old_result['oldArchived']==r0 and old_result['candidate']==rb
v=read(B/'active.json');r=audit(v,'active',o)
assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()==(C/'opening.json').read_bytes()
calibration=case=='grass-u-holdout'
if calibration:
 c=read(C/'old.json');assert dg(C/'old.json')==L['broadExactHistoricalCalibrationSHA'];cal=audit(c,'old',o);assert old_result['actualHistoricalCalibration'] is True and old_result['oldCurrentCalibration']==cal
 assert c.pop('r292')['mode']=='old';x=dict(o);x.pop('r239');assert c==x
else:assert old_result['actualHistoricalCalibration'] is False and old_result['oldCurrentCalibration']is None
assert not (B/'old.json').exists()
assert 'realBroadReadyButLastMineralRejectedVisits'in v['r292'] and all(x[7]==1 for x in v['r292']['firstActualEligible'])and all(x[7]==1 for x in v['r292']['paid'])
# First actual exclusion may suppress an earlier genuine RNG draw, not only a committed pay.
# Compare exact complete native days before the first observed exclusion in either arm.
reject=v['r292']['firstActualRejectedBroadEligible'];prior_cut=min((x[0]for x in reject),default=v['days'][-1]['tick']+1)
# In the broad original field only first visits/payment rows are recorded: a later
# unrecorded eligible draw can differ. Do not claim exact trajectories before a
# broad unobserved draw. Report actual equality and differences, not assume them.
before_count=sum(q['tick']<prior_cut for q in broad['days']);before_equal=v['days'][:before_count]==broad['days'][:before_count]
x=dict(v);y=dict(broad);x.pop('r292');y.pop('r292');exact=x==y
out={'source':os.environ['GITHUB_SHA'],'case':case,'oldArchived':r0,'previousBroad':rb,'candidate':r,'previousActualHistoricalCalibrationReused':calibration,'noNewCalibrationWorld':True,'exactBeforeActualNarrowExclusionDays':before_count,'rawDaysBeforeActualNarrowExclusionEqual':before_equal,'wholeRawAfterRemovingObserversEqual':exact,'actualProductRuleActiveInIsolatedBranch':True,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
