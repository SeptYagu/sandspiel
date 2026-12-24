from pathlib import Path
from hashlib import sha256
import os,sys,json
from audit import audit
scope,old,new=sys.argv[1:];A=Path(old);B=Path(new)
dg=lambda p:sha256(p.read_bytes()).hexdigest();read=lambda p:json.loads(p.read_bytes())
def seal(p):
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in d and not Path(n).is_absolute() and '..'not in Path(n).parts and dg(p/n)==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 return d
locks=read(Path(__file__).with_name('historical-lock.json'))
def oldcheck(p,s):
 seal(p);L=locks[s];assert all(dg(p/f)==h for f,h in L['files'].items());assert (p/'source').read_text().splitlines()[0]==L['head']

def excluded(v):return [q for q in v['r286']['paid'] if q[9]>1 and q[6]>2]
def same(actual,prior):
 a=dict(actual);p=dict(prior);m=a.pop('r286');o=p.pop('r286');assert m['mode']=='last-or-two' and o['mode']=='preserve';return a==p and m['paid']==o['paid']

def report_pair(broad,new,ref):
 assert broad['r286']['mode']=='preserve' and new['r286']['mode']=='last-or-two'
 rb=audit(broad,ref);rn=audit(new,ref);denied=excluded(broad);assert not excluded(new)
 return {'broad':rb,'narrow':rn,'actualBroadExcludedEvents':denied,'broadNarrowClockStateEqualAfterModeOnly':same(new,broad),'delta':{k:[rb[k],rn[k]]for k in ('direct','germs','rooted7','edible7','endG1','lifetimeTicks','preservedWater')}}
if scope=='summary':
 records=[]
 for k in ('affected','calibration','external'):
  p=A/('r286b-'+k);seal(p);v=read(p/'result.json');assert v['source']==os.environ['GITHUB_SHA'] and v['scope']==k;records.append(v)
 reused=[]
 for k in ('lake-default','lake-holdout'):
  p=A/('old-'+k);oldcheck(p,k);v=read(p/'preserve.json');assert not excluded(v);h=read(p/'result.json');metrics=audit(v);assert metrics==h['candidate'];reused.append({'scope':k,'originalActualSource':locks[k]['head'],'originalActualRun':51663179877,'newNativeRun':False,'actualPreservations':len(v['r286']['paid']),'actualExcludedEvents':0,'preservedOriginalActualMetrics':metrics})
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'newActualNativeWorlds':4,'reusedActualOldWorlds':2,'twoExternalActualPairWorlds':True,'pairedStrongOldCalibration':True,'noDeployment':True,'records':records,'reused':reused},indent=2,sort_keys=True)+'\n');sys.exit()
assert scope in ('affected','calibration','external');oldcheck(A,scope);assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes();new=read(B/'last-or-two.json')
if scope=='external':
 assert (A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes();c=read(A/'crowd.json');b=read(B/'preserve.json');r=report_pair(b,new,c);r['oldExternalCrowdActualContext']=audit(c)
 if not r['actualBroadExcludedEvents']:assert r['broadNarrowClockStateEqualAfterModeOnly']
else:
 b=read(A/'preserve.json');r=report_pair(b,new,b);assert r['broad']==read(A/'result.json')['candidate'];r['oldR286ActualStrongComparators']={'normal':read(A/'result.json')['originalNormal'],'stuck':read(A/'result.json')['originalStuck']}
 if scope=='calibration':assert not r['actualBroadExcludedEvents'] and r['broadNarrowClockStateEqualAfterModeOnly']
 else:assert len(r['actualBroadExcludedEvents'])==1 and not r['broadNarrowClockStateEqualAfterModeOnly']
(B/'result.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'scope':scope,'actualNewNativeWorlds':2 if scope=='external'else 1,'noDeployment':True,**r},indent=2,sort_keys=True)+'\n')
