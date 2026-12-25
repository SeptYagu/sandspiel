"""Six actual normal-age fields: physical quarter detour vs sealed R305b wet."""
from pathlib import Path
import json,sys,os
P=Path(__file__).resolve().parent;S=os.environ['GITHUB_SHA'];OLD='f0454a517a8629e57995728738c58def9bdb2fdd';PAR='4271dab6f71a0ff4cf290871c4341c07c38832aa'
oldscript=P.parent/'mite-satiety-water-split-r305b'/'compare.py';sys.path.insert(0,str(oldscript.parent));c={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(oldscript),'exec'),c)
read=c['read'];seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];app=c['app'];actual_saved=c['actual_saved'];audit_mature=c['audit_mature'];audit_sated=c['audit_sated'];audit_split=c['audit_split'];audit_all=c['audit_all'];L=read(P/'prior-lock.json')
def audit_physical(v):
 r=v['r306'];n=r['actualBothDiagonalSlotsLegal'];m=r['actualDifferentCommittedPhysicalMoves'];xx=r['actualExamples'];assert 0<=m<=n and len(xx)==min(m,8)
 for x in xx:
  a,b,d=x['from'],x['oldPhysicalChoice'],x['actualNewMove']
  assert b!=d and b[1]==d[1]==a[1]+1 and abs(b[0]-a[0])==abs(d[0]-a[0])==1
  assert x['rngUnchanged'] and x['sameWater']>=0 and x['sameEnergy']>=0 and x['actualGrain']>=0
  assert d[0]==a[0]+(1 if ((x['actualBorn']//8)^(x['tick']//8)^a[0]^a[1])&1 else -1)
 a=r['actualOfferSameStampOwnerGroups'];assert len(a)==4 and min(a)>=0
 q=r['actualOfferStampOwnerMismatchExamples'];assert len(q)==min(a[1]+a[2],8)
 for x in q:
  assert x['below']==x['head']+1 and x['sameStamp']!=x['sameActualOwner']
  assert x['sameActualOwner']==(x['actualBelowOwner']==x['actualParent'])
  assert x['sameStamp']==(x['headStamp']!=0 and x['headStamp']==x['belowStamp'])
 return r
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r306-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json')
  assert(r['source'],r['key'])==(S,k);audit_all(v,r)
  assert r['actualSatedMovement']==audit_sated(v) and r['actualWaterFallback']==audit_split(v,'wet') and r['actualPhysicalDetour']==audit_physical(v)
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary;rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':S,'priorR305bWet':OLD,'actualNewNativeFields':6,'oldFieldsNotRepeated':6,'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);lock=L[key]
assert seal(A)==lock['members'] and (A/'source').read_text().splitlines()==lock['sourceLines']==[OLD,PAR]
for n in ['opening.json']+(['geometry-screen.json']if key.startswith('external-')else[]):assert(A/n).read_bytes()==(B/n).read_bytes()
o=read(A/'native.json');a=read(A/'result.json');v=read(B/'native.json');assert a['source']==OLD and a['key']==key and a['arm']=='wet'
audit_all(o,a);assert a['actualSatedMovement']==audit_sated(o)and a['actualWaterFallback']==audit_split(o,'wet')
r=audit_physical(v);m=metrics(v);q=quarter(v);appetite=app(v)
for tag in('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
assert o['days'][0]==v['days'][0] and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
xx=r['actualExamples'];t=xx[0]['tick']if xx else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert o['days'][:before]==v['days'][:before]and o['r300']['days'][:before]==v['r300']['days'][:before]
if not xx:
 n=dict(v);n.pop('r306');assert n==o
out={'source':S,'key':key,'previousR304':a['previousR304'],'previousR305Broad':a['previousR305Broad'],'previousR305bWet':a['candidate'],'previousWetActualQuarter':a['actualQuarter'],'candidate':m,'actualQuarter':q,'actualAppetite':appetite,'actualGrazing':actual_saved(v,appetite),'actualMaturePriority':audit_mature(v),'actualSatedMovement':audit_sated(v),'actualWaterFallback':audit_split(v,'wet'),'actualPhysicalDetour':r,'beforeFirstChangedDetourCompleteDayPrefix':before,'trueDirectSeedMeets1000':m['actualDirectSeeds']>=1000,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
