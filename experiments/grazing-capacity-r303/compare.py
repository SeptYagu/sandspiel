"""Actual same-source direct foliage energy preservation, normal-life fields."""
from pathlib import Path
import json,sys,os
P=Path(__file__).resolve().parent;SOURCE=os.environ['GITHUB_SHA'];OLD='2d3d76826f63fccf454b8bbb752d5b0427400a8c';OLD_PARENT='fa1b54dcf0b4ef52c2b77392395c1b13da552c49';PROD='e7512c735606cfb09571598bc6275bbeedb38203'
oldscript=P.parent/'mite-adequate-appetite-r302'/'compare.py';sys.path.insert(0,str(oldscript.parent));c={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(oldscript),'exec'),c)
read=lambda p:json.loads(p.read_bytes());seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];L=read(P/'prior-lock.json')
def app(v):return c['audit'](v,True)
def actual_saved(v,a):
 q=v['r301'];d=q['r303SavedPartialByFood'];assert len(d)==29
 first=q['r303FirstActualSaved'];tot=a['actualCompletedFoodCountAndNominalDeliveredOverflowWaterMineral']
 for i,(partials,changed,retained)in enumerate(d):
  assert 0<=changed<=partials and changed<=retained<=3*changed
  if i not in (11,28):assert (partials,changed,retained)==(0,0,0);continue
  meals,nominal,delivered,overflow,water,mineral=tot[i];assert meals>=partials
  assert nominal==30*(meals-partials)+24*partials-retained
  assert nominal==delivered+overflow
 count=sum(r[1]for r in d);energy=sum(r[2]for r in d);assert bool(first)==bool(count)
 if first:
  e,z=first['beforeMite'],first['afterMite'];b,y=first['beforeProducer'],first['afterProducer']
  assert e['species']==z['species']=='Mite' and b['species']==y['species'] and b['species']in('Plant','TreeLeaf')
  assert 77<=e['ra']<=79 and b['ra']>=46 and z['ra']==100 and y['ra']==b['ra']-(100-e['ra'])
  assert first['actualConsumedEnergy']==100-e['ra'] and first['exactOldFullPartialCharge']==24 and first['retainedProducerEnergy']==e['ra']+24-100
  dw=min(b['rb']&15,1,6-(e['rb']&15));dn=min(b['rb']>>4,1,14-(e['rb']>>4))
  assert first['actualWaterTransferred']==dw and first['actualMineralTransferred']==dn
  assert y['rb']==((b['rb']>>4)-dn)*16+(b['rb']&15)-dw and z['rb']==((e['rb']>>4)+dn)*16+(e['rb']&15)+dw
  assert first['sameProducerAgeStamp']>0 and b['clock']==y['clock'] and e['clock']==z['clock']
  assert v['days'][0]['tick']<=first['tick']<=v['days'][-1]['tick'] and first['producerCell']!=first['miteCell']
 return {'actualPartialMealsByFood_Count_CapacityLimited_ProducerEnergyRetained':d,'actualCapacityLimitedMeals':count,'actualProducerEnergyRetained':energy,'firstActualDifferentLiveLeafBite':first,'actualAnimalEnergyMaterialSameAsOldFormulaEveryMeal':True}
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r303-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert(r['source'],r['key'])==(SOURCE,k)
  a=app(v);assert r['candidate']==metrics(v)and r['actualQuarter']==quarter(v)and r['actualAppetite']==a and r['actualGrazing']==actual_saved(v,a)
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
  rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'exactProductionCandidate':PROD,'originalR302':OLD,'actualNewNativeFields':6,'oldNativeFieldsNotRepeated':6,'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);l=L[key];assert seal(A)==l['members']and(A/'source').read_text().splitlines()==l['sourceLines']==[OLD,OLD_PARENT]
assert(A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if key.startswith('external-'):assert(A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');old=read(A/'result.json');v=read(B/'native.json')
assert old['source']==OLD and old['key']==key and old['candidate']==metrics(o)and old['actualQuarter']==quarter(o)and old['actualAppetite']==app(o)
new=metrics(v);q=quarter(v);a=app(v);g=actual_saved(v,a)
for tag in('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
assert o['days'][0]==v['days'][0] and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
first=g['firstActualDifferentLiveLeafBite'];t=first['tick']if first else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert v['days'][:before]==o['days'][:before]and v['r300']['days'][:before]==o['r300']['days'][:before]
if not first:
 newraw=dict(v);n=dict(newraw['r301']);n.pop('r303SavedPartialByFood');n.pop('r303FirstActualSaved');newraw['r301']=n;assert newraw==o
out={'source':SOURCE,'exactProductionCandidate':PROD,'key':key,'previousR300':old['previousR300'],'previousR301Priority':old['previousR301Priority'],'previousR302':old['candidate'],'previousR302ActualQuarter':old['actualQuarter'],'previousR302ActualAppetite':old['actualAppetite'],'candidate':new,'actualQuarter':q,'actualAppetite':a,'actualGrazing':g,'beforeFirstDifferentActualGrazingCompleteDayPrefix':before,'trueDirectSeedMeets1000':new['actualDirectSeeds']>=1000,'actualNoChangeWhenNoDifferentGrazing':first is None,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
