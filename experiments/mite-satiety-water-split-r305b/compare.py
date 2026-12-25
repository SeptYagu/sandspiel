"""Actual dry/wet sated movement split vs immutable R304 and broad R305."""
from pathlib import Path
import json,sys,os
P=Path(__file__).resolve().parent;SOURCE=os.environ['GITHUB_SHA'];OLD='06ddcee7a649600a66b5cbfbb3e7240f9bbc03eb';OLD_PARENT='2cdffc9cd321fa7be492e7cda9de76e2e0c30bd8';BROAD='4271dab6f71a0ff4cf290871c4341c07c38832aa';BROAD_PARENT='f2931d0f528e4616ba35dfd437daa69d44c6420a'
oldscript=P.parent/'mite-sated-pursuit-r305'/'compare.py';sys.path.insert(0,str(oldscript.parent));c={'__file__':str(oldscript)};s=oldscript.read_text();exec(compile(s[:s.index('\nkey=sys.argv[1]')],str(oldscript),'exec'),c)
read=lambda p:json.loads(p.read_bytes());seal=c['seal'];metrics=c['metrics'];quarter=c['quarter'];app=c['app'];actual_saved=c['actual_saved'];audit_mature=c['audit_mature'];audit_sated=c['audit_sated'];L=read(P/'prior-lock.json')
BUCKET={'dry':1,'wet':2}
def audit_split(v,arm):
 s=audit_sated(v);r=v['r305b'];assert r['arm']==BUCKET[arm]
 n=s['actualSatedFoodTargetsSuppressedNotMeals'];dry=s['actualSatedAndDry'];w=r['actualReachableWaterTarget'];wander=r['actualUntargetedWanderFallback']
 assert 0<=w<=n and 0<=wander<=n and w+wander==n
 if arm=='dry':assert dry==n
 else:assert dry==0 and w==0
 return r
def audit_all(v,r):
 a=app(v);assert r['candidate']==metrics(v)and r['actualQuarter']==quarter(v)and r['actualAppetite']==a and r['actualGrazing']==actual_saved(v,a)and r['actualMaturePriority']==audit_mature(v)
key=sys.argv[1]
if key=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[];binary=None
 for arm in BUCKET:
  for k in L['R304']:
   d=A/('r305b-field-'+arm+'-'+k);seal(d);r=read(d/'result.json');v=read(d/'native.json');assert(r['source'],r['key'],r['arm'])==(SOURCE,k,arm)
   audit_all(v,r);assert r['actualSatedMovement']==audit_sated(v)and r['actualWaterFallback']==audit_split(v,arm)
   sig=(d/'binary.sha256').read_bytes();binary=sig if binary is None else binary;assert sig==binary;rows.append(r)
 (B/'summary.json').write_text(json.dumps({'source':SOURCE,'originalR304':OLD,'broadR305':BROAD,'actualNewNativeFields':12,'oldNativeFieldsNotRepeated':12,'oneActualNativeBinarySHA':binary.decode().strip(),'normalAgeTrueResources':True,'noDeployment':True,'results':rows},indent=2,sort_keys=True)+'\n');sys.exit()
arm=sys.argv[2];assert arm in BUCKET
A,B,C=map(Path,sys.argv[3:])
oldlock=L['R304'][key];broadlock=L['R305'][key]
assert seal(A)==oldlock['members']and(A/'source').read_text().splitlines()==oldlock['sourceLines']==[OLD,OLD_PARENT]
assert seal(B)==broadlock['members']and(B/'source').read_text().splitlines()==broadlock['sourceLines']==[BROAD,BROAD_PARENT]
for name in ['opening.json']+(['geometry-screen.json']if key.startswith('external-')else[]):
 assert (A/name).read_bytes()==(B/name).read_bytes()==(C/name).read_bytes()
o=read(A/'native.json');old=read(A/'result.json');b=read(B/'native.json');broad=read(B/'result.json');v=read(C/'native.json')
assert old['source']==OLD and broad['source']==BROAD and old['key']==broad['key']==key
audit_all(o,old);audit_all(b,broad);assert broad['previousR304']==old['candidate']and broad['actualSatedMovement']==audit_sated(b)
new=metrics(v);q=quarter(v);a=app(v);g=actual_saved(v,a);m=audit_mature(v);s=audit_sated(v);w=audit_split(v,arm)
for tag in('opening','budget','identicalBrushPlacementSHA'):assert o[tag]==b[tag]==v[tag]
assert o['days'][0]==b['days'][0]==v['days'][0]and [x[:2]for x in o['initialSeeds']]==[x[:2]for x in b['initialSeeds']]==[x[:2]for x in v['initialSeeds']]
first=s['actualExamples'][0]if s['actualExamples']else None;t=first['tick']if first else v['days'][-1]['tick']+1
before=sum(x['tick']<t for x in o['days']);assert v['days'][:before]==o['days'][:before]and v['r300']['days'][:before]==o['r300']['days'][:before]
if not first:
 newraw=dict(v);newraw.pop('r305');newraw.pop('r305b');assert newraw==o
out={'source':SOURCE,'key':key,'arm':arm,'previousR300':old['previousR300'],'previousR301Priority':old['previousR301Priority'],'previousR302':old['previousR302'],'previousR303':old['previousR303'],'previousR304':old['candidate'],'previousR305Broad':broad['candidate'],'previousR305BroadActualSatedMovement':broad['actualSatedMovement'],'previousR304ActualQuarter':old['actualQuarter'],'previousR304ActualGrazing':old['actualGrazing'],'previousR304ActualAppetite':old['actualAppetite'],'previousR304ActualMaturePriority':old['actualMaturePriority'],'candidate':new,'actualQuarter':q,'actualAppetite':a,'actualGrazing':g,'actualMaturePriority':m,'actualSatedMovement':s,'actualWaterFallback':w,'beforeFirstSatedTargetCompleteDayPrefix':before,'trueDirectSeedMeets1000':new['actualDirectSeeds']>=1000,'actualNoChangeWhenNoSatedTarget':first is None,'noDeployment':True}
(C/'result.json').write_text(json.dumps(out,indent=2,sort_keys=True)+'\n')
