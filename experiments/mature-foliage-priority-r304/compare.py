"""Real mature alternate at exactly equal consumer E/W/N against six old R303 worlds."""
from pathlib import Path
import json,sys,os,collections
P=Path(__file__).resolve().parent;SOURCE=os.environ['GITHUB_SHA'];OLD='2cdffc9cd321fa7be492e7cda9de76e2e0c30bd8';OLD_PARENT='2d3d76826f63fccf454b8bbb752d5b0427400a8c'
oldscript=P.parent/'grazing-capacity-r303'/'compare.py';sys.path.insert(0,str(oldscript.parent));c={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(oldscript),'exec'),c)
read=lambda p:json.loads(p.read_bytes());seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];app=c['app'];actual_saved=c['actual_saved'];L=read(P/'prior-lock.json')
def audit_mature(v):
 q=v['r304'];rows=q['actualPaidAlternatives'];assert len(rows)<=q['actualOpportunities'];roots=set();whole=set();direct=set();d7=set();d7e=set();types=collections.Counter();G={g[0]:g for g in v['realGerminatedDirectChildren']}
 start=v['days'][0]['tick'];end=v['days'][-1]['tick']
 for r in rows:
  t=r['tick'];m,j,k=r['miteCell'],r['oldProducerCell'],r['alternateProducerCell'];assert len({m,j,k})==3 and start<=t<=end
  assert max(abs(m//450-k//450),abs(m%450-k%450))==1 and max(abs(m//450-j//450),abs(m%450-j%450))==1
  a=r['beforeMite'];after=r['afterMite'];b=r['sameOldProducer'];p=r['beforeAlternate'];paid=r['afterAlternate']
  assert a['species']==after['species']=='Mite' and 76<=a['ra']<=79 and after['ra']==100
  assert b['species']in('Plant','TreeLeaf')and b['ra']<46 and p['species']==paid['species'] and p['species']in('Plant','TreeLeaf')and p['ra']>=46
  e=100-a['ra'];assert e==r['actualEnergy'] and paid['ra']==p['ra']-e
  w=min(b['rb']&15,6-(a['rb']&15));n=min((b['rb']>>4)+1,14-(a['rb']>>4))
  assert w==min(p['rb']&15,1,6-(a['rb']&15))==r['actualWater'];assert n==min(p['rb']>>4,1,14-(a['rb']>>4))==r['actualMineral']
  assert after['rb']==((a['rb']>>4)+n)*16+(a['rb']&15)+w
  assert paid['rb']==((p['rb']>>4)-n)*16+(p['rb']&15)-w and p['clock']==paid['clock']
  assert r['oldAgeStamp']>0 and r['alternateAgeStamp']>0
  for key in ('actualOldRootRecord','actualAlternateRootRecord'):
   z=r[key];assert z['birth']<=t and (z['finish']is None or z['finish'][0]>=t)
  old=r['oldProducer'];roots.add(old);types[b['species']+'→'+p['species']]+=1
  assert sum(r['sameOldParts'])>0 and sum(r['sameAlternateParts'])>0
  if sum(r['sameOldParts'])==1:whole.add(old)
  if old in G:
   g=G[old];assert g[2]==r['actualOldRootRecord']['birth'] and g[3]==r['actualOldRootRecord']['finish']
   if t-g[2]<9600:direct.add(old)
   if t-g[2]<7*9600 and g[4]and g[4][0]:d7.add(old)
   if t-g[2]<7*9600 and g[4]and g[4][1]:d7e.add(old)
 return {'actualEligibleOldFoodAttemptsNotMeals':q['actualOpportunities'],'actualEquivalentIntactFoliageMeals':len(rows),'actualDistinctSparedProducerIdentities':len(roots),'actualDistinctSparedLastLivingTissueIdentities':len(whole),'actualDirectChildrenSparedBeforeOwnDay1':len(direct),'actualDirectChildrenSparedAndOwn7Rooted':len(d7),'actualDirectChildrenSparedAndOwn7Edible':len(d7e),'actualFoodTypes':dict(types),'actualConsumerEnergyWaterMineralEqualOldEveryMeal':True,'firstActualMatureMeal':rows[0]if rows else None}
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r304-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert(r['source'],r['key'])==(SOURCE,k)
  a=app(v);assert r['candidate']==metrics(v)and r['actualQuarter']==quarter(v)and r['actualAppetite']==a and r['actualGrazing']==actual_saved(v,a)and r['actualMaturePriority']==audit_mature(v)
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
  rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'originalR303':OLD,'actualNewNativeFields':6,'oldNativeFieldsNotRepeated':6,'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);l=L[key];assert seal(A)==l['members']and(A/'source').read_text().splitlines()==l['sourceLines']==[OLD,OLD_PARENT]
assert(A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if key.startswith('external-'):assert(A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');old=read(A/'result.json');v=read(B/'native.json');oa=app(o)
assert old['source']==OLD and old['key']==key and old['candidate']==metrics(o)and old['actualQuarter']==quarter(o)and old['actualAppetite']==oa and old['actualGrazing']==actual_saved(o,oa)
new=metrics(v);q=quarter(v);a=app(v);g=actual_saved(v,a);m=audit_mature(v)
for tag in('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
assert o['days'][0]==v['days'][0]and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
first=m['firstActualMatureMeal'];t=first['tick']if first else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert v['days'][:before]==o['days'][:before]and v['r300']['days'][:before]==o['r300']['days'][:before]
if not first:
 newraw=dict(v);newraw.pop('r304');assert newraw==o
out={'source':SOURCE,'key':key,'previousR300':old['previousR300'],'previousR301Priority':old['previousR301Priority'],'previousR302':old['previousR302'],'previousR303':old['candidate'],'previousR303ActualQuarter':old['actualQuarter'],'previousR303ActualGrazing':old['actualGrazing'],'previousR303ActualAppetite':old['actualAppetite'],'candidate':new,'actualQuarter':q,'actualAppetite':a,'actualGrazing':g,'actualMaturePriority':m,'beforeFirstMatureMealCompleteDayPrefix':before,'trueDirectSeedMeets1000':new['actualDirectSeeds']>=1000,'actualNoChangeWhenNoMatureMeal':first is None,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
