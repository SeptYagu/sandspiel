"""Admit only actual frozen map-family evidence; no publication."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import json,re,sys

root,out=map(Path,sys.argv[1:])
prior=json.loads(Path(__file__).with_name('replay-lock.json').read_bytes())['inputs']
arms=('v1','rich','seed-siting')
cases=('300-h1','450-h1','300-s1','300-s2','450-s1','450-s2')
def dg(b):return sha256(b).hexdigest()
def manifest(d):
 seen=set()
 for l in (d/'evidence.sha256').read_text().splitlines():
  m=re.fullmatch(r'([0-9a-f]{64})  (.+)',l);assert m,l
  x,k=m.groups()
  assert '/' not in k and '\\' not in k and k not in seen
  assert dg((d/k).read_bytes())==x,k
  seen.add(k)
 assert seen=={f.name for f in d.iterdir() if f.is_file()}-{'evidence.sha256'}
def rows(text,tag):return [json.loads(x.removeprefix(tag+' ')) for x in text.splitlines() if x.startswith(tag+' ')]
def loss(old,new,absmin,percent):
 return old-new>=absmin and old>0 and (old-new)*100>old*percent
def weekly(rows,start,end,cols):
 return sum(rows[end]['meals'][i]-rows[start]['meals'][i] for i in cols)
def exposure(rows,a,b,callback):return sum(callback(x) for x in rows[a:b+1])
s=root/'wet-bank-seed-siting-structure'
manifest(s)
head,base=(s/'parent.txt').read_text().splitlines()
m=json.loads((s/'openings.json').read_bytes())
assert len(m)==len({(x['caseNumber'],x['arm']) for x in m})==18
assert set((x['caseNumber'],x['arm']) for x in m)=={(c,a) for c in cases for a in arms}
openings={(x['caseNumber'],x['arm']):x for x in m}
observed={}; day1={}; fates={}
for case in cases:
 for arm in arms:
  a=root/f'wet-bank-seed-siting-proof-{case}-{arm}'
  manifest(a)
  h,b,c,v=(a/'parent.txt').read_text().splitlines()
  assert (h,b,c,v)==(head,base,case,arm)
  assert (a/'observed.txt').read_text().splitlines()==['crate/src/fauna.rs','crate/src/lifetime.rs']
  txt=(a/'native.log').read_text()
  o,=rows(txt,'WET_BANK_NATIVE_OPEN')
  done,=rows(txt,'WET_BANK_NATIVE_CLOSED')
  fate,=rows(txt,'WET_BANK_NATIVE_FATES')
  first,=rows(txt,'WET_BANK_NATIVE_FIRST')
  assert first['end']==o['start']+9600
  assert len(first['rootedOpeningIds'])==len(set(first['rootedOpeningIds']))
  assert len(first['edibleOpeningIds'])==len(set(first['edibleOpeningIds']))
  assert set(first['edibleOpeningIds'])<=set(first['rootedOpeningIds'])
  plants=o['meta']['list']
  for j in first['rootedOpeningIds']:assert plants[j]['kind']=='grass'
  fmap={q['openingSeed']:q for q in fate['openingPlants']}
  assert len(fmap)==len(fate['openingPlants'])
  for i in first['rootedOpeningIds']:
   f=fmap[i]
   assert f['born']<=first['end'] and (f['finish'] is None or f['finish'][0]>first['end'])
  day1[case,arm]=first;fates[case,arm]=fmap
  z=rows(txt,'WET_BANK_NATIVE_DAY')
  assert o['meta']==openings[case,arm] and o['arm']==done['arm']==arm and o['caseNumber']==done['caseNumber']==case
  assert [d['day'] for d in z]==list(range(43))
  for day,d in enumerate(z):
   assert d['caseNumber']==case and d['arm']==arm and d['day']==day
   assert d['time']==o['start']+9600*day and sum(d['waterPhases'])==o['nativeBudget'][0]
   assert d['budget']==o['nativeBudget']
   assert len(d['meals'])==6 and len(d['liveGuild'])==5
   assert d['day4CohortRootedEdible']<=d['day4CohortActuallyRooted']<=d['openingDay4CohortTotal']<=o['meta']['stock']['grass']
   assert d['trueGrassG2Age7']<=d['trueGrassG2RootedAge7']
   assert d['actualOpeningGrassDaughterSeeds']<=d['totalTrueGrassSeeds']
   if day:
    assert all(x>=y for x,y in zip(d['meals'],z[day-1]['meals']))
    assert all(d[k]>=z[day-1][k] for k in ('openingDay4CohortTotal','totalTrueGrassSeeds','actualOpeningGrassDaughterSeeds','trueGrassG2Age7','trueGrassG2RootedAge7'))
  assert (done['end'],z[0]['physicalBasin'][0],z[0]['physicalBasin'][3])==(o['start']+42*9600,o['meta']['initialConnected']['largest'],o['meta']['initialDepth'])
  assert z[0]['liveIndependentOpeningFungi']==o['meta']['stock']['fungi']
  assert len(fate['openingPlants'])==z[-1]['openingGrassGerminated']
  assert len({f['id'] for f in fate['openingPlants']})==len(fate['openingPlants'])
  if case in prior and arm in prior[case]:
   assert dg(json.dumps(z,sort_keys=True,separators=(',',':')).encode())==prior[case][arm]['nativePhysicalDaysSHA256'], (case,arm,'exact old native replay mismatch')
  observed[case,arm]=z
results=[]
for c in cases:
 b,r,t=(observed[c,a] for a in arms)
 meta=openings[c,'seed-siting'];old=openings[c,'rich']
 assert meta['temperature']==old['temperature'] and meta['rngSeed']==old['rngSeed'] and meta['start']==old['start']
 assert all(openings[c,a]['rngSeed']==meta['rngSeed'] for a in arms)
 moves=meta['moves']
 assert moves and not old['moves'] and r[0]['budget']==t[0]['budget']
 assert meta['stock']==old['stock'] and meta['lakeColumns']==old['lakeColumns']
 assert len({(p['x'],p['y']) for p in moves}|{(p['toX'],p['toY']) for p in moves})==2*len(moves)
 assert {p['shore'] for p in moves}=={0,1}
 assert all(0<abs(p['x']-p['toX'])<=8 and p['water']>0 and p['mineral']>0 for p in moves)
 src={(p['x'],p['y']):p for p in moves}
 dst={(p['toX'],p['toY']):p for p in moves}
 starts={arm:{(w['x'],w['y']):(i,w) for i,w in enumerate(openings[c,arm]['list'])} for arm in ('rich','seed-siting')}
 assert all(w['kind']=='grass' for k,(i,w) in starts['rich'].items() if k in src)
 assert all(w['kind']=='grass' for k,(i,w) in starts['seed-siting'].items() if k in dst)
 original={k:w for k,(_,w) in starts['rich'].items() if k not in src}
 visited={k:w for k,(_,w) in starts['seed-siting'].items() if k not in dst}
 assert original==visited
 same={}
 for arm,tags in (('rich',src),('seed-siting',dst)):
  loc=starts[arm]
  ids={loc[t][0] for t in tags}
  assert len(ids)==len(moves)
  first=day1[c,arm]; branch=fates[c,arm]
  early=[q for i,q in branch.items() if i in ids and q['born']<=first['end']]
  detached=[q for q in early if q['finish'] and q['finish'][0]<=first['end'] and q['finish'][1]=='Detached']
  same[arm]={'germinated':len(early),'rooted':len(ids & set(first['rootedOpeningIds'])),
    'edible':len(ids & set(first['edibleOpeningIds'])),'detachedBeforeDay1':len(detached),
    'detachedBy640AfterGermination':sum(q['finish'][0]-q['born']<=640 for q in detached)}
 safety=defaultdict(list)
 def guard(label,k,x,y,n,p):
  if loss(x,y,n,p):safety[label].append(k)
 for label,x in [('v1',b),('historical-rich',r)]:
  for d in [12,21,28,35]:
   for field in ['day4CohortActuallyRooted','day4CohortRootedEdible']:
    guard(label,f'{field}-day{d}',x[d][field],t[d][field],3,20)
  for d in ['trueGrassG2Age7','trueGrassG2RootedAge7']:
   guard(label,d,x[42][d],t[42][d],2,20)
  guard(label,'true-opening-parent-seeds-by-day35',x[35]['actualOpeningGrassDaughterSeeds'],t[35]['actualOpeningGrassDaughterSeeds'],6,20)
  for wk,a,end in [('w3',14,21),('w4',21,28),('w5',28,35)]:
   n,p=3,25
   guard(label,f'{wk}-late-exposed-food',exposure(x,a+1,end,lambda v:v['rootedFood'][1]),exposure(t,a+1,end,lambda v:v['rootedFood'][1]),8,25)
   guard(label,f'{wk}-actual-mite-meals',weekly(x,a,end,range(5)),weekly(t,a,end,range(5)),8,25)
   guard(label,f'{wk}-actual-mite-leaf-meals',weekly(x,a,end,[0,2]),weekly(t,a,end,[0,2]),6,25)
   guard(label,f'{wk}-active-mite-days',exposure(x,a+1,end,lambda v:v['liveGuild'][3]>0),exposure(t,a+1,end,lambda v:v['liveGuild'][3]>0),2,33)
   guard(label,f'{wk}-real-natural-fungus-body-days',exposure(x,a+1,end,lambda v:v['liveIndependentNaturalFungi']),exposure(t,a+1,end,lambda v:v['liveIndependentNaturalFungi']),3,30)
   guard(label,f'{wk}-observed-actual-fungal-meals',weekly(x,a,end,[4]),weekly(t,a,end,[4]),3,33)
   guard(label,f'{wk}-actual-predator-mite-meals',weekly(x,a,end,[5]),weekly(t,a,end,[5]),3,33)
   guard(label,f'{wk}-predator-active-days',exposure(x,a+1,end,lambda v:v['liveGuild'][4]>0),exposure(t,a+1,end,lambda v:v['liveGuild'][4]>0),2,33)
 l0=t[0]['physicalBasin'][0]; weeks=[d for d in (21,28,35) if t[d]['physicalBasin'][0]*20<l0]
 first=[d for d in range(1,15) if t[d]['physicalBasin'][0]*10<l0]
 if first or weeks:safety['water'].append({'below10pctFirst14Days':first,'below5pctWeekEndLate':weeks})
 results.append({'case':c,'geometryMovedOpeningSeedCount':len(moves),'sameOpeningTargetSeedsPhysicalDay1':same,'size':meta['size'],'fresh':meta['fresh'],'season':meta['season'],'safety':dict(safety),
  'seedlingsRooted12':[x[12]['day4CohortActuallyRooted'] for x in (b,r,t)],
  'seedlingsEdible12':[x[12]['day4CohortRootedEdible'] for x in (b,r,t)],
  'realDaughterSeeds35':[x[35]['actualOpeningGrassDaughterSeeds'] for x in (b,r,t)],
  'trueG2Age7':[x[42]['trueGrassG2Age7'] for x in (b,r,t)],
  'timeWater':[[(d,x[d]['physicalBasin'][0]) for d in (0,1,4,7,12,14,21,28,35)] for x in (b,r,t)],
  'fungalFounderBy4':[x[4]['liveIndependentOpeningFungi'] for x in (b,r,t)],
  'lateFood':[exposure(x,15,35,lambda v:v['rootedFood'][1]) for x in (b,r,t)],
  'lateMeals':[weekly(x,14,35,range(5)) for x in (b,r,t)]})
fresh=[r for r in results if r['fresh']]
assert sum(r['geometryMovedOpeningSeedCount'] for r in fresh)>=20
atleast3=sum(r['seedlingsRooted12'][2]>=r['seedlingsRooted12'][0]+2 for r in fresh)>=3
direct_early={str(size):False for size in (300,450)}
detach_improvement=0
for c in fresh:
 old=c['sameOpeningTargetSeedsPhysicalDay1']['rich'];new=c['sameOpeningTargetSeedsPhysicalDay1']['seed-siting']
 if new['rooted']>old['rooted'] and new['edible']>=old['edible'] and new['germinated']>=old['germinated']:
  direct_early[str(c['size'])]=True
 detach_improvement+=old['detachedBeforeDay1']-new['detachedBeforeDay1']
first_day=all(direct_early.values()) and detach_improvement>=2
heldout={str(size):any(r['size']==size and r['trueG2Age7'][2]>0 and r['trueG2Age7'][2]>r['trueG2Age7'][0]
                       and r['seedlingsRooted12'][2]>=r['seedlingsRooted12'][0]+2 and not r['safety'] for r in fresh) for size in (300,450)}
guarded=all(not r['safety'] for r in results)
accepted=guarded and atleast3 and all(heldout.values()) and first_day
label='VALID_WET_BANK_SEED_SITING_ADMISSION' if accepted else 'VALID_WET_BANK_SEED_SITING_GATE_NOT_MET'
out.mkdir(parents=True,exist_ok=True)
z={'label':label,'head':head,'base':base,'exactRuns':len(observed),'guarded':guarded,'heldoutG2':heldout,'betterDay12AtLeast3':atleast3,'sameOpeningTargetFirstDayGate':first_day,'sameOpeningTargetFirstDayImprovementBySize':direct_early,'sameOpeningTargetFewerDetachedAcrossFresh':detach_improvement,'cases':results,
   'scope':'optional generator evidence only; 3 distinct actual arms, no normal REPRO-10/LIFE-120/performance claim or release'}
(out/'summary.json').write_text(json.dumps(z,indent=2,sort_keys=True)+'\n')
print(label,len(results),sorted(r['case'] for r in results if r['safety']))
if not accepted:sys.exit(3)
