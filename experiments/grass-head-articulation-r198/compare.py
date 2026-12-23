from pathlib import Path
from hashlib import sha256
from collections import Counter
from statistics import mean
import json, os, sys
base,out=map(Path,sys.argv[1:]);DAY=9600
def sha(b):return sha256(b).hexdigest()
def load(path,fn):
 p=base/path
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 h={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  digest,n=line.split('  ./',1)
  assert '/' not in n and n not in h and sha((p/n).read_bytes())==digest
  h[n]=digest
 assert set(h)=={f.name for f in p.iterdir() if f.is_file()}-{'evidence.sha256'}
 a=json.loads((p/fn).read_bytes())
 return a,h
guard,locked=load('r198-guard','guard.json')
assert guard['native'] and guard['exactPairs']==6 and guard['noTreatment']
labs=('g300-s','w300-u','g450-a','w450-w','f0-g-s','f0-g-a')
cases=[]
for k in labs:
 f0=k.startswith('f0-')
 off,h0=load(f'r198-world-{k}-off','native.json')
 on,h1=load(f'r198-world-{k}-on','native.json')
 assert [off['arm'],on['arm']]==['off','on'] and off['trace'] is None
 assert {n:v for n,v in off.items() if n not in ('arm','trace')}=={n:v for n,v in on.items() if n not in ('arm','trace')}
 assert on['case']==k and on['f0']==f0 and on['normalAge'] and len(on['checks'])==43
 assert h0['Cargo.lock']==h1['Cargo.lock']==locked['Cargo.lock']
 start=on['opening']['openingTick'];budget=[on['opening']['W'],on['opening']['N']]
 assert all(r[0]==d and r[1]==start+d*DAY and r[4]==budget for d,r in enumerate(on['checks']))
 own={p[0]:p[1:] for p in on['actualOriginalOwners']}
 assert len(own)==len(on['actualOriginalOwners']) and (not f0 or len(own)==100)
 seeds={s[0]:s[1:] for s in on['actualDirectSeeds']}
 assert len(seeds)==len(on['actualDirectSeeds'])
 for j,(p,t,end) in seeds.items():
  assert p in own and p<j and own[p][0]<=t<=(own[p][1][0] if own[p][1] else start+42*DAY)
  if end:assert end[0]>=t
 events=on['trace']['events']; ids=set();strict_heads=set()
 local=set();others=set();birthm=set()
 wide_zone=set();physical_seen=set();ordinary_others_died=set()
 lower=Counter();sides=Counter();failure=Counter()
 for e in events:
  q,z,m=e['seed'],e['tick'],e['mother']
  assert q not in ids and seeds[q][:2]==[m,z] and e['lower']==e['site']+1
  ids.add(q)
  lower[e['lowerWithoutHead']]+=1
  sides.update(a[1] for a in e['sideWithoutHead'])
  zones={int(s):o for s,o in e['possibleRealPieces'].items()}
  if zones:
   assert e['lowerWithoutHead']=='rooted' and e['lowerOwner']==m and any(a[1]=='closedUnrooted' for a in e['sideWithoutHead'])
   wide_zone.add(q)
  for v in e['actualDetachedNext']:
   assert v['tick']==z+8 and zones[v['site']]==v['owner'] and 0<=v['W']<=6 and 1<=v['N']<=15
   vkey=(v['tick'],v['site'],v['owner'])
   assert vkey not in physical_seen
   physical_seen.add(vkey)
   if not (v['stillSameSeed'] and v['stillOwnLowerRoot']):
    failure[('sameSeed' if v['stillSameSeed'] else 'missingSeed')+('+ownRoot' if v['stillOwnLowerRoot'] else '+missingRoot')]+=1
    continue
   strict_heads.add(q)
   if v['owner']==m:
    local.add(vkey);birthm.add(m)
   else:
    others.add(vkey)
    if v['owner'] in own and own[v['owner']][1]==[v['tick'],'Detached']:ordinary_others_died.add(v['owner'])
 assert set(z for z in strict_heads)<=wide_zone
 outcome=Counter(e[1] if e else 'censored' for _,e in own.values())
 qualifies=len(birthm)>=5 and len(local)>=10 and len(strict_heads)*10>=len(events)
 cases.append(dict(case=k,f0=f0,trueNormalOwnerCount=len(own),ended=len(own)-outcome['censored'],originalEndCauses=dict(outcome),
  observedMeanLowerBoundTicks=mean((e[0] if e else start+42*DAY)-t for t,e in own.values()) if own else None,
  actualAllDirectSeeds=len(seeds),terminalActual=len(events),lowerWithoutHead=dict(lower),sideWithoutHead=dict(sides),
  actualHeadWithMirroredOpportunity=len(wide_zone),actualHeadsWithStockNextCut=len(strict_heads),
  distinctSameMotherCuts=len(birthm),actualOwnLostTissue=len(local),actualOtherLostTissue=len(others),
  timedWholeOtherOriginalOwnerDetached=len(ordinary_others_died),remainingAmbiguous=on['trace']['ambiguous'],
  lostSeedOrAnchorNotAttributed=dict(failure),exactNativeStates=43,qualifies=qualifies))
qualified=[c['case'] for c in cases if c['qualifies']]
worth=any('300' in c for c in qualified) and any('450' in c for c in qualified)
report=dict(status='R198_NATIVE_CUT_WORTH_CAUSAL_PROBE' if worth else 'R198_NO_BROAD_ACTUAL_HEAD_CUT',qualified=qualified,
  guard=guard,noTreatment=True,noRelease=True,notes='real next-tick same-cell and owner disconnection, not repaired survival',cases=cases)
out.write_text(json.dumps(report,sort_keys=True,indent=2)+'\n')
print(report['status'])
