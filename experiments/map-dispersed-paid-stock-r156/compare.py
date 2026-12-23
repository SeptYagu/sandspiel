from pathlib import Path
from hashlib import sha256
from collections import Counter
import os,json,math,sys
src,out=map(Path,sys.argv[1:])
cases=('g300-s','w300-u','g450-a','w450-s')
D=9600;CUT=42
def valid(folder,leaf):
 p=src/folder;key={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,n=line.split('  ./',1);assert n not in key and '/' not in n
  key[n]=h;assert sha256((p/n).read_bytes()).hexdigest()==h
 assert set(key)|{'evidence.sha256'}=={i.name for i in p.iterdir() if i.is_file()} and (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 assert key['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 return json.loads((p/leaf).read_bytes())
g=valid('r156-guard','geometry.json');assert g['sameWaterMinerals'] and g['v1Unchanged'] and len(g['results'])==48 and len(g['negative'])==2
assert all(x['noStartingSeeds']==x['desert']==0 for x in g['negative'])
fixed={k['label']:k['count'] for k in g['fixed']};assert set(fixed)==set(cases)
def lane(q):
 d=q['days'];m=q['opening']; T=q['start']; fates=q['openingSeedFates'];g1=q['actualOpeningSeedPlants'];offs=q['actualFurtherTrueSeeds']; durability=q['trueDescendantAge7Roots']
 assert q['normalAge'] and T==m['start'] and len(d)==50
 budget=d[0]['budget'];assert budget==[m['W'],m['N']]
 assert all(x['day']==i and x['tick']==T+D*i and x['budget']==budget and
       [sum(x['water']),sum(x['minerals'])]==budget for i,x in enumerate(d))
 assert d[0]['liquid']==m['Water']
 seeds={j:(tag,end) for j,tag,end in fates};assert len(seeds)==len(fates)==m['Seed']
 assert all(tag in (0,1) for tag,end in seeds.values())
 assert sum(tag for tag,end in seeds.values())==(len(m['added']) if q['arm']=='paid-start' else 0)
 initial_actual={}
 for j,i,x,b,end in g1:
   assert j not in initial_actual and i in seeds and (x,b)==(seeds[i][0],seeds[i][1][0])
   assert seeds[i][1][1]=='Germinated'
   initial_actual[j]=(i,x,b)
 later={}
 for j,p,opening,tag,t in offs:
   assert j not in later and j not in seeds and p in initial_actual
   assert (opening,tag)==initial_actual[p][:2] and initial_actual[p][2]<=t<=T+CUT*D
   later[j]=(p,opening,tag)
 assert d[CUT]['seedCountByOpeningClass']==[sum(r[2]==i for r in later.values()) for i in (0,1)]
 edible=[0,0];root=[0,0];seen=set()
 for j,i,p,opening,tag,b,t,e in durability:
   assert j not in seen and later[i]==(p,opening,tag) and 7*D<=t-b<8*D
   root[tag]+=1;edible[tag]+=int(e);seen.add(j)
 for g,k in enumerate(q['openingDay12Edible']):
   assert set(k)<=set(j for j,(c,end) in seeds.items() if c==g and end and end[1]=='Germinated')
 mks=[[b-a for a,b in zip(d[x-1]['meals'],d[x+6]['meals'])] for x in (1,8,15,22,29,36)]
 return dict(legacyStarts=sum(x[0]==0 for x in seeds.values()), additionalPaidStarts=sum(x[0]==1 for x in seeds.values()),
       legacyGerm=sum(x[1]==0 for x in initial_actual.values()),paidGerm=sum(x[1]==1 for x in initial_actual.values()),
       germD4Root=[len(k) for k in q['openingDay4Rooted']],openingDay12Edible=[len(k) for k in q['openingDay12Edible']],
       genuineNewSeeds=d[CUT]['seedCountByOpeningClass'],roots7=root,edible7=edible,
       grassEarly=sum(x['rootEdibleFoliage'] for x in d[1:15]),lateGrass=sum(x['rootEdibleFoliage'] for x in d[22:43]),
       lateFungi=sum(x['fungi'] for x in d[22:43]),lateMites=sum(x['mites'] for x in d[22:43]),
       lateFertile=sum(x['physicalFertileSurface'] for x in d[22:43]),lateLiquid=sum(x['liquid'] for x in d[22:43]),
       miteBirths=d[CUT]['miteChildren'],fungusBirths=d[CUT]['fungalChildren'],realMealsByWeek=mks,
       lateRealLeafMeals=sum(x[0] for x in mks[3:]))
def bad(a,b):return a-b>max(1,math.floor(a*0.20))
rows=[]
for case in cases:
 a=valid(f'r156-world-{case}-stock','native.json');b=valid(f'r156-world-{case}-paid-start','native.json')
 assert a['label']==b['label']==case and a['arm']=='stock' and b['arm']=='paid-start'
 x,y=a['opening'],b['opening']
 assert all(x[k]==y[k] for k in ('label','env','season','n','seed','start','evolution','W','N','Water',
                                'ShaHeat','soilStock0','stockCells','modifiedCells','added','v1Seeds'))
 assert x['Seed']+fixed[case]==y['Seed']
 assert x['nativeSoilStock']-y['nativeSoilStock']==fixed[case]
 assert x['stockCells']==x['ShaCells']!=y['ShaCells']==y['modifiedCells']
 old,new=lane(a),lane(b)
 breaks=[k for k in ('grassEarly','lateGrass','lateFungi','lateMites','lateFertile','lateLiquid','miteBirths','fungusBirths') if bad(old[k],new[k])]
 if bad(old['openingDay12Edible'][0],new['openingDay12Edible'][0]):breaks+=['legacy-opening-D12']
 if sum(new['edible7'])<sum(old['edible7']):breaks+=['actual-descendant-age7']
 if new['edible7'][0]<old['edible7'][0]:breaks+=['legacy-descendant-age7']
 if bad(sum(old['genuineNewSeeds']),sum(new['genuineNewSeeds'])):breaks+=['true-next-seed']
 for i,(base,q) in enumerate(zip(old['realMealsByWeek'],new['realMealsByWeek']),1):
  for j in (0,1,2,5):
   if bad(base[j],q[j]):breaks.append(f'week{i}-actual-type{j}')
 benefit=(new['openingDay12Edible'][1]>=2 and new['genuineNewSeeds'][1]>=5 and new['edible7'][1]>=1
     and sum(new['genuineNewSeeds'])>=sum(old['genuineNewSeeds'])+5 and sum(new['edible7'])>sum(old['edible7'])
     and (new['lateGrass']-old['lateGrass']>=max(10,math.ceil(old['lateGrass']*0.1))
          or new['lateRealLeafMeals']-old['lateRealLeafMeals']>=max(3,math.ceil(old['lateRealLeafMeals']*.1))))
 rows.append(dict(case=case,size=x['n'],additionalInitialSeed=fixed[case],stock=old,paidStart=new,
          genuinePositiveNotRelease=benefit and not breaks,relatedRealRegressions=breaks))
 ok_sizes={t['size'] for t in rows if t['genuinePositiveNotRelease']}
ok=ok_sizes=={300,450} and all(not j['relatedRealRegressions'] for j in rows)
result={'status':'R156_OPENING_RESOURCE_ADVANCE_NOT_RELEASE' if ok else 'R156_NO_SAFE_OPENING_IMPROVEMENT',
         'candidateSizes':sorted(ok_sizes),'holdout':rows,'geometry':g,'newInitialSeedsNotBirths':True,'notTenfoldOrFullMapCompletion':True,'notRelease':True}
out.write_text(json.dumps(result,indent=2,sort_keys=True)+'\n');print(result['status'])
sys.exit(0 if ok else 2)
