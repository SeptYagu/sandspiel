from pathlib import Path
from hashlib import sha256
import os,sys,json
from audit import audit
case,old,new=sys.argv[1:];A=Path(old);B=Path(new)
dg=lambda p:sha256(p.read_bytes()).hexdigest();read=lambda p:json.loads(p.read_bytes())
def seal(p):
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in d and not Path(n).is_absolute() and '..'not in Path(n).parts and dg(p/n)==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 return d
cases=['grass-u-default','grass-u-holdout','lake-s-default','lake-s-holdout']
if case=='summary':
 r=[]
 for c in cases:
  d=A/('r292-'+c);seal(d);x=read(d/'result.json');assert x['source']==os.environ['GITHUB_SHA'] and x['case']==c;r.append(x)
 assert sum(v['actualHistoricalCalibration']for v in r)==1
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'actualNativeWorlds':4,'actualHistoricalCalibration':True,'realMealEventCountsNotEnergy':True,'actualProductRuleActiveInIsolatedBranch':True,'noDeployment':True,'cases':r},indent=2,sort_keys=True)+'\n');sys.exit()
assert case in cases;seal(A);locks=read(Path(__file__).with_name('historical-lock.json'));L=locks[case]
for f,k in [('base.json','baseSHA'),('opening.json','openingSHA'),('source','sourceSHA')]:assert dg(A/f)==L[k]
assert (A/'source').read_text().splitlines()[0]=='7967a4609604d0c0a9b698bb1341eff3a0eb774c'
o=read(A/'base.json');assert o['r239']['mode']=='base' and not o['r239']['packets']
r0=audit(o);v=read(B/'active.json');r=audit(v,'active',o)
assert (B/'opening.json').read_bytes()==(A/'opening.json').read_bytes()
calibration=case=='grass-u-holdout'
if calibration:
 c=read(B/'old.json');cal=audit(c,'old',o);assert c.pop('r292')['mode']=='old';x=dict(o);x.pop('r239');assert c==x
else:assert not (B/'old.json').exists();cal=None
(B/'result.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'case':case,'actualHistoricalCalibration':calibration,'oldArchived':r0,'oldCurrentCalibration':cal,'candidate':r,'actualProductRuleActiveInIsolatedBranch':True,'noDeployment':True},indent=2,sort_keys=True)+'\n')
