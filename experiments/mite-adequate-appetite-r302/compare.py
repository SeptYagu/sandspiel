"""Actual R302 adequacy compares six new true worlds to immutable R301 priority."""
from pathlib import Path
import json,sys,os,collections,copy
P=Path(__file__).resolve().parent;SOURCE=os.environ['GITHUB_SHA'];OLD='fa1b54dcf0b4ef52c2b77392395c1b13da552c49';OLD_PARENT='ed8e13e78e10a787cf59d75197ce9e18b5b2f28a'
oldscript=P.parent/'mite-capacity-appetite-r301'/'compare.py';sys.path.insert(0,str(oldscript.parent));c={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('key=sys.argv[1]')],str(oldscript),'exec'),c)
read=lambda p:json.loads(p.read_bytes());seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];L=read(P/'prior-lock.json')
def need(a,b,partial):
 aw=a['rb']&15;an=a['rb']>>4;bw=b['rb']&15;bn=b['rb']>>4
 assert b['species']=='Plant'
 oldw=min(bw,1 if partial else 6,6-aw)
 oldn=min(1,bn) if partial else bn+1
 return min(oldw,max(0,2-aw)),int(an==0 and oldn>0)
def missing(r):
 a,b=r['beforeMite'],r['sameRoot'];w,n=need(a,b,b['ra']>=46)
 return (r['actualWaterIntoMite']<w,r.get('actualMineralIntoMite',0)<n)
def audit(v,new):
 q=v['r301'];assert q['mode']==(3 if new else 2)
 # Reuse the complete existing R301 true identity, root, energy, quarter body,
 # material transfer and ordinary event independent tally verifier unchanged.
 if new:
  t=copy.copy(v);t['r301']=dict(q,mode=2);base=c['appetite'](t,'priority')
 else:base=c['appetite'](v,'priority')
 misses=collections.Counter()
 for r in q['actualPaidPriority']:
  w,n=missing(r);misses[r['kind']+'.water']+=w;misses[r['kind']+'.mineral']+=n;misses[r['kind']+'.either']+=w or n
 if new:
  assert not any(misses.values()),misses
  d=q['r302Rejected'];first=q['r302FirstRejected'];assert len(d)==4 and min(d)>=0
  assert max(d[2:])<=sum(d[:2])<=sum(d[2:])
  if first:
   a,b=first['beforeMite'],first['actualOldPlant'];assert a['species']=='Mite' and a['ra']<=79
   assert v['days'][0]['tick']<=first['tick']<=v['days'][-1]['tick']
   w,n=need(a,b,b['ra']>=46);assert first['actualOldPartial']==(b['ra']>=46)
   w2=min(first['actualAlternativeStoredWater'],6-(a['rb']&15));n2=min(first['actualAlternativeStoredMineral'],14-(a['rb']>>4))
   assert (w,n,w2,n2)==tuple(first[k] for k in ('minimumNeededWater','minimumNeededMineral','actualAlternativeCanDeliverWater','actualAlternativeCanDeliverMineral'))
   assert first['insufficientWater']==(w2<w) and first['insufficientMineral']==(n2<n) and (w2<w or n2<n)
   assert first['alternativeKind'] in (0,1) and d[first['alternativeKind']]>0
   if first['alternativeKind']==0:assert first['actualAlternativeStoredMineral']==0
  else:assert all(x==0 for x in d)
  base.update({'actualCandidateRejectionsNotSavedMeals':d,'firstCandidateInsufficientRealMaterial':first})
 return dict(base,actualPreviouslySelectedMealsWithMaterialShortfall=dict(misses))
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for k in L:
  d=A/('r302-field-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert (r['source'],r['key'])==(SOURCE,k)
  assert r['candidate']==metrics(v) and r['actualQuarter']==quarter(v) and r['actualAppetite']==audit(v,True)
  sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary
  rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'originalR301':OLD,'actualNewNativeFields':6,'oldNativeFieldsNotRepeated':6,'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B=map(Path,sys.argv[2:]);l=L[key]
assert seal(A)==l['members'];assert (A/'source').read_text().splitlines()==l['sourceLines']==[OLD,OLD_PARENT]
assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if key.startswith('external-'):assert (A/'geometry-screen.json').read_bytes()==(B/'geometry-screen.json').read_bytes()
o=read(A/'native.json');old=read(A/'result.json');v=read(B/'native.json')
assert old['source']==OLD and old['key']==key and old['mode']=='priority' and old['candidate']==metrics(o) and old['actualQuarter']==quarter(o)
prior=audit(o,False);x=dict(prior);x.pop('actualPreviouslySelectedMealsWithMaterialShortfall');assert x==old['actualAppetite']
new=metrics(v);q=quarter(v);a=audit(v,True)
for tag in ('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==v[tag]
assert o['days'][0]==v['days'][0] and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
first=a['firstCandidateInsufficientRealMaterial'];t=first['tick'] if first else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert v['days'][:before]==o['days'][:before] and v['r300']['days'][:before]==o['r300']['days'][:before]
if not first:
 newraw=dict(v);n=dict(newraw['r301']);n['mode']=2;n.pop('r302Rejected');n.pop('r302FirstRejected');newraw['r301']=n;assert newraw==o
out={'source':SOURCE,'key':key,'previousR300':old['previousR300'],'previousR301Priority':old['candidate'],'previousR301ActualQuarter':old['actualQuarter'],'previousR301ActualAppetite':prior,'candidate':new,'actualQuarter':q,'actualAppetite':a,'beforeFirstCandidateDifferenceCompleteDayPrefix':before,'trueDirectSeedMeets1000':new['actualDirectSeeds']>=1000,'actualNoChangeWhenNoCandidateDifference':first is None,'noDeployment':True}
(B/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
