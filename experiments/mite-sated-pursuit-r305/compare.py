"""Actual old satiety-aware deliberate target vs six immutable R304 worlds."""
from pathlib import Path
import json,sys,os
P=Path(__file__).resolve().parent;SOURCE=os.environ['GITHUB_SHA'];OLD='06ddcee7a649600a66b5cbfbb3e7240f9bbc03eb';OLD_PARENT='2cdffc9cd321fa7be492e7cda9de76e2e0c30bd8'
oldscript=P.parent/'mature-foliage-priority-r304'/'compare.py';sys.path.insert(0,str(oldscript.parent));c={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(oldscript),'exec'),c)
read=lambda p:json.loads(p.read_bytes());seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];app=c['app'];actual_saved=c['actual_saved'];audit_mature=c['audit_mature'];L=read(P/'prior-lock.json')
FOOD=['Plant','Seed','Fungus','TreeSeed','TreeLeaf']
def audit_sated(v):
 q=v['r305'];n=q['actualSatedFoodTargetsSuppressedNotMeals'];by=q['actualSatedTargetsByFood'];d=q['actualSatedAndDry'];rows=q['actualExamples']
 assert len(by)==5 and n==sum(by) and 0<=d<=n and len(rows)==min(n,8)
 for r in rows:
  assert r['mite']['species']=='Mite' and 80<=r['mite']['ra']<=100
  assert r['food']['species']in FOOD and by[FOOD.index(r['food']['species'])]>0
  m,j=r['miteCell'],r['foodCell'];dist=abs(m//450-j//450)+abs(m%450-j%450)
  assert 1<=dist<=4 and r['range']==dist
  assert v['days'][0]['tick']<=r['tick']<=v['days'][-1]['tick']
 assert all(a['tick']<=b['tick']for a,b in zip(rows,rows[1:]))
 return q
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r305-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert(r['source'],r['key'])==(SOURCE,k)
  x=app(v);assert r['candidate']==metrics(v)and r['actualQuarter']==quarter(v)and r['actualAppetite']==x and r['actualGrazing']==actual_saved(v,x)and r['actualMaturePriority']==audit_mature(v)and r['actualSatedMovement']==audit_sated(v)
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
  rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'originalR304':OLD,'actualNewNativeFields':6,'oldNativeFieldsNotRepeated':6,'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);l=L[key];assert seal(A)==l['members']and(A/'source').read_text().splitlines()==l['sourceLines']==[OLD,OLD_PARENT]
assert(A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if key.startswith('external-'):assert(A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');old=read(A/'result.json');v=read(B/'native.json');oa=app(o)
assert old['source']==OLD and old['key']==key and old['candidate']==metrics(o)and old['actualQuarter']==quarter(o)and old['actualAppetite']==oa and old['actualGrazing']==actual_saved(o,oa)and old['actualMaturePriority']==audit_mature(o)
new=metrics(v);q=quarter(v);a=app(v);g=actual_saved(v,a);m=audit_mature(v);s=audit_sated(v)
for tag in('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
assert o['days'][0]==v['days'][0]and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
first=s['actualExamples'][0]if s['actualExamples']else None;t=first['tick']if first else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert v['days'][:before]==o['days'][:before]and v['r300']['days'][:before]==o['r300']['days'][:before]
if not first:
 newraw=dict(v);newraw.pop('r305');assert newraw==o
out={'source':SOURCE,'key':key,'previousR300':old['previousR300'],'previousR301Priority':old['previousR301Priority'],'previousR302':old['previousR302'],'previousR303':old['previousR303'],'previousR304':old['candidate'],'previousR304ActualQuarter':old['actualQuarter'],'previousR304ActualGrazing':old['actualGrazing'],'previousR304ActualAppetite':old['actualAppetite'],'previousR304ActualMaturePriority':old['actualMaturePriority'],'candidate':new,'actualQuarter':q,'actualAppetite':a,'actualGrazing':g,'actualMaturePriority':m,'actualSatedMovement':s,'beforeFirstSatedTargetCompleteDayPrefix':before,'trueDirectSeedMeets1000':new['actualDirectSeeds']>=1000,'actualNoChangeWhenNoSatedTarget':first is None,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
