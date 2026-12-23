from pathlib import Path
from hashlib import sha256
import json,os,sys
root,out=map(Path,sys.argv[1:])
DAY=9600;PHASE=1200
def load(case,arm):
 p=root/f'r182-world-{case}-{arm}'
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 manifest={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,f=line.split('  ./',1)
  assert f not in manifest and '/' not in f and h==sha256((p/f).read_bytes()).hexdigest()
  manifest[f]=h
 assert set(manifest)=={x.name for x in p.iterdir() if x.is_file()}-{'evidence.sha256'}
 assert manifest['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 x=json.loads((p/'native.json').read_bytes())
 assert x['case']==case and x['arm']==arm
 assert x['opening']==json.loads((p/'opening.json').read_bytes())
 return x

cases=['g300-s','w300-a','w450-u','g450-w'];rows=[]
channels=['actualRootReserveShadow','actualLeafPoreShadow','actualDryWithOutlet','actualPaidLeafPhoto','actualPaidRootExpansion']
for case in cases:
 a,b=load(case,'off'),load(case,'on')
 keep=set(a)-{'arm','wholeOwnerBudgetWitnesses','postWholeEndTissuesExcluded'}
 assert {k:a[k] for k in keep}=={k:b[k] for k in keep} and not a['wholeOwnerBudgetWitnesses']
 off_removed=a['postWholeEndTissuesExcluded'];on_removed=b['postWholeEndTissuesExcluded']
 assert off_removed==[0]*5 and len(on_removed)==5 and all(type(n) is int and n>=0 for n in on_removed)
 d=b['days'];m=b['opening'];start=m['openingTick'];end=start+21*DAY
 assert len(d)==22 and all(r['day']==i and r['tick']==start+i*DAY and
         (sum(r['water']),sum(r['mineral']))==(m['W'],m['N']) for i,r in enumerate(d))
 assert d[0]['actualCellsBySpecies']==[len(m['authoredTreeSeeds']),0,0,0,m['G'],0,0,0,0]
 seeds={v[0]:v for v in b['initialTreeSeeds']}
 assert len(seeds)==len(b['initialTreeSeeds'])==len(m['authoredTreeSeeds'])
 assert all(v[1]==start for v in seeds.values())
 trees={r[0][0]:r for r in b['realOriginalPlantedDescendants']}
 assert len(trees)==len(b['realOriginalPlantedDescendants'])
 obs={r['id']:r for r in b['wholeOwnerBudgetWitnesses']}
 assert len(obs)==len(b['wholeOwnerBudgetWitnesses']) and set(obs)<=set(trees)
 early=0
 real=[{'name':n,'observedDistinctOwners':0,'qualifiedFourPhasesTwoDays':0,'qualifiedThenActualEarlyExhausted':0,
        'allActualOwnerTicks':0,'completeMeasuredEarlyEndpoints':[]} for n in channels]
 for id,(v,seed,sample,tail) in trees.items():
  _,born,finish=v
  assert id>seed and seed in seeds and start<=born<=end and seeds[seed][2]==[born,'Germinated']
  term=finish[0] if finish is not None else end
  assert born<=term<=end
  is_early=finish is not None and finish[1]=='Exhausted' and term-born<7*DAY
  if is_early:early+=1
  if sample is not None:
   assert born+7*DAY<=sample[0]<born+8*DAY and sample[0]<=end
  if id not in obs:continue
  marks=obs[id]['channels']
  assert len(marks)==len(channels)
  for k,ch in enumerate(marks):
   w=ch['first'];ph=ch['phases'];da=ch['days'];ix=real[k]
   if w is None:
    assert ph==da==[] and ch['ticks']==0
    continue
   t,i,j,temp,light,e,water,at=w
   assert born<=t<=term and t-born<7*DAY and i!=j
   assert sorted(set(ph))==ph and all(0<=p<56 for p in ph) and sorted({p//8 for p in ph})==da
   assert ph[0]==(t-born)//PHASE and 1<=len(ph)<=ch['ticks']
   if k==0:assert 36<=e<66 and water>0 and temp>=2 and at['species']=='Soil' and at['ra']>0 and at['rb']>0
   if k in (1,2,3):assert 4<=temp<=44 and light>=33
   if k==1:assert e<=80 and at is None and j is None and water>0
   if k==2:assert e<=80 and j is not None and at['species']=='Empty' and water==0
   if k==3:assert j is not None and at['species']=='Steam'
   if k==4:assert j is not None and at['species']=='TreeRoot'
   ix['observedDistinctOwners']+=1;ix['allActualOwnerTicks']+=ch['ticks']
   if len(ph)>=4 and len(da)>=2 and (born+7*DAY<=end or finish is not None):
    ix['qualifiedFourPhasesTwoDays']+=1
    if is_early:
     ix['qualifiedThenActualEarlyExhausted']+=1
     ix['completeMeasuredEarlyEndpoints'].append([id,seed,born,finish,ph,w])
 selected=[r['name'] for r in real[:2] if r['qualifiedFourPhasesTwoDays']>=3 and r['qualifiedThenActualEarlyExhausted']>=2]
 rows.append(dict(case=case,n=m['n'],exactStockCheckpoints=22,initialTreeSeeds=len(seeds),actualOwnedTrees=len(trees),
    actualWholeEarlyExhausted=early,originalPossibleRoutes=selected,witnessed=real,physicallyActivePostWholeEndTissuesExcluded=on_removed))
chosen={name for name in channels[:2] if {r['n'] for r in rows if name in r['originalPossibleRoutes']}=={300,450}}
result=dict(status='R182_ACTUAL_STOCK_ROUTE_WITNESSED_NOT_CAUSAL' if chosen else 'R182_NO_BROAD_STOCK_ROUTE',
    sameStockNoRuleChange=True,noRelease=True,noLIFEComparison=True,prospectiveRatesNotTreated=sorted(chosen),results=rows)
out.write_text(json.dumps(result,indent=2,sort_keys=True)+chr(10))
print(result['status'])
