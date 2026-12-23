from pathlib import Path
from hashlib import sha256
from collections import Counter
import json, os, sys
base,out=map(Path,sys.argv[1:])
def sha(b):return sha256(b).hexdigest()
def load(path,fn):
 p=base/path
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 d={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1)
  assert '/' not in n and n not in d and sha((p/n).read_bytes())==h
  d[n]=h
 assert set(d)=={f.name for f in p.iterdir() if f.is_file()}-{'evidence.sha256'}
 return json.loads((p/fn).read_bytes()),d
native,lock=load('r162-guard','guard.json')
assert native['native'] and native['exactPairs']==3 and native['noTreatment']
cases=[]
for label in ('g300-s','w300-u','g450-a','w450-w'):
 arms=[]
 for flag in ('off','on'):
  a,h=load(f'r162-world-{label}-{flag}','native.json')
  assert a['case']==label and a['arm']==flag and a['normalAge'] and len(a['checks'])==43
  assert h['Cargo.lock']==lock['Cargo.lock'] and all(v[4]==a['checks'][0][4] and v[0]==j for j,v in enumerate(a['checks']))
  arms.append(a)
 gold,on=arms
 assert gold['trace'] is None and {k:v for k,v in gold.items() if k not in ('arm','trace')}=={k:v for k,v in on.items() if k not in ('arm','trace')}
 s={v[0]:v for v in on['trueGerminants']}
 assert len(s)==len(on['trueGerminants'])
 start=on['checks'][0][1]
 annotated={b['child']:b for b in on['trace'] if b['birth']<=start+28*9600}
 assert set(annotated)<=set(s)
 kinds=Counter();scopes=Counter();roots=set();early=set();strict=[];stable_return=0
 for child,b in annotated.items():
  ident,grain,mother,birth,terminal=s[child]
  assert (grain,mother,birth,terminal)==(b['grain'],b['mother'],b['birth'],b['actualTerminal'])
  assert b['viaOrdinaryVisible'] and b['paid'][0] in (0,1) and b['paid'][1] in (0,1)
  if terminal is None or terminal[1]!='Detached' or terminal[0]>birth+120:continue
  early.add(child)
  assert b['firstAllDisconnected']==terminal[0]
  scopes[b['bedBefore']['species']]+=1
  if b['originalSiteTrueBedReturned'] is not None:
   recovered=b['originalSiteTrueBedReturned'][0]
   assert terminal[0]<recovered<=terminal[0]+120
   stable_return+=1
  causal=[m for m in b['movements'] if 0<=terminal[0]-m['tick']<=8 and m['src'] in b['ownContactsAtLastRoot']]
  primary=[m for m in causal if m['kind']=='dryDiagonalSoil' and m['paidBed'] and m['oldDirectBelow'] not in ('Empty','Water','Steam','Cloud','Fungus',None)
     and m['beforeParticle']['species']=='Soil' and m['beforeParticle']['rb']==0 and m['targetBefore']['species']=='Empty'
     and m['sourceAfter']['species']=='Empty' and not m['swap'] and m['dy']==1 and abs(m['dx'])==1]
  if (primary and b['paid'][0]==1 and b['bedBefore']['species']=='Soil' and b['bedBefore']['rb']==1 and b['bedAfter']['rb']==0
      and b['ownContactsAtLastRoot']==[b['paidBed']]):
   strict.append(child);roots.add(mother);kinds['verifiedPaidSoilDrySlide']+=1
  elif causal:
   k=sorted({m['kind'] for m in causal})
   kinds['otherMaterialWitness:'+','.join(k)]+=1
  else:kinds['lastAnchorTransitionUnresolved']+=1
 all_early=sum(1 for _,_,_,born,end in s.values() if end and end[1]=='Detached' and end[0]<=born+120)
 cases.append(dict(case=label,normalOriginalGerminants=len(s),earlyDetachedAllRoutes=all_early,
     observedNormalDirectGerminants=len(annotated),earlyDirectDetached=len(early),materialAtBirth=dict(scopes),eventClassification=dict(kinds),
     strictDryPaidSlide=[len(strict),len(roots)],strictBodyIds=strict,physicallyReappearingWarmContact=stable_return,
     exactNativeStates=43,prospectiveTarget=len(strict)>=8 and len(roots)>=5))
passed=sum(x['prospectiveTarget'] for x in cases)
r=dict(status='R162_PAID_DRY_SLIDE_WORTH_CAUSAL_PROBE' if passed>=3 else 'R162_PAID_DRY_SLIDE_NO_ORDINARY_SCOPE',
  qualified=passed,noTreatment=True,noRelease=True,guard=native,cases=cases)
out.write_text(json.dumps(r,sort_keys=True,indent=2)+'\n')
print(r['status'])
sys.exit(0 if passed>=3 else 2)
