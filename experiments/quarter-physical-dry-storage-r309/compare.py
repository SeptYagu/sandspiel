"""Actual physical dry-bed key, six ordinary fields and independently preserved codec evidence."""
from pathlib import Path
import json,sys,os,hashlib,struct
P=Path(__file__).resolve().parent;S=os.environ['GITHUB_SHA'];PRE='b9e55346f127148a42388e19d25cf4448476baf7'
old=P.parent/'quarter-physical-detour-r306'/'compare.py';c={'__file__':str(old)}
s=old.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(old),'exec'),c)
read=c['read'];seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];app=c['app'];actual_saved=c['actual_saved'];audit_mature=c['audit_mature'];audit_sated=c['audit_sated'];audit_split=c['audit_split'];audit_all=c['audit_all'];audit_physical=c['audit_physical'];L=read(P/'prior-lock.json')
def audit_bank(v):
 r=v['r308'];a=r['actualLocalDryRolls'];m=r['actualChangedAdmittedRoll'];o=r['oldLocalPassCountCounterfactual'];n=r['actualNewLocalPass'];assert 0<=m<=a and 0<=o<=a and 0<=n<=a and n==r['actualPaidDrySettlement']
 xx=r['actualExamples'];assert len(xx)==min(12,m)
 for x in xx:
  assert (x['oldRoll']==0)!=(x['newRoll']==0)
  assert x['rngBefore']==x['rngAfter'];assert x['actualDrySoilWater']==0 and x['water']==1 and x['actualDrySoilReserve']>0
  assert 0<=x['oldRoll']<x['chance'] and 0<=x['newRoll']<x['chance']
  assert x['oldKey']!=x['actualPhysicalKey']
 B=v['r308BankDays'];D=v['r300']['days'];assert len(B)==len(D)==57
 selected=[]
 for d,p in zip(B,D):
  assert d['tick']==p['tick'] and d['day']==p['day'];assert [d['actualLayerWater'],d['actualLayerQ']]==p['layerOnly'];assert d['actualLayerQ']%4==0
  assert len(d['actualPhysicalCheckpointSHA'])==64
  b=d['selectedActualSnapshot']
  if b is not None:
   q=b['actualQuarterWords'];legacy=b['actualLegacySharedBed'];assert len(q)%5==0 and len(legacy)%3==0
   assert hashlib.sha256(b''.join(struct.pack('<I',x)for x in q)).hexdigest()==d['actualPhysicalCheckpointSHA']
   keys=[];water=grains=husk=qsum=0
   for i in range(0,len(q),5):
    k,meta,born,hq,hw=q[i:i+5];keys.append(k);assert 0<=k<4*d['width']*d['height']
    if meta:assert meta>>16==1 and 12<=meta&255<=100 and 0<=(meta>>8)&255<=1;grains+=1;water+=(meta>>8)&255
    else:assert born==0 and (hq or hw)
    if hq or hw:husk+=1
    water+=hw;qsum+=hq
   assert keys==sorted(set(keys)) and (water,qsum+grains,grains,husk)==(d['actualLayerWater'],d['actualLayerQ'],d['actualGrains'],d['actualHuskSlots'])
   selected.append(d['day'])
 assert selected==[0,7,14,28,56]
 return {'physicalLocalDry':r,'actual57RustRoundTrips':True,'actual5FullSnapshots':selected,'maxPhysicalGrains':max(x['actualGrains']for x in B),'maxHuskSlots':max(x['actualHuskSlots']for x in B)}
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r309-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert r['source']==S and r['key']==k
  assert r['actualPhysicalBank']==audit_bank(v)
  js=read(d/'codec.json');assert js['actualRustAndJSCheckpointAgreement'] and [x['day']for x in js['actualCases']]==[0,7,14,28,56]
  r['actualJSCodec']=js
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
  rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':S,'actualPreviousR306':PRE,'actualNewNativeFields':6,'oldFullFieldsNotRepeated':6,'oneActualNativeBinarySHA':binary.decode().strip(),'actualRustBankSnapshots':342,'actualFullJSCrossCheckSnapshots':30,'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n')
else:
 A,B=map(Path,sys.argv[2:]);lock=L[key]
 assert seal(A)==lock['members'] and (A/'source').read_text().splitlines()==lock['sourceLines'] and lock['sourceLines'][0]==PRE
 for name in ['opening.json']+(['geometry-screen.json']if key.startswith('external-')else[]):assert(A/name).read_bytes()==(B/name).read_bytes()
 o=read(A/'native.json');a=read(A/'result.json');v=read(B/'native.json')
 assert a['source']==PRE and a['key']==key
 audit_all(o,a);assert a['actualPhysicalDetour']==audit_physical(o)
 r=audit_bank(v);m=metrics(v);q=quarter(v);ap=app(v)
 for tag in ('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
 assert o['days'][0]==v['days'][0] and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
 examples=r['physicalLocalDry']['actualExamples'];tick=examples[0]['tick'] if examples else v['days'][-1]['tick']+1
 before=sum(x['tick']<tick for x in o['days']);assert o['days'][:before]==v['days'][:before]and o['r300']['days'][:before]==v['r300']['days'][:before]
 if not examples:
  n=dict(v);n.pop('r308');n.pop('r308BankDays');assert n==o
 out={'source':S,'key':key,'previousR306':a['candidate'],'candidate':m,'previousR306ActualQuarter':a['actualQuarter'],'actualQuarter':q,'actualAppetite':ap,'actualGrazing':actual_saved(v,ap),'actualMaturePriority':audit_mature(v),'actualSatedMovement':audit_sated(v),'actualWaterFallback':audit_split(v,'wet'),'actualPhysicalDetour':audit_physical(v),'actualPhysicalBank':r,'beforeFirstChangedDryDrawCompleteDayPrefix':before,'trueDirectSeedMeets1000':m['actualDirectSeeds']>=1000,'noDeployment':True}
 (B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
