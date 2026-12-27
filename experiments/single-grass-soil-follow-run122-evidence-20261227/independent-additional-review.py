#!/usr/bin/env python3
"""Actual #122 extra maternal phase and committed Soil identity audit.
Only F0 initial IDs are paired; later divergent populations are not."""
from pathlib import Path
import json,sys,collections,hashlib
newroot=Path(sys.argv[1]);oldroot=Path(sys.argv[2])
rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
def g1(r,i):
 x=r[i];return x['species']=='Plant'and x['parent']is not None and r[x['parent']]['species']=='Seed'and r[x['parent']]['parent']is not None and r[x['parent']]['parent']<100
def analyze_phases(p):
 r=json.loads((p/'actual-field/actual-terminal-trial.json').read_text())['records']
 s=[(i,x)for i,x in enumerate(r)if x['species']=='Seed'and x['parent']is not None and x['parent']<100]
 pays=[x for day in rows(p/'actual-field/actual-organic-payment-days.ndjson')for x in day['actualPayments']if x['owner']<100]
 phases=[]
 for a,b in [(1,3),(4,5),(6,20),(21,29),(30,35),(36,42)]:
  lo=1199+(a-1)*9600;hi=1199+b*9600
  q=[(i,x)for i,x in s if lo<x['birth']<=hi];z=[x for x in pays if lo<x['tick']<=hi]
  common={x['parent']for i,x in q}&{x['owner']for x in z}
  phases.append(dict(dayFirst=a,dayLast=b,loExclusive=lo,hiInclusive=hi,directTrueSeeds=len(q),distinctTrueMothers=len({x['parent']for i,x in q}),
    actualOrganicMineralPayments=len(z),distinctPaidF0=len({x['owner']for x in z}),
    actualSeedMothersAlsoPaidInPhase=sorted(common),actualSeedsWithSamePhasePaidMother=sum(x['parent']in common for i,x in q),
    actualSeedIds=[i for i,x in q]))
 assert sum(q['directTrueSeeds']for q in phases)==len(s) and sum(q['actualOrganicMineralPayments']for q in phases)==len(pays)
 return dict(phases=phases,F0DirectTotal=len(s),F0PaidMineralTotal=len(pays),distinctPaidF0=len({x['owner']for x in pays}))
summary={}
for task in ('grass-300','wet-300'):
 p=newroot/task;o=oldroot/task
 r=json.loads((p/'actual-field/actual-terminal-trial.json').read_text())['records'];old=json.loads((o/'actual-field/actual-terminal-trial.json').read_text())['records']
 s=json.loads((p/'actual-field-summary.json').read_text())
 moves=collections.defaultdict(list);all_moves=0
 for day in rows(p/'actual-field/actual-soil-follow-days.ndjson'):
  assert day['moves']==len(day['actualMoves'])
  for m in day['actualMoves']:
   i=m['owner'];q=r[i];assert q['species']=='Plant'
   assert m['individualBefore']==m['individualAfter'] and all(q[k]==m['individualAfter'][k]for k in ('species','birth','parent','arrival'))
   assert m['bodyFrom']+1==m['bedFrom'] and m['bodyTo']==m['bedFrom']+300*m['dx'] and m['bedTo']==m['bodyTo']+1
   assert m['bedBefore']['cell'][:3]==m['bedAfter']['cell'][:3] and m['bodyBefore']['cell'][:3]==m['bodyAfter']['cell'][:3]
   assert m['bodyBefore']['birthStamp']==m['bodyAfter']['birthStamp'] and m['bodyBefore']['owner']==m['bodyAfter']['owner']==i
   assert m['bodyBefore']['temperature']==m['bodyAfter']['temperature'] and m['bedBefore']['temperature']==m['bedAfter']['temperature']
   assert m['rngAfterOriginalDirectionBeforeMoves']==m['rngAfter']and m['sharedBefore']==m['sharedAfter']
   assert day['startTick']<=m['tick']<=day['endTick'] and q['birth']<=m['tick'] and (q['finish']is None or m['tick']<=q['finish'][0])
   moves[i].append(m);all_moves+=1
 assert all_moves==s['actualSoilFollowMoves']
 owners=[]
 for i,v in sorted(moves.items()):
  q=r[i];assert [x['tick']for x in v]==sorted(x['tick']for x in v)
  a=dict(owner=i,group='F0'if i<100 else'G1'if g1(r,i)else'OtherPlant',birth=q['birth'],parent=q['parent'],finish=q['finish'],
   actualTransfers=[dict(tick=m['tick'],dx=m['dx'],soilBefore=m['bedBefore']['cell'],soilAfter=m['bedAfter']['cell'],bodyBefore=m['bodyBefore']['cell'],bodyAfter=m['bodyAfter']['cell'])for m in v],
   observedTicksAfterLast=(q['finish'][0]if q['finish']else 404399)-v[-1]['tick'],actualDirectOwnSeedCount=sum(a['species']=='Seed'and a['parent']==i for a in r))
  if i<100:
   assert old[i]['birth']==q['birth'] and old[i]['parent'] is None and q['parent'] is None
   a.update(actualSameF0OldFinish=old[i]['finish'],actualSameF0OldDirectSeeds=sum(a['species']=='Seed'and a['parent']==i for a in old))
  owners.append(a)
 summary[task]=dict(actualSoilMoves=all_moves,actualOwners=owners,
    actualSoilMovesMaterialDryEmptyMineral=sum(m['bedBefore']['cell'][1:3]==[0,0]for v in moves.values()for m in v),
    oldMaternalPhases=analyze_phases(o),newMaternalPhases=analyze_phases(p),
    actualPairedF0SowingGain=s['pairedF0SeedGain'],actualPairedF0SowingLoss=s['pairedF0SeedLoss'],
    oldG1FixedAge=s['old']['G1FixedAge'],newG1FixedAge=s['new']['G1FixedAge'],
    oldSingleMotherAtLeast10=sum(n>=10 for n in s['old']['perMotherSeed']),newSingleMotherAtLeast10=sum(n>=10 for n in s['new']['perMotherSeed']),
    actualOldTrialSHA256=hashlib.sha256((o/'actual-field/actual-terminal-trial.json').read_bytes()).hexdigest(),actualNewTrialSHA256=hashlib.sha256((p/'actual-field/actual-terminal-trial.json').read_bytes()).hexdigest())
print(json.dumps(dict(scope='actual #122 exact true owner, committed transfers and reproductive phase counts; shared mineral payment/seed owner association is not causal attribution',fields=summary),indent=2))
