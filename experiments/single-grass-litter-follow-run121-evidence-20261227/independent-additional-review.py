#!/usr/bin/env python3
"""Extra actual #121 terminal and move analysis. Cohort IDs across divergent fields
are not paired; only F0 starting IDs or same native movement receipt identities are."""
from pathlib import Path
import json,sys,collections,statistics,hashlib
root=Path(sys.argv[1]);oldroot=Path(sys.argv[2])
rows=lambda p:[json.loads(l)for l in p.read_text().splitlines()]
def g1(rec,i):
 a=rec[i];return a['species']=='Plant'and a['parent']is not None and rec[a['parent']]['species']=='Seed'and rec[a['parent']]['parent']is not None and rec[a['parent']]['parent']<100
def cohort(rec,horizon):
 g={i:r for i,r in enumerate(rec)if g1(rec,i)}
 # At a fixed age exclude right-censored births that cannot be followed
 # that long. Alive or finished exactly at/after threshold means observed
 # to the threshold. No inferred outcome for censored individuals.
 fixed={}
 for age in (8,136,1200,9600,3*9600,7*9600,14*9600):
  eligible=[r for r in g.values()if r['birth']+age<=horizon]
  surviving=[r for r in eligible if r['finish']is None or r['finish'][0]>=r['birth']+age]
  fixed[str(age)]=dict(eligible=len(eligible),observedAtLeast=len(surviving))
 return dict(ids=len(g),terminalAlive=sum(r['finish']is None for r in g.values()),
     lifetimeObservedDaysMean=statistics.mean(((r['finish'][0]if r['finish'] else horizon)-r['birth'])/9600 for r in g.values())if g else None,
     g1Deaths=dict(collections.Counter(r['finish'][1]if r['finish']else'Alive'for r in g.values())),
     ageSpecificAtRisk=fixed)
def mite(rec):
 m={i:r for i,r in enumerate(rec)if r['species']=='Mite'}
 children=collections.Counter(r['parent']for r in m.values()if r['parent']is not None)
 assert all(i in m and m[i]['birth']<=r['birth'] for r in m.values() if (i:=r['parent']) is not None)
 parents=[r for r in m.values()if r['parent']is None]
 return dict(trueParentBirths=sum(children.values()),naturalRoots=sum(r['arrival']for r in parents),realNoParent=len(parents),alive=sum(r['finish']is None for r in m.values()),
  trueParentsEverBrood=len(children),maxIndividualBrood=max(children.values(),default=0),
  parentsAtLeast10=sum(n>=10 for n in children.values()),
  directBirthsPerNaturalFounder={str(i):children[i]for i,r in m.items()if r['parent']is None})
summary={}
for task in ['grass-300','wet-300']:
 d=root/task;d0=oldroot/task
 r=json.loads((d/'actual-field/actual-terminal-trial.json').read_text())['records']
 r0=json.loads((d0/'actual-field/actual-terminal-trial.json').read_text())['records']
 new=rows(d/'actual-field/actual-native-lineage.ndjson');old=rows(d0/'actual-field/actual-native-lineage.ndjson')
 n=[x for x in new if x['kind']in('actual-native-D0','actual-native-day')];o=[x for x in old if x['kind']in('actual-native-D0','actual-native-day')]
 assert len(n)==len(o)==40 and n[0]==o[0]
 for a,b in zip(n,o):
  assert a['physical']['tick']==b['physical']['tick'] and a['physical']['stats'][25:27]==b['physical']['stats'][25:27]
  for key in ['water','minerals']:assert sum(a['physical'][key])==sum(b['physical'][key])
 h=n[-1]['physical']['tick'];assert h==o[-1]['physical']['tick']==404399
 groups=collections.defaultdict(list)
 for a in rows(d/'actual-field/actual-litter-follow-days.ndjson'):
  assert len(a['actualMoves'])==a['moves']
  for m in a['actualMoves']:
   i=m['owner'];q=r[i];assert q['species']=='Plant' and m['individualBefore']==m['individualAfter']
   assert all(q[k]==m['individualBefore'][k]for k in ('birth','species','parent','arrival'))
   assert q['birth']<=m['tick']<=h and (q['finish']is None or m['tick']<=q['finish'][0])
   assert m['bodyTo']==m['bedFrom']==m['bodyFrom']+1 and m['bedTo']==m['bedFrom']+1
   assert m['bodyAfter']['cell'][:3]==m['bodyBefore']['cell'][:3] and m['bedAfter']['cell'][:3]==m['bedBefore']['cell'][:3]
   assert m['bodyAfter']['owner']==m['bodyBefore']['owner']==i and m['bodyAfter']['birthStamp']==m['bodyBefore']['birthStamp']
   assert m['bodyAfter']['temperature']==m['bodyBefore']['temperature'] and m['bedAfter']['temperature']==m['bedBefore']['temperature']
   assert m['rngBefore']==m['rngAfter'] and m['sharedBefore']==m['sharedAfter']
   groups[i].append(m)
 s=json.loads((d/'actual-field-summary.json').read_text())
 assert sum(map(len,groups.values()))==s['actualFollowMoves']
 moved=[]
 for i,v in sorted(groups.items()):
  t=r[i];finish=t['finish'];ticks=[m['tick']for m in v]
  assert ticks==sorted(ticks)
  moved.append(dict(owner=i,group='F0'if i<100 else 'G1'if g1(r,i)else 'OtherPlant',directSeedParent=t['parent'],birth=t['birth'],
   finish=finish,actualMoveTicks=ticks,ticksFromLastMoveToTerminal=(finish[0]-ticks[-1])if finish else None,
   observedLifeAfterLastMoveTicks=(finish[0]if finish else h)-ticks[-1]))
 bygroup={}
 for group in ('F0','G1','OtherPlant'):
  q=[v for v in moved if v['group']==group]
  bygroup[group]=dict(owners=len(q),moves=sum(len(v['actualMoveTicks'])for v in q),terminalCauses=dict(collections.Counter(v['finish'][1]if v['finish']else'Alive' for v in q)),
     observedAtLeastNext8AfterLastMove=sum(v['observedLifeAfterLastMoveTicks']>=8 for v in q),
     observedAtLeastNext136AfterLastMove=sum(v['observedLifeAfterLastMoveTicks']>=136 for v in q),
     observedAtLeastNextDayAfterLastMove=sum(v['observedLifeAfterLastMoveTicks']>=9600 for v in q))
 summary[task]=dict(oldG1=cohort(r0,h),newG1=cohort(r,h),oldMite=mite(r0),newMite=mite(r),actualMovedOwners=moved,movedByGroup=bygroup,
  actualOldTerminalField=s['old']['terminal'],actualNewTerminalField=s['new']['terminal'],
  pairedMotherSeedGain=s['pairedF0SeedGain'],pairedMotherSeedLoss=s['pairedF0SeedLoss'],pairedMotherSeedUnchanged=s['pairedF0SeedUnchanged'],
  actualOldReferenceSHA256=hashlib.sha256((d0/'actual-field/actual-terminal-trial.json').read_bytes()).hexdigest(),
  actualNewTerminalSHA256=hashlib.sha256((d/'actual-field/actual-terminal-trial.json').read_bytes()).hexdigest())
print(json.dumps(dict(scope='Actual controls and two real deterministic native D42 fields; fixed-age observations, no counterfactual inference or production readiness. Short late-born cohorts are excluded only from age-specific denominator; all raw terminal outcomes retained.',fields=summary),indent=2))
