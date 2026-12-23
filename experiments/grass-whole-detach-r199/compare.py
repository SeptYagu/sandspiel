from pathlib import Path
from hashlib import sha256
from collections import Counter,defaultdict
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
 return json.loads((p/fn).read_bytes()),h
guard,locked=load('r199-guard','guard.json')
assert guard['native'] and guard['exactPairs']==5 and guard['noTreatment']
assert [k['kind'] for k in guard['results']]==['DrySoilDownSlope','RetainedAlternateRoot','FungusRecast','RootTissueExhausted','OrganicMoved']
labs=('g300-s','w300-u','g450-a','w450-w','f0-g-s','f0-g-a')
known={'OrganicMoved','DrySoilDownSlope','OtherSoilMoved','FungusRecast','RootTissueEaten','RootTissueExhausted',
       'RootTissueExpired','RootTissueSeedSet','RootTissueLeafFall','RootTissueHazard','RootTissueOtherActual'}
cases=[]
for k in labs:
 f0=k.startswith('f0-')
 off,h0=load(f'r199-world-{k}-off','native.json')
 on,h1=load(f'r199-world-{k}-on','native.json')
 assert [off['arm'],on['arm']]==['off','on'] and off['wholeDetachTrace'] is None
 assert {n:v for n,v in off.items() if n not in ('arm','wholeDetachTrace')}=={n:v for n,v in on.items() if n not in ('arm','wholeDetachTrace')}
 assert on['case']==k and on['f0']==f0 and on['normalAge'] and len(on['checks'])==43
 assert h0['Cargo.lock']==h1['Cargo.lock']==locked['Cargo.lock']
 start=on['opening']['openingTick'];budget=[on['opening']['W'],on['opening']['N']]
 assert all(r[0]==d and r[1]==start+d*DAY and r[4]==budget for d,r in enumerate(on['checks']))
 own={p[0]:p[1:] for p in on['actualCohorts']}
 assert len(own)==len(on['actualCohorts']) and (not f0 or sum(p[0]==0 for p in own.values())==100)
 seeds={s[0]:s[1:] for s in on['actualDirectSeeds']}
 assert len(seeds)==len(on['actualDirectSeeds'])
 for j,(p,t,end) in seeds.items():
  assert p in own and own[p][0]==0 and p<j and own[p][1]<=t<=(own[p][2][0] if own[p][2] else start+42*DAY)
  if end:assert end[0]>=t
 z={int(i):v for i,v in on['wholeDetachTrace'].items()}
 expected={i for i,(g,b,e) in own.items() if e and e[1]=='Detached'}
 assert set(z)==expected,(k,len(z),len(expected),sorted(expected-set(z))[:10],sorted(set(z)-expected)[:10])
 groups=[dict(owners=0,ends=Counter(),wholeCauses=Counter(),age0to1=Counter(),ageAtLeast1=Counter(),liveLowerBoundDays=None) for _ in (0,1)]
 for i,(g,b,e) in own.items():
  assert g in (0,1)
  assert start<=b<=start+42*DAY
  if e:assert b<=e[0]<=start+42*DAY
  w=groups[g];w['owners']+=1;w['ends'][e[1] if e else 'censored']+=1
  if i not in z:continue
  x=z[i];assert (x['owner'],x['born'],x['tick'])==(i,b,e[0]) and x['bodyPartsBeforeCleanup']>0
  q=x['explanation'];assert q!='ContactValueInconsistency'
  if 'prior' in x:assert x['prior'][0]+8==x['tick']
  if q in known:
   assert x['contacts'] and all(c['category']==q and len(c['actualMovesOrRemovals'])==1 for c in x['contacts'])
   for c in x['contacts']:
    at,action,who=c['actualMovesOrRemovals'][0]
    assert x['prior'][0]<=at<=x['tick'] and action==q and c['oldBed'] in ('Soil','Organic')
    if q.startswith('RootTissue'):
     assert who==i and c['newBed'] in ('Soil','Organic') and not c['samePlantCell']
    else:assert who is None and c['samePlantCell'] and c['newBed'] not in ('Soil','Organic')
  w['wholeCauses'][q]+=1
  w['age0to1' if e[0]-b<DAY else 'ageAtLeast1'][q]+=1
 for g,w in enumerate(groups):
  t=[((e[0] if e else start+42*DAY)-b)/DAY for typ,b,e in own.values() if typ==g]
  if t:w['liveLowerBoundDays']=mean(t)
  assert sum(w['wholeCauses'].values())==w['ends']['Detached']
 cases.append(dict(case=k,controlled=f0,exactNativeStates=43,actualPrimarySeeds=len(seeds),original=groups[0],directDescendants=groups[1]))
qual={}
for name in sorted(known):
 found=[]
 for c in cases:
  if c['controlled']:continue
  by=c['original']['ageAtLeast1'];n=by[name]
  if n>=5 and n*10>=3*sum(by.values()):found.append(c['case'])
 if any('300' in k for k in found) and any('450' in k for k in found):qual[name]=found
r=dict(status='R199_LATER_WHOLE_CAUSE_WORTH_DEDUPLICATION' if qual else 'R199_NO_REPEATABLE_LATER_WHOLE_CAUSE',
  exactFrozenGuard=guard,scopeCandidates=qual,cases=cases,readOnly=True,noTreatment=True,noRelease=True)
out.write_text(json.dumps(r,sort_keys=True,indent=2)+'\n')
print(r['status'])
