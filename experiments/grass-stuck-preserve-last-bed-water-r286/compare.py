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
  d=A/('r286-'+c);seal(d);x=read(d/'result.json');assert x['source']==os.environ['GITHUB_SHA'] and x['case']==c;r.append(x)
 assert sum(v['actualHistoricalCalibration']for v in r)==1
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'actualNativeWorlds':4,'actualHistoricalCalibration':True,'noDefaultActivation':True,'cases':r},indent=2,sort_keys=True)+'\n');sys.exit()
assert case in cases;seal(A);locks=read(Path(__file__).with_name('historical-lock.json'));assert all(dg(A/f)==h for f,h in locks[case].items())
assert (A/'source').read_text().splitlines()[:3]==['d33af0a7e50dec606d1493e4ac26137416930a62','3bc524973c7cb989e9d8ab05a8a74230e1e7e332','61683be02216b2d00d6deaad335c28002828450e']
hist=read(A/'result.json');assert hist['case']==case
v0=read(A/'normal.json');v5=read(A/'stuck.json');r0=audit(v0);r5=audit(v5,v0)
for r,arm in [(r0,'normal'),(r5,'stuck')]:
 h=hist['arms'][arm]
 for k in ('parents','complete','direct','germs','lifetimeTicks','rooted7','edible7'):assert r[k]==h['metric'][k]
 for k,w in r['windows'].items():
  assert w['food']==h['inclusiveFood'][k] and w['leafMeals']==h['transactions'][k]['leafMeals'] and w['leafEnergy']==h['transactions'][k]['leafEnergyActuallyDelivered']
  if k in h['metric']['windows']:assert w['mites']==h['metric']['windows'][k]['miteBirths'] and w['tiny']==h['metric']['windows'][k]['independentTinyBites']
v=read(B/'preserve.json');assert v['r286']['mode']=='preserve' and v['r256']['mode']=='stuck';r=audit(v,v0)
assert (B/'opening.json').read_bytes()==(A/'opening.json').read_bytes()
calibration=case=='grass-u-holdout'
if calibration:
 c=read(B/'stuck.json');assert c.pop('r286')=={'mode':'stuck','paid':[]} and c==v5
else:assert not (B/'stuck.json').exists()
delta={k:[r0[k],r5[k],r[k]]for k in ('parents','complete','direct','germs','lifetimeTicks','rooted7','edible7','endG1','paid','sameSiblings','preservedWater')}
delta['windows']={w:{k:[r0['windows'][w][k],r5['windows'][w][k],r['windows'][w][k]]for k in r['windows'][w]}for w in r['windows']}
(B/'result.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'case':case,'actualHistoricalCalibration':calibration,'originalNormal':r0,'originalStuck':r5,'candidate':r,'comparisons':delta,'noDefaultActivation':True},indent=2,sort_keys=True)+'\n')
