from pathlib import Path
from hashlib import sha256
from collections import Counter, defaultdict
import json, os, sys
base,out=map(Path, sys.argv[1:])
sha=lambda b:sha256(b).hexdigest()
DAY=9600
NAMES={1:'noDirectBed',2:'noBedWater',3:'noBedMineral',4:'nonReadyTemperature',5:'deepCover'}
def load(sub,filename):
 d=base/sub
 assert (d/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 led={}
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,f=line.split('  ./',1)
  assert f not in led and '/' not in f and sha((d/f).read_bytes())==h
  led[f]=h
 assert set(led)=={x.name for x in d.iterdir() if x.is_file()}-{'evidence.sha256'}
 return json.loads((d/filename).read_bytes()),led
guard,lock=load('r161-guard','guard.json')
assert guard['native'] and guard['exactPairs']==5 and guard['noTreatment']
maps=[]
for label in ['g300-s','w300-u','g450-a','w450-w']:
 pair=[]
 for f in ('off','on'):
  r,h=load('r161-world-'+label+'-'+f,'native.json')
  assert h['Cargo.lock']==lock['Cargo.lock'] and r['case']==label and r['arm']==f and r['normalAge']
  assert len(r['checks'])==43 and all(c[4]==r['checks'][0][4] and c[0]==i for i,c in enumerate(r['checks']))
  pair.append(r)
 stock,read=pair
 assert stock['trace'] is None and {k:v for k,v in stock.items() if k not in ('arm','trace')}=={k:v for k,v in read.items() if k not in ('arm','trace')}
 src={v['id']:v for v in read['trueBodies']}
 assert len(src)==len(read['trueBodies'])
 tape={v['id']:v for v in read['trace']}
 assert len(tape)==len(read['trace']) and set(tape)<=set(src)
 check_by_seed={b[1]:b for b in read['livingAtSevenDays']}
 assert len(check_by_seed)==len(read['livingAtSevenDays']) and set(check_by_seed)<=set(src)
 assert all(b[4] or not b[5] for b in check_by_seed.values())
 start=read['checks'][0][1]
 fates=Counter();single=defaultdict(list);by_mother=defaultdict(set);risks=Counter();in_scope=0
 for n,b in src.items():
  birth=b['born']; mother=b['parent']; end=b['finish']; g=b['germ']
  assert birth>=start and mother<n
  if g is not None:
   assert g[0]>n and g[1]>=birth and end==[g[1],'Germinated']
  else:
   assert end is None or end[1]!='Germinated'
  if birth>start+28*DAY: continue
  in_scope+=1
  if g is not None and g[1]<birth+7*DAY:
   p=check_by_seed.get(n)
   fates['paidGermWithin7']+=1
   if p is not None:
    assert p[0]==g[0] and p[2]==g[1] and 7*DAY<=p[3]-p[2]<8*DAY
   if p is not None and p[5]:fates['rootedEdibleAt7AfterGerm']+=1
   elif p is not None and p[4]:fates['rootedNonEdibleAt7AfterGerm']+=1
   elif g[2] and g[2][0]<g[1]+7*DAY:fates['actualTerminalBefore7AfterGerm']+=1
   else:fates['noConservativeRootAt7AfterGerm']+=1
  elif g is not None:fates['laterPaidGerm']+=1
  elif end is None:fates['stillSeedAt42']+=1
  else:fates['nativeSeedTerminal:'+end[1]]+=1

  q=tape.get(n)
  if not q:risks['noInstrumentedStockPhase']+=1;continue
  assert len(q['gate'])==9 and len(q['only'])==8 and len(q['paths'])==3
  assert sum(q['gate'])==sum(q['paths'])
  assert sum(q['gate'][:8])==sum(q['only'])+q['overlap']+q['gate'][0]
  if q['firstReady'] is not None:risks['sawRealReadyPhase']+=1;continue
  if q['paths'][2]:
   risks['closedBankObservedWithoutReady']+=1
   continue
  only=[i for i,c in enumerate(q['only']) if c]
  early_end=end is not None and end[0]<birth+7*DAY
  observed_risk=q['first'] is not None and (early_end or q['last']>=6*DAY)
  if q['overlap'] or len(only)!=1 or only[0] not in NAMES or not observed_risk:
   risks['mixedOtherOrUncoveredRisk']+=1;continue
  k=NAMES[only[0]]
  # Report actual sufficient exposure, not a causal claim or predicted germination.
  single[k].append(n);by_mother[k].add(mother)
 admissible={k:[len(n),len(by_mother[k])] for k,n in single.items() if len(n)>=8 and len(by_mother[k])>=5}
 maps.append(dict(case=label,opening=read['opening'],trueDirectAny=len(src),trueDirectPrimary=in_scope,states=43,
   observedFates=dict(fates),realReadScope=dict(risks),soleHardGroup={k:[len(s),len(by_mother[k])] for k,s in single.items()},possibleProbeGroups=admissible))
cl=Counter(k for m in maps for k in m['possibleProbeGroups'])
passed=sorted(k for k,n in cl.items() if n>=3)
r=dict(status='R161_PROSPECTIVE_PHYSICAL_TARGET_ONLY' if passed else 'R161_NO_REPRODUCIBLE_SINGLE_SEED_CONSTRAINT',
  pairExact=True,gameRulesUnchanged=True,causalOrReleaseEvidence=False,witnessedGroups=passed,maps=maps,guard=guard)
out.write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
print(r['status'])
sys.exit(0 if passed else 2)
