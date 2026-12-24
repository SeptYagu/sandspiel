'''Six new actual ordinary worlds on two fixed external physical geometries.
Archived R259 only pins geometry; never serves as an ordinary ecological comparator.
'''
from pathlib import Path
from hashlib import sha256
import os,sys,json
from audit import audit
case=sys.argv[1];dg=lambda p:sha256(p.read_bytes()).hexdigest();read=lambda p:json.loads(p.read_bytes());cases=('grass-u','lake-s');modes=('old','broad','last-mineral');prior_source='59266f4e89bc3b5eee23c982adc638ab0dba74bd'
def seal(p):
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in d and not Path(n).is_absolute() and '..'not in Path(n).parts and dg(p/n)==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'};return d

def metrics(v,mode,prior=None):
 assert mode in modes;vv=dict(v);f=dict(v['r292']);assert f['mode']==mode and v['untreated']==(mode=='old');vv['r292']=f
 if mode!='last-mineral':
  assert f.pop('realBroadReadyButLastMineralRejectedVisits')==0 and f.pop('firstActualRejectedBroadEligible')==[]
 f['mode']='old'if mode=='old'else 'active'
 r=audit(vv,'old'if mode=='old'else 'active',prior)
 for q in v['r292']['paid']:
  _,_,_,i,j,w,n,bn,bw,child,pw,pn,an,aw=q;assert j==i+1 and w>0 and bw==aw==0 and pw==w and pn-n==bn-an==int(n<14) and bn>0
  if mode=='last-mineral':assert bn==1
 return r

def review_group(vs):
 a,b,c=(vs[k]for k in modes);r={m:metrics(v,m,None if m=='old'else a)for m,v in vs.items()};assert a['opening']==b['opening']==c['opening']
 af,bf,cf=(v['r292']for v in (a,b,c));first=min(af['firstActualEligible']+bf['firstActualEligible'],key=lambda q:q[0],default=None);t=first[0]if first else a['days'][-1]['tick']+1
 prefix=sum(d['tick']<t for d in a['days']);assert a['days'][:prefix]==b['days'][:prefix]
 excluded=min(cf['firstActualRejectedBroadEligible'],key=lambda q:q[0],default=None);t2=excluded[0]if excluded else c['days'][-1]['tick']+1
 prefix2=sum(d['tick']<t2 for d in b['days']);assert b['days'][:prefix2]==c['days'][:prefix2]
 x=dict(b);y=dict(c);x.pop('r292');y.pop('r292');same=x==y
 if not excluded:assert cf['realBroadReadyButLastMineralRejectedVisits']==0 and same
 if not first:
  u=dict(a);w=dict(b);u.pop('r292');w.pop('r292');u.pop('untreated');w.pop('untreated');assert u==w
 def groups(v,events):
  initial={q[0]for q in v['initialSeeds']};direct={q[0]for q in v['newRealDirectSeeds']}
  return [sum(q[1]in initial for q in events),sum(q[1]in direct for q in events),sum(q[1]not in initial|direct for q in events)]
 return {'modes':r,'actualFirstBroadEligible':first,'stockBroadExactCompleteDaysBeforeFirstEligible':prefix,'actualFirstNarrowExcluded':excluded,'broadNarrowExactCompleteDaysBeforeFirstExclusion':prefix2,'broadNarrowAllOtherRawEqual':same,'actualNewDryPaidByCohort':{m:groups(v,v['r292']['paid'])for m,v in vs.items()},'actualNarrowRejectedSeedsByCohort':groups(c,cf['firstActualRejectedBroadEligible']),'actualNarrowRejectedVisits':cf['realBroadReadyButLastMineralRejectedVisits']}

if case=='summary':
 A,B=map(Path,sys.argv[2:]);groups=[];binary=None
 for c in cases:
  vs={};files={}
  for m in modes:
   d=A/('r292d-'+c+'-'+m);seal(d);x=read(d/'result.json');v=read(d/'native.json');assert (x['source'],x['case'],x['mode'],x['actualMetrics'])==(os.environ['GITHUB_SHA'],c,m,metrics(v,m));vs[m]=v;files[m]=d
   sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
  assert len({(d/'opening.json').read_bytes()for d in files.values()})==1 and len({(d/'geometry-screen.json').read_bytes()for d in files.values()})==1
  r=review_group(vs);r['case']=c;r['source']=os.environ['GITHUB_SHA'];r['externalOpeningSHA']=dg(files['old']/'opening.json');r['externalGeometrySHA']=dg(files['old']/'geometry-screen.json');groups.append(r)
 assert len({r['externalGeometrySHA']for r in groups})==2
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'unchangedRuntimeProductSourceReference':prior_source,'newActualOrdinaryExternalWorlds':6,'oneNativeBinarySHA':binary.decode().strip(),'R259ArchiveOnlyGeometryNotEcology':True,'trueNormalAge':True,'actualMealCountsNotEnergy':True,'noDeployment':True,'groups':groups},indent=2,sort_keys=True)+'\n');sys.exit()
C,mode=case.split(':');assert C in cases and mode in modes;A,B=map(Path,sys.argv[2:]);seal(A);L=read(Path(__file__).with_name('historical-lock.json'))[C]
for n,k in [('opening.json','openingSHA'),('geometry-screen.json','geometrySHA'),('source','sourceSHA')]:assert dg(A/n)==L[k]
assert (A/'source').read_text().splitlines()[0]=='c3b520de05b51662b4a6b60e9843114d9cc4e216'
assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes() and (A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(B/'opening.json');g=read(B/'geometry-screen.json');assert g==o['geometryScreen'] and len(g)==1 and g[0]['index']==L['geometryScreenIndex']==0 and g[0]['seed']==L['seed'] and g[0]['initialCellSHA']==o['ShaCells']==L['initialCellSHA'] and o['ShaHeat']==L['initialHeatSHA'] and g[0]['available']==L['geometricAvailable']>=100
v=read(B/'native.json');assert v['case']==C and v['arm']=='default';r=metrics(v,mode)
(B/'result.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'case':C,'mode':mode,'actualMetrics':r,'actualNewOrdinaryWorld':True,'pinnedExternalOpeningSHA':L['openingSHA'],'pinnedExternalGeometrySHA':L['geometrySHA'],'R259OnlyGeometryNotEcology':True,'noDeployment':True},indent=2,sort_keys=True)+'\n')
