"""Compare independently archived exact R210 baseline and new single-condition pairs."""
import sys,json,os
from pathlib import Path
from hashlib import sha256
from collections import defaultdict
case,inp,outp=sys.argv[1:];root=Path(inp);out=Path(outp);D=9600
CASES=('lake-s-default','lake-s-holdout','grass-u-default','grass-u-holdout')
def digest(p):return sha256(p.read_bytes()).hexdigest()
def load(p):return json.loads(p.read_bytes())
def save(p,x):p.write_text(json.dumps(x,sort_keys=True,indent=2)+'\n')
def manifest(p):
 m={}
 for s in (p/'evidence.sha256').read_text().splitlines():
  h,n=s.split('  ./',1);q=p/n
  assert n not in m and q.resolve().is_relative_to(p.resolve()) and q.is_file() and digest(q)==h
  m[n]=h
 return m
if case=='summary':
 rows=[]
 for tag in CASES:
  p=root/('r238-'+tag);m=manifest(p);assert 'result.json' in m and 'base.json' in m and 'braced.json' in m and 'release.json' in m
  r=load(p/'result.json');assert r['case']==tag and r['source']==os.environ['GITHUB_SHA'];rows.append(r)
 pos=[r for r in rows if r['positive']]
 stable=len(pos)>=2 and len({r['case'].split('-')[0] for r in pos})==2 and len([x for x in rows if x['regressions']])==0
 # A genuine causal improvement must also beat the exact retained R236 control in actual direct-daughter establishment.
 retention=all(sum(r['release'][k] for r in rows)>=sum(r['braced'][k] for r in rows) for k in ('direct','lateDirect','child7Food','trueGerm'))
 better=sum(r['release']['child7Food'] for r in rows)>sum(r['braced']['child7Food'] for r in rows)
 stable=stable and retention and better and sum(r['released']['release']['movedDirect'] for r in rows)>0
 status='ADVANCE_INDEPENDENT_NATURAL_MAPS' if stable else ('NO_TRUE_DIRECT_BRACED_GRAIN_RELEASED' if not any(r['released']['release']['movedDirect'] for r in rows) else 'PHYSICAL_BRACED_RELEASE_NOT_ADMITTED')
 save(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],status=status,confirmedPositiveCases=len(pos),rows=rows,notLIFE120=True,noDeployment=True));print(status);sys.exit()
assert case in CASES
m=manifest(root);assert 'native.json' in m and 'source' in m
assert (root/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
ref=load(root/'native.json');a=load(out/'base.json');b=load(out/'release.json');u=load(out/'braced.json')
prior=Path('.prior236');manifest(prior);assert (prior/'source').read_text().splitlines()[0]=='ae3c2de8ea3065a842ec75775a9ef216f7857b04'
profiles={}
for arm,world in [('base',a),('braced',u),('release',b)]:
 lanes=world.pop('r238Release')
 if arm!='release':
  old=load(prior/(arm+'.json'));old['r238Braces']=old.pop('r236Braces');old['r238FounderAge7']=old.pop('r236FounderAge7')
  assert old==world,('unaltered full archived actual native world, all braced events',arm)
  if arm=='base':assert lanes==[]
 br={v['seedId']:v for v in world['r238Braces'] if v['seedId'] is not None}
 S={v[0]:v for v in world['newRealDirectSeeds']};G={v[1]:v for v in world['realGerminatedDirectChildren']};seen=set()
 origins=[];exits={}
 for v in lanes:
  i=v['newSeed'];t=v['tick'];src=v['source'];gap=v['gap'];bed=v['bed'];c=v['substrate']
  assert i in br and i not in seen and br[i]['owner']==v['mother'] and br[i]['source']==src and br[i]['tick']==t and br[i]['upper']['species']==br[i]['lower']['species']=='Plant'
  seen.add(i);assert (arm=='release')==v['moved']
  assert abs(gap-src)==450 and bed//450==gap//450 and bed>=gap+2 and v['stamp']>0 and v['seed']['species']=='Seed'
  assert (c['species']=='Soil' and c['rb']>0 and c['ra']>0) or (c['species']=='Organic' and c['ra']&15 and c['ra']>>4)
  assert 3<=v['bedTemp']<=42 and 3<=v['landingTemp']<=42 and (v['finish'] is None or v['finish'][0]>=t)
  if i in S:
   assert S[i][1:]==[v['mother'],t,v['finish']];origins.append(i)
   if i in G:assert v['finish']==[G[i][2],'Germinated']
   f='Living' if v['finish'] is None else v['finish'][1];exits[f]=exits.get(f,0)+1
 profiles[arm]=dict(lanes=len(lanes),moved=sum(v['moved'] for v in lanes),direct=len(origins),movedDirect=len(origins) if arm=='release' else 0,directFates=exits,germ=sum(i in G for i in origins),root7=sum(bool(G[i][4] and G[i][4][0]) for i in origins if i in G),edible7=sum(bool(G[i][4] and G[i][4][1]) for i in origins if i in G))
a_events=a.pop('r238Braces');a_roots=a.pop('r238FounderAge7')
u_events=u.pop('r238Braces');u_roots=u.pop('r238FounderAge7')
b_events=b.pop('r238Braces');b_roots=b.pop('r238FounderAge7')
assert a==ref,'all 57 original native historical full states and original lineage must be unchanged'
assert a['untreated'] and not b['untreated'] and a['normalAge'] and b['normalAge']
assert a['case']+'-'+a['arm']==case==b['case']+'-'+b['arm']
for k in ['opening','budget','initialSeeds','identicalBrushPlacementSHA']:
 if k=='initialSeeds':
  assert [r[:2] for r in a[k]]==[r[:2] for r in b[k]]
 else:assert a[k]==b[k]
assert a['days'][0]==b['days'][0]
def audit(x,ev,own,changed):
 days=x['days'];assert len(days)==57
 for i,r in enumerate(days):
  assert r['day']==i and r['tick']==days[0]['tick']+i*D and r['budget']==x['budget']
  assert [sum(r['water']),sum(r['minerals'])]==x['budget']
 orig=x['initialSeeds'];parents=x['originalParents'];seeds=x['newRealDirectSeeds'];children=x['realGerminatedDirectChildren']
 assert len(orig)==100 and len({e[0] for e in orig})==100
 assert len(parents)==len({e[1] for e in parents}) and len(parents)==len({e[0] for e in parents}) and len(parents)<=100
 om={e[0]:e for e in orig};pm={e[0]:e for e in parents};sm={e[0]:e for e in seeds}
 assert all(om[r[1]][2]==[r[2],'Germinated'] for r in parents) and len(sm)==len(seeds) and not set(om)&set(sm)
 assert all(r[1] in pm and pm[r[1]][2]<=r[2] and (pm[r[1]][3] is None or pm[r[1]][3][0]>=r[2]) for r in seeds)
 assert len({r[0] for r in children})==len(children)
 assert all(sm[e[1]][3]==[e[2],'Germinated'] for e in children)
 for r in children:
  if r[4]:
   root,food,t=r[4];assert (not food or root) and 7*D<=t-r[2]<8*D
 for i,t in own.items():
  root,food,step=t;assert int(i) in pm and (not food or root) and 7*D<=step-pm[int(i)][2]<8*D
  assert not pm[int(i)][3] or step<pm[int(i)][3][0]
 childmap={r[0]:r for r in children}
 assert len(childmap)==len(children)
 altered=[];relevant=[];newSeeds=set();origOwners=set();capCounts=defaultdict(int)
 for v in ev:
  t=v['tick'];owner=v['owner'];z=v['source'];cap=v['upper']['species'];seed=v['seedId']
  assert days[0]['tick']<=t<=days[-1]['tick'] and t-v['parentBirth']>=7*D
  assert cap=='Plant' and v['lower']['species']=='Plant' and v['gapCell']['species']=='Empty'
  assert abs(z-v['gap'])==450 and 0<=v['seedW']<=15 and 0<=v['seedN']<=15 and 0<v['seedE']<=30
  # Independently reconstruct connected components of actual ring neighbors, excluding the spent organ.
  mask=v['mask'];roots=v['roots'];air=v['air'];assert len(roots)==9 and all(isinstance(n,int) and 0<=n<=7 for n in roots)
  assert all(mask&(1<<n) for n in (1,7)) and not mask&(1<<4) and air in (1,2,3)
  assert not ((air&1 and mask&(1<<3)) or (air&2 and mask&(1<<5)))
  cells={n for n in range(9) if mask&(1<<n)};adj=cells&{1,3,5,7};parts=[]
  while cells:
   st=[cells.pop()];seen=set(st)
   while st:
    n=st.pop()
    for p in list(cells):
     if abs(n%3-p%3)+abs(n//3-p//3)==1:cells.remove(p);st.append(p);seen.add(p)
   if seen&adj:parts.append(seen)
  assert (len(parts)==1 and not roots[4]) or all(any(roots[n] for n in part) for part in parts)
  assert v['upperId'] is not None and v['lowerId'] is not None
  capCounts['formerlyGroundedPieces' if all(any(roots[n] for n in part) for part in parts) else 'localBypass']+=1
  capCounts['sameOwnerCanopy' if v['upperId']==owner else 'otherOwnerCanopy']+=1
  assert (seed is not None)==changed
  if seed is None:continue
  assert seed not in newSeeds;newSeeds.add(seed);altered.append(v)
  if owner in pm:
   assert v['parentBirth']==pm[owner][2] and sm[seed][1:3]==[owner,t];origOwners.add(owner);relevant.append(v)
 assert len(relevant)==len(set(sm)&newSeeds)
 daughter_ids={e[1] for e in children if e[1] in newSeeds}
 late7_seeds={e[1] for e in children if e[1] in newSeeds and e[4] and e[4][1]}
 end=len([r for r in parents if r[3] is not None]);lifetime=sum((r[3][0] if r[3] else days[-1]['tick'])-r[2] for r in parents)
 births_by_parent=defaultdict(int)
 for r in seeds:births_by_parent[r[1]]+=1
 return dict(n=len(parents),complete=end,normalLifetimeTicks=lifetime,meanNormalDays=lifetime/max(len(parents),1)/D,direct=len(seeds),targetTrue=len(parents)==100 and end==100 and len(seeds)>=1000,own10=sum(v>=10 for v in births_by_parent.values()),trueGerm=len(children),own7Food=sum(bool(t[1]) for t in own.values()),child7Food=sum(bool(r[4] and r[4][1]) for r in children),
  lateDirect=sum(r[2]-pm[r[1]][2]>=7*D for r in seeds),
  braceds=len(ev),changedHeads=len(altered),relevantHeads=len(relevant),originalOwners=len(origOwners),physicalCaps=dict(capCounts),newSeedGerminated=len(daughter_ids),newSeedDaughtersEdibleAt7=len(late7_seeds),
  relevantSeedEvents=[[v['owner'],v['seedId'],v['tick']] for v in relevant],
  windows={f'{lo}-{hi}':dict(grassMeals=sum(days[hi]['typedMeals'][:2])-sum(days[lo-1]['typedMeals'][:2]),miteBirth=days[hi]['miteBirths']-days[lo-1]['miteBirths'],**{key:sum(v[key] for v in days[lo:hi+1]) for key in ('foliage','fungi','wetFertileSurface')}) for lo,hi in [(15,28),(29,42),(43,56),(15,56)]})
old,new=audit(a,a_events,a_roots,False),audit(b,b_events,b_roots,True)
intermediate=audit(u,u_events,u_roots,True)
warn=[]
if new['n']!=100 or new['complete']!=100 or old['n']!=100 or old['complete']!=100:
 warn.append(['incompleteNormalCohort',[old['n'],old['complete']],[new['n'],new['complete']]])
for key in ('direct','trueGerm','own7Food','child7Food','normalLifetimeTicks'):
 if new[key]<old[key]:warn.append([key,old[key],new[key]])
for w,C in old['windows'].items():
 for k,o in C.items():
  n=new['windows'][w][k]
  if (k in ('grassMeals','miteBirth') and n<o) or (k not in ('grassMeals','miteBirth') and n*5<4*o and o-n>32):warn.append([w,k,o,n])
# Keep all payment-level and population-level gains explicit, regardless of eligibility.
result=dict(case=case,source=os.environ['GITHUB_SHA'],archivedR210NativeSha=m['native.json'],base=old,braced=intermediate,release=new,released=profiles,regressions=warn,positive=new['direct']>old['direct'] and new['lateDirect']>old['lateDirect'] and new['relevantHeads']>0 and profiles['release']['movedDirect']>0 and not warn)
save(out/'result.json',result)
print(json.dumps({**result,**{k:{p:v for p,v in result[k].items() if p!='relevantSeedEvents'} for k in ('base','braced','release')}}))
