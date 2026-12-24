"""New actual native shallow-support worlds; three exact archived comparators per fixed geometry."""
from pathlib import Path
from hashlib import sha256
import os,sys,json
from audit import audit
dg=lambda p:sha256(p.read_bytes()).hexdigest()
read=lambda p:json.loads(p.read_bytes())
locks=read(Path(__file__).with_name('historical-lock.json'))
def seal(p):
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in d and not Path(n).is_absolute() and '..'not in Path(n).parts and dg(p/n)==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'};return d
def normalize(v,key,mode):
 if not key.startswith('external-'):return v
 f=dict(v['r292']);vv=dict(v);vv['r292']=f
 assert f['mode']=={'old':'old','broad':'broad','last':'last-mineral'}[mode]
 if mode!='last':assert f.pop('realBroadReadyButLastMineralRejectedVisits')==0 and f.pop('firstActualRejectedBroadEligible')==[]
 f['mode']='old'if mode=='old'else 'active';return vv
def check_candidate(v,o):
 r=audit(v,'active',o)
 assert 'actualUnsupportedLastWaterVisits'in r and 'actualPaidLastWaterWithShallowSupport'in r
 return r
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];sig=None
 for k in locks:
  p=A/('r292e-field-'+k);seal(p);x=read(p/'result.json');assert (x['source'],x['key'])==(os.environ['GITHUB_SHA'],k)
  sig=(p/'binary.sha256').read_bytes() if sig is None else sig;assert sig==(p/'binary.sha256').read_bytes()
  assert x['candidate']==check_candidate(read(p/'native.json'),None);rows.append(x)
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'oneActualNativeBinary':sig.decode().strip(),'actualNewWorlds':len(rows),'archivedComparatorWorlds':3*len(rows),'noNewHistoricalWorlds':True,'trueResourcesAndNormalAge':True,'noDeployment':True,'cases':rows},indent=2,sort_keys=True)+'\n')
 sys.exit()
A,C,L,B=map(Path,sys.argv[2:]);worlds={};out={};paths={'old':A,'broad':C,'last':L}
for mode,p in paths.items():
 seal(p);r=locks[key][mode]
 for n,k in ((r['nativeFile'],'nativeSHA'),('source','sourceSHA'),('opening.json','openingSHA')):assert dg(p/n)==r[k]
 assert (p/'source').read_text().splitlines()[0]==r['source'];assert (p/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 if r['geometrySHA']:assert dg(p/'geometry-screen.json')==dg(B/'geometry-screen.json')==r['geometrySHA']
 worlds[mode]=normalize(read(p/r['nativeFile']),key,mode)
old=worlds['old'];out['old']=audit(old,'old' if key.startswith('external-')else 'historical')
for m in ('broad','last'):out[m]=audit(worlds[m],'active',old)
v=read(B/'native.json');prior=worlds['last'];r=check_candidate(v,old)
assert all(v[k]==prior[k] for k in ('case','arm','budget','opening','identicalBrushPlacementSHA'))
unsupported=v['r292']['firstUnsupportedLastWater'];t=min((q[0]for q in unsupported),default=v['days'][-1]['tick']+1)
prefix=sum(q['tick']<t for q in prior['days']);prefix_equal=prior['days'][:prefix]==v['days'][:prefix]
x=dict(v);y=dict(prior);x.pop('r292');y.pop('r292');exact=x==y
if not unsupported:assert v['r292']['unsupportedLastWaterVisits']==0 and exact
result={'source':os.environ['GITHUB_SHA'],'key':key,'oldArchived':out['old'],'previousBroad':out['broad'],'previousNarrow':out['last'],'candidate':r,'exactBeforeActualUnsupportedFirstVisitDays':prefix,'rawCompleteDaysBeforeFirstUnsupportedEqual':prefix_equal,'wholeRawAfterRemovingObserversEqual':exact,'firstActualUnsupported':min(unsupported,key=lambda q:q[0],default=None),'actualNewOrdinaryWorld':True,'sameArchivedOpeningSHA':dg(B/'opening.json'),'noDeployment':True}
(B/'result.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
