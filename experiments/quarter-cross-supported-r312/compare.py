"""Actual mature source head and true surviving mother, not inferred neighbor identity."""
from pathlib import Path
import json,sys,os
P=Path(__file__).resolve().parent;S=os.environ['GITHUB_SHA'];PRE='cc9fe00ec3ac473b88b199812e310f31e47a2630'
old=P.parent/'quarter-physical-dry-storage-r309'/'compare.py';c={'__file__':str(old)}
s=old.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(old),'exec'),c)
read=c['read'];seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];app=c['app'];actual_saved=c['actual_saved'];audit_mature=c['audit_mature'];audit_sated=c['audit_sated'];audit_split=c['audit_split'];audit_physical=c['audit_physical'];audit_bank=c['audit_bank'];L=read(P/'prior-lock.json')
def audit_cross(v):
 r=v['r312'];rows=r['actualCrossSupportedPayments'];assert r['actualSoleMotherAlternativeRejected']>=0
 all_children={i:x for i,x,p,m in v['r300']['detail']['actualPacketLineage']};seen=set()
 for x in rows:
  p=x['actualParent'];other=x['actualBelowOtherParent'];assert p!=other
  a,b=x['actualParentBeforeParts'],x['actualParentAfterParts'];assert a[0]==b[0]+1 and b[0]>0
  assert x['actualBelowBefore']==x['actualBelowAfter'] and x['actualRngUnchanged']
  w,n,e=x['actualHeadWNE'];assert n==0 and sum(x['actualChildWater'])+x['actualResidualWater']==w and sum(x['actualChildEnergy'])+x['actualUnusedEnergy']==e
  children=x['actualFourChildren'];assert len(set(children))==4 and not (seen&set(children));seen.update(children)
  for i in children:
   q=all_children[i];assert q['parent']==p and q['parent']!=other and q['species']=='Seed' and not q['arrival']
 return r
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r312-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert r['source']==S and r['key']==k
  assert r['actualCrossSupport']==audit_cross(v) and r['actualPhysicalBank']==audit_bank(v)
  js=read(d/'codec.json');assert js['actualRustAndJSCheckpointAgreement'];r['actualJSCodec']=js
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary;rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':S,'actualPreviousR309':PRE,'actualNewNativeFields':6,'actualOldFieldsNotRepeated':6,'actualBinarySHA':binary.decode().strip(),'actualNormalAgeAndTrueMaterials':True,'actualNoProduction':True,'results':rows},indent=2,sort_keys=True)+'\n')
else:
 A,B=map(Path,sys.argv[2:]);lock=L[key];assert seal(A)==lock['members'] and (A/'source').read_text().splitlines()==lock['sourceLines'] and lock['sourceLines'][0]==PRE
 for name in ['opening.json']+(['geometry-screen.json']if key.startswith('external-')else[]):assert(A/name).read_bytes()==(B/name).read_bytes()
 o=read(A/'native.json');a=read(A/'result.json');v=read(B/'native.json');assert a['source']==PRE and a['key']==key
 assert a['actualPhysicalBank']==audit_bank(o)and a['actualPhysicalDetour']==audit_physical(o)
 r=audit_cross(v);m=metrics(v);q=quarter(v);ap=app(v)
 for tag in ('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
 assert o['days'][0]==v['days'][0] and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
 rows=r['actualCrossSupportedPayments'];t=rows[0]['actualTick']if rows else v['days'][-1]['tick']+1
 before=sum(x['tick']<t for x in o['days']);assert o['days'][:before]==v['days'][:before] and o['r300']['days'][:before]==v['r300']['days'][:before] and o['r308BankDays'][:before]==v['r308BankDays'][:before]
 if not rows:
  n=dict(v);n.pop('r312');assert n==o
 out={'source':S,'key':key,'previousR309':a['candidate'],'candidate':m,'previousR309ActualQuarter':a['actualQuarter'],'actualQuarter':q,'actualAppetite':ap,'actualGrazing':actual_saved(v,ap),'actualMaturePriority':audit_mature(v),'actualSatedMovement':audit_sated(v),'actualWaterFallback':audit_split(v,'wet'),'actualPhysicalDetour':audit_physical(v),'actualPhysicalBank':audit_bank(v),'actualCrossSupport':r,'beforeFirstRealCrossPaymentCompleteDayPrefix':before,'trueDirectSeedMeets1000':m['actualDirectSeeds']>=1000,'noDeployment':True}
 (B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
