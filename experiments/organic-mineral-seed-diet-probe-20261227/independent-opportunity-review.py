#!/usr/bin/env python3
"""Read actual observed predation and physically available alternate targets only."""
from pathlib import Path
import sys,json,hashlib,collections
D=Path(sys.argv[1]);R=Path(sys.argv[2])
rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
actual=rows(D/'actual-probe-physical-lineage.ndjson');old=rows(R/'native-reference.ndjson')
ar=[a for a in actual if a['kind']in('actual-probe-D0','actual-probe-day')];nr=[a for a in old if a['kind']in('actual-native-D0','actual-native-day')]
assert len(ar)==len(nr)==40 and actual[-1]['actualAllDailyCandidateMatches']==40 and actual[-1]['observerOffOnD1']
for a,b in zip(ar,nr):assert a['physical']==b['physical']and a['lineage']==b['lineage']
assert (D/'actual-terminal-trial.json').read_bytes()==(R/'terminal-trial.json').read_bytes()
trial=json.loads((D/'actual-terminal-trial.json').read_text());rec=trial['records']
oldid={i for i,r in enumerate(rec)if r['species']=='Seed'and r['parent']is not None and r['parent']<100 and r['finish']is not None and r['finish'][1]=='Eaten'}
days=rows(D/'actual-f0-seed-meal-opportunities.ndjson');assert len(days)==39
adjs=[(0,1),(-1,0),(1,0),(0,-1),(-1,1),(1,1),(-1,-1),(1,-1)]
def modeled(before,cell,part):
 e,w,n=before;species,en,p,clock=cell;bw=p&15;bn=p>>4
 return [min(100,e+(24 if part else 30)),w+min(bw,6-w,1 if part else 6),n+min(bn+(0 if part else 1),14-n,1 if part else 14)]
ids=set();class_counts=collections.Counter();event_counts=collections.Counter();daily=[]
for d in days:
 k=collections.Counter();assert d['actualCommittedF0SeedMeals']==len(d['receipts'])
 for r in d['receipts']:
  i,j,t,S,p=r['eaterSite'],r['selectedSite'],r['tick'],r['selectedTrueF0SeedId'],r['actualF0Parent']
  assert d['startTick']<t<=d['endTick']and S not in ids;ids.add(S)
  assert rec[S]['species']=='Seed' and rec[S]['parent']==p<100 and rec[S]['birth']==r['actualSeedBirth'] and rec[S]['finish']==[t,'Eaten']==r['actualF0SeedFinish']
  eater=rec[r['eaterId']];assert eater['species']=='Mite'and eater['birth']<=t and(eater['finish']is None or eater['finish'][0]>=t)
  before=r['eaterBefore'];cell=r['selectedSeedCell'];assert cell[0]==19 and before[0]<=79
  selected=modeled(before,cell,False);assert selected==r['modeledSelectedMealPostResources']==r['actualEaterPostResources']
  offset=r['originalOffset'];assert 0<=offset<8;x,y=divmod(i,300)
  order=[(offset+a)%8 for a in range(8)]
  loc=lambda j:(j//300-x,j%300-y)
  jo=order.index(adjs.index(loc(j)))
  seen=set();any_nonseed=False;any_no_worse=False;any_same=False;any_brood=False;any_fungus=False;any_partial=False
  for a in r['actualEligibleAdjacentAlternatives']:
   l=a['site'];assert l!=j and l not in seen;seen.add(l);assert a['order']==order.index(adjs.index(loc(l)))>jo
   b=a['actualCell'];sp=b[0];part=sp in(11,28)and b[1]>=46;ad=modeled(before,b,part)
   assert part==a['partialWouldPreserveTissue'] and ad==a['modeledOrdinaryMealPostResources']
   cl=a['class'];assert (sp,part)in {'hidden-seed':(19,False),'visible-seed':(19,False),'tree-seed':(25,False),'whole-fungus':(18,False),'partial-plant':(11,True),'whole-plant':(11,False),'partial-tree-leaf':(28,True),'whole-tree-leaf':(28,False)}.values()
   assert (sp,part)=={'hidden-seed':(19,False),'visible-seed':(19,False),'tree-seed':(25,False),'whole-fungus':(18,False),'partial-plant':(11,True),'whole-plant':(11,False),'partial-tree-leaf':(28,True),'whole-tree-leaf':(28,False)}[cl]
   eligible=sp==18 or part;wn=ad[1]>=selected[1]and ad[2]>=selected[2]
   nw=eligible and wn and ad[0]>=selected[0];same=eligible and ad==selected
   brood=eligible and wn and ad[0]>=72 and ad[1]>0 and ad[2]>0
   assert (eligible,nw,same,brood)==(a['nonSeedNoWholePlantKill'],a['noWorseAllResources'],a['sameAllResources'],a['broodEnergyAndNoWorseWaterMineral'])
   class_counts[cl]+=1;any_nonseed|=eligible;any_no_worse|=nw;any_same|=same;any_brood|=brood;any_fungus|=sp==18;any_partial|=part
  for n,v in [('actualSeedMeals',True),('hiddenSeedMeals',r['selectedHiddenSeed']),('anyNonSeedNoWholePlantKill',any_nonseed),('anyNoWorseAllResources',any_no_worse),('anySameAllResources',any_same),('anyBroodEnergyNoWorseWn',any_brood),('anyFungusAlternative',any_fungus),('anyPartialLeafAlternative',any_partial),('noSuchAlternative',not any_nonseed)]:
   k[n]+=int(v)
 event_counts.update(k);daily.append(dict(startTick=d['startTick'],endTick=d['endTick'],**k))
assert ids==oldid and len(ids)==262
print(json.dumps(dict(scope='actual unchanged native candidate F0 seed predation; hypothetical alternate meal outcomes calculated from exact actual neighbor cells, not eaten, not new seed or survival gain',
  oldPhysicalAndTrueIdentityMatches=40,terminalTrialByteExact=True,actualCommittedSeedIdsMatched=len(ids),
  actualSeedMealEventCounts=dict(event_counts),actualAdjacentAlternativeCounts=dict(class_counts),daily=daily,
  actualMealReceiptsSHA256=sha(D/'actual-f0-seed-meal-opportunities.ndjson'),previousCandidateNativeSHA256=sha(R/'native-reference.ndjson')),indent=2))
