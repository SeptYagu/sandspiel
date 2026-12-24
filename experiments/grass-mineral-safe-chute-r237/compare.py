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
  p=root/('r237-'+tag);m=manifest(p);assert 'result.json' in m and 'base.json' in m and 'chute.json' in m and 'unfiltered.json' in m
  r=load(p/'result.json');assert r['case']==tag and r['source']==os.environ['GITHUB_SHA'];rows.append(r)
 pos=[r for r in rows if r['positive']]
 stable=len(pos)>=2 and len({r['case'].split('-')[0] for r in pos})==2 and len([x for x in rows if x['regressions']])==0
 status='ADVANCE_INDEPENDENT_NATURAL_MAPS' if stable else ('NO_RELEVANT_MINERAL_SAFE_RELEASE' if not any(r['chute']['relevantHeads'] for r in rows) else 'MINERAL_SAFE_RELEASE_NOT_ADMITTED')
 save(out/'summary.json',dict(source=os.environ['GITHUB_SHA'],status=status,confirmedPositiveCases=len(pos),rows=rows,notLIFE120=True,noDeployment=True));print(status);sys.exit()
assert case in CASES
m=manifest(root);assert 'native.json' in m and 'source' in m
assert (root/'source').read_text().splitlines()[0]=='682eb0e396ea8cbeb9fe4e0112adeb4a33de9a97'
ref=load(root/'native.json');a=load(out/'base.json');b=load(out/'chute.json');u=load(out/'unfiltered.json')
prior=Path('.prior235');manifest(prior)
assert (prior/'source').read_text().splitlines()[0]=='1975b13674edbfb9a211cabc169af5910c6b5375'
evidence={}
for nm,x in [('base',a),('unfiltered',u),('chute',b)]:
 q=x.pop('r237MineralEvidence');evidence[nm]=q
 if nm!='chute':
  old=load(prior/('base.json' if nm=='base' else 'chute.json'))
  old['r237Chutes']=old.pop('r235Chutes');old['r237FounderAge7']=old.pop('r235FounderAge7')
  assert x==old,('unaltered full native historical state, all old cap receipts and exact family records',nm)
 for v in q['lanes']:
  t,k,src,air,bed,c,seeds,needs,protected=v
  assert abs(src-air)==450 and air//450==bed//450 and bed>=air+2 and needs==int((seeds>>4)<14)
  n=c['ra'] if c['species']=='Soil' else c['ra']>>4
  assert c['species'] in ('Soil','Organic') and n>=1 and protected==(n>needs)
 if nm=='chute':
  for e in x['r237Chutes']:
   c=e['bedCell'];n=c['ra'] if c['species']=='Soil' else c['ra']>>4
   assert n>int((e['upper']['rb']>>4)<14)
 source_by_id={i['oldId']:i for i in x['r237Chutes'] if i['seedId'] is not None}
 assert len({v[1] for v in q['paid']})==len(q['paid'])
 for t,k,i,j,expect,when,kind,w,n,dw,dn in q['paid']:
  assert k in source_by_id and t>=when and j==i+1 and kind in ('Soil','Organic') and dw in (0,1) and dn in (0,1) and n>=0 and w>=0
  old=source_by_id[k];assert old['bed']==expect and old['tick']==when and old['oldFinish']==[t,'Germinated']
 assert sorted(q[1] for q in q['paid'])==sorted(k for k,x in source_by_id.items() if x['oldFinish'] and x['oldFinish'][1]=='Germinated')
u_events=u.pop('r237Chutes');u_roots=u.pop('r237FounderAge7')
a_events=a.pop('r237Chutes');a_roots=a.pop('r237FounderAge7')
b_events=b.pop('r237Chutes');b_roots=b.pop('r237FounderAge7')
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
  assert days[0]['tick']<=t<=days[-1]['tick'] and t>=v['parentBirth'] and t>v['oldBirth']
  assert cap=='Seed' and v['lower']['species']=='Plant' and v['gapCell']['species']=='Empty'
  assert abs((z-1)-v['gap'])==450 and 0<=v['seedW']<=15 and 0<=v['seedN']<=15 and 0<v['seedE']<=30
  bed=v['bedCell'];delta=v['bed']-v['gap'];assert v['bed']//450==v['gap']//450 and delta>=2
  assert 3<=v['bedTemp']<=42 and 3<=v['landingTemp']<=42
  assert (bed['species']=='Soil' and bed['ra']>0 and bed['rb']>0) or (bed['species']=='Organic' and bed['ra']&15 and bed['ra']>>4)
  assert v['oldStamp']>0 and (v['oldFinish'] is None or v['oldFinish'][0]>=t)
  if v['oldId'] in sm:assert [v['oldParent'],v['oldBirth'],v['oldFinish']]==sm[v['oldId']][1:] and not v['oldArrival']
  capCounts[cap]+=1
  assert (seed is not None)==changed
  if seed is None:continue
  assert seed!=v['oldId'] and (v.get('newFinish') is None or v['newFinish'][0]>=t)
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
  uniqueOldSeeds=len({v['oldId'] for v in ev}),oldSeedFates={k:sum(q==k for q in {v['oldId']:('Living' if v['oldFinish'] is None else v['oldFinish'][1]) for v in ev}.values()) for k in sorted({('Living' if v['oldFinish'] is None else v['oldFinish'][1]) for v in ev})},oldFromSameMother=sum(v['owner']==v['oldParent'] for v in ev),chutes=len(ev),changedHeads=len(altered),relevantHeads=len(relevant),originalOwners=len(origOwners),physicalCaps=dict(capCounts),newSeedGerminated=len(daughter_ids),newSeedDaughtersEdibleAt7=len(late7_seeds),
  relevantSeedEvents=[[v['owner'],v['seedId'],v['tick']] for v in relevant],
  windows={f'{lo}-{hi}':dict(grassMeals=sum(days[hi]['typedMeals'][:2])-sum(days[lo-1]['typedMeals'][:2]),miteBirth=days[hi]['miteBirths']-days[lo-1]['miteBirths'],**{key:sum(v[key] for v in days[lo:hi+1]) for key in ('foliage','fungi','wetFertileSurface')}) for lo,hi in [(15,28),(29,42),(43,56),(15,56)]})
old,new=audit(a,a_events,a_roots,False),audit(b,b_events,b_roots,True)
wide=audit(u,u_events,u_roots,True)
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
profiles={}
for arm,q in evidence.items():
 lanes=q['lanes'];paid=q['paid']
 profiles[arm]=dict(checks=len(lanes),originalCapIDs=len({v[1] for v in lanes}),lastN=sum(not v[-1] for v in lanes),paidGerms=len(paid),actualLandingSameBed=sum(v[3]==v[4] for v in paid),actuallySpentLastN=sum(v[8]==0 and v[10]==1 for v in paid),actuallySpentLastW=sum(v[7]==0 and v[9]==1 for v in paid))
result=dict(case=case,unfiltered=wide,receipts=profiles,source=os.environ['GITHUB_SHA'],archivedR210NativeSha=m['native.json'],base=old,chute=new,regressions=warn,positive=new['direct']>old['direct'] and new['lateDirect']>old['lateDirect'] and new['relevantHeads']>0 and not warn)
save(out/'result.json',result)
print(json.dumps({**result,**{k:{p:v for p,v in result[k].items() if p!='relevantSeedEvents'} for k in ('base','chute')}}))
