"""Actual R293 fields and frozen original R235b / independent external R292d comparisons."""
from pathlib import Path
from hashlib import sha256
import os,sys,json
from audit import audit
dg=lambda p:sha256(p.read_bytes()).hexdigest()
read=lambda p:json.loads(p.read_bytes())
L=read(Path(__file__).with_name('historical-lock.json'));P=read(Path(__file__).with_name('prior-lock.json'));Q=read(Path(__file__).with_name('persistent-lock.json'))
def seal(p):
 d={}
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert n not in d and not Path(n).is_absolute()and '..'not in Path(n).parts and dg(p/n)==h;d[n]=h
 assert set(d)=={x.relative_to(p).as_posix()for x in p.rglob('*')if x.is_file()}-{'evidence.sha256'}
 return d
k=sys.argv[1]
if k=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];sig=None
 for k in L:
  p=A/('r295-field-'+k);seal(p);r=read(p/'result.json');v=read(p/'native.json')
  assert (r['source'],r['key'])==(os.environ['GITHUB_SHA'],k) and r['candidate']==audit(v,'hydration')
  sig=(p/'binary.sha256').read_bytes()if sig is None else sig;assert sig==(p/'binary.sha256').read_bytes();rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':os.environ['GITHUB_SHA'],'oneActualNativeBinarySHA':sig.decode().strip(),'actualNewFields':6,'archivedHistoricalStockFields':6,'previousBroadFields':4,'previousR293Fields':6,'previousR294Fields':6,'noNewHistoricalRuns':True,'normalAgeTrueResourcesLineage':True,'noDeployment':True,'cases':rows},indent=2,sort_keys=True)+'\n');sys.exit()
A,B,C,F=map(Path,sys.argv[2:]);seal(A);assert k in L;q=L[k];external=k.startswith('external-')
assert (A/'source').read_text().splitlines()[0]==q['source'] and dg(A/'source')==q['sourceSHA']
for n,h in [('opening.json','openingSHA'),('result.json','resultSHA'),('native.json'if external else 'base.json','stockSHA')]:assert dg(A/n)==q[h]
assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
if external:assert dg(A/'geometry-screen.json')==dg(B/'geometry-screen.json')==q['geometrySHA']
else:assert dg(A/'chute.json')==q['broadSHA']
o=read(A/('native.json'if external else 'base.json'));old=audit(o,'external-stock'if external else 'stock')
v=read(B/'native.json');r=audit(v,'hydration',o);broad=None
lock=P[k];assert seal(C)==lock['members'] and (C/'source').read_text().splitlines()==lock['sourceLines']
prior_r293=read(C/'result.json');pv=read(C/'native.json');assert prior_r293['source']=='9860b1944930b17bf220cc165407e2491a7a7808' and prior_r293['candidate']==audit(pv,'active',o)
assert (C/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
qlock=Q[k];assert seal(F)==qlock['members'] and (F/'source').read_text().splitlines()==qlock['sourceLines']
prior_r294=read(F/'result.json');fv=read(F/'native.json');assert prior_r294['source']=='bf55ff10037f1c8585c09df5fcbec2cb1787bb8e' and prior_r294['candidate']==audit(fv,'persistent',o)
assert (F/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
# Hypothesis only: derive expected comparison generically from real previous
# recorded physical events, not any map name and never from new outcomes.
def cap_age(e):
 return ((e['tick']//1200)%65535+1+65535-e['oldStamp'])%65535
r293_changed=[e for e in pv['r293Chutes'] if e['seedId'] is not None and cap_age(e)<4 and (e['upper']['rb']&15)>=6]
r294_changed=[e for e in fv['r293Chutes'] if e['scopeMineralAllowed'] and not e['scopePersistentlyLodged'] and (e['upper']['rb']&15)<6]
predicted=('R293',pv) if not r293_changed else ('R294',fv) if not r294_changed else (None,None)
def comparable(q):
 if q is None:return None
 return {k:x for k,x in q.items() if k!='r293Chutes'}
prediction={'priorR293ActualYoungSaturatedMoves':len(r293_changed),'priorR294ActualYoungUnsaturatedDenials':len(r294_changed),'predictedComparisonFromPriorPhysicalEvents':predicted[0], 'actualFullNonObserverRawEqualToPrediction':None if predicted[1] is None else comparable(v)==comparable(predicted[1]), 'actualDayCheckpointsEqualToPrediction':None if predicted[1] is None else v['days']==predicted[1]['days']}
if not external:
 b=read(A/'chute.json');broad=audit(b,'broad',o);prior=read(A/'result.json')
 for x,y in ((old,prior['base']),(broad,prior['chute'])):
  assert x['actualDirectSeeds']==y['direct'] and x['actualLifetimeTicks']==y['normalLifetimeTicks'] and x['G1']['germs']==y['trueGerm']
new=[x for x in v['r293Chutes']if x['seedId']is not None]
t=min((x['tick']for x in new),default=v['days'][-1]['tick']+1);n=sum(q['tick']<t for q in o['days'])
before_equal=o['days'][:n]==v['days'][:n]
a=dict(o);b=dict(v)
for x in (a,b):
 for extra in ('r235Chutes','r235FounderAge7','r293Chutes','r293FounderAge7','r292','untreated'):x.pop(extra,None)
raw_equal=a==b
# Observer is non-mutating; until a real committed first move original product branch is unchanged.
# If historical master differs beyond the covered observation, report it rather than invent equality.
result={'source':os.environ['GITHUB_SHA'],'key':k,'oldArchived':old,'previousBroadArchived':broad,'previousR293':prior_r293['candidate'],'previousR294':prior_r294['candidate'],'candidate':r,'preregisteredEventPredictionAndActualComparison':prediction,'actualFirstMove':min(new,key=lambda x:x['tick'],default=None),'completeDaysBeforeActualFirstMove':n,'rawCompleteDayPrefixEqual':before_equal,'wholeRawAfterRemovingObserversEqual':raw_equal,'archiveOpeningSHA':q['openingSHA'],'externalOldUnknownBroaderAndFounder7':external,'noDeployment':True}
(B/'result.json').write_text(json.dumps(result,indent=2,sort_keys=True)+'\n')
