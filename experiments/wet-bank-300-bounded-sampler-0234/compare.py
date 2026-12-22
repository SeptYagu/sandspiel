"""Admit only actual frozen map-family evidence; no publication."""
from collections import defaultdict
from hashlib import sha256
from pathlib import Path
import json,re,sys

root,out=map(Path,sys.argv[1:])
prior=json.loads(Path(__file__).with_name('replay-lock.json').read_bytes())['inputs']
arms=('v1','rich','terrace')
seasons=('spring','summer','autumn')
cases=('300-h1','300-u1','300-a1','300-a2','300-a3','300-a4','300-a5','300-a6')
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
s=root/'wet-bank-300-bounded-sampler-structure'
manifest(s)
head,base=(s/'parent.txt').read_text().splitlines()
m=json.loads((s/'openings.json').read_bytes())
assert len(m)==len({(x['caseNumber'],x['arm']) for x in m})==24
assert set((x['caseNumber'],x['arm']) for x in m)=={(c,a) for c in cases for a in arms}
panel=json.loads((s/'panel.json').read_bytes())
assert len(panel)==len({(q['n'],q['seed']) for q in panel})==8
assert all(q['n']==300 and q['cohort']=='new-frozen-300' for q in panel)
def verify_selection(e):
 v=e['sampler']
 assert v['requestedSeed']==e['seed']
 seq=v['attempts']
 assert 1<=len(seq)<=3
 assert [q['i'] for q in seq]==list(range(len(seq)))
 for i,q in enumerate(seq):
  derived="terrace-alt-300:"+dg(json.dumps(["terrace-300-sampler-1",e['seed'],i],ensure_ascii=False,separators=(',',':')).encode())
  assert q['internal']==(e['seed'] if i==0 else derived)
  assert len(q['internal'])<=80 and isinstance(q['ready'],bool)
  assert (q['reason'] is None)==q['ready']
 assert len({q['internal'] for q in seq})==len(seq)
 if v['selected'] is None:
  assert len(seq)==3 and not any(q['ready'] for q in seq) and v['effectiveSeed'] is None
 else:
  assert not any(q['ready'] for q in seq[:-1]) and seq[-1]['ready']
  assert v['selected']==len(seq)-1 and v['effectiveSeed']==seq[-1]['internal']
 return v['selected']
for i,q in enumerate(panel):
 label=f"terrace-300-bounded-panel-20261222/300/new-frozen-300/{i}"
 assert q['sourceLabel']==q['seed']==label
 assert (verify_selection(q) is not None)==(len(q['heights'])==2)
ok=[e for e in panel if len(e['heights'])==2 and all(x>0 for x in e['trueOpenSoilLengths'])]
relative=lambda r:(r['heights'][1][0]-r['heights'][0][1],r['heights'][0][2]-r['heights'][0][3],r['heights'][1][2]-r['heights'][1][3],
                    r['heights'][1][2]+r['heights'][1][3]-r['heights'][0][2]-r['heights'][0][3])
assert len(ok)>=7 and len({relative(r) for r in ok})>=5
openings={(x['caseNumber'],x['arm']):x for x in m}
observed={}; physicalZones={}
for case in cases:
 for arm in arms:
  a=root/f'wet-bank-300-bounded-sampler-proof-{case}-{arm}'
  manifest(a)
  h,b,c,v=(a/'parent.txt').read_text().splitlines()
  assert (h,b,c,v)==(head,base,case,arm)
  assert (a/'observed.txt').read_text().splitlines()==['crate/src/fauna.rs','crate/src/lifetime.rs']
  txt=(a/'native.log').read_text()
  o,=rows(txt,'WET_BANK_NATIVE_OPEN')
  done,=rows(txt,'WET_BANK_NATIVE_CLOSED')
  fate,=rows(txt,'WET_BANK_NATIVE_FATES')
  zone=rows(txt,'WET_BANK_NATIVE_TERRACE')
  assert [d['day'] for d in zone]==[4,12,21,28,35]
  assert all(len(d['zones'])==(2 if arm=='terrace' else 0) for d in zone)
  assert all(e['actualOpeningEdible']<=e['actualOpeningRooted'] for d in zone for e in d['zones'])
  physicalZones[case,arm]={d['day']:d['zones'] for d in zone}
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
 meta=openings[c,'terrace'];old=openings[c,'rich']
 assert meta['temperature']==old['temperature'] and meta['rngSeed']==old['rngSeed'] and meta['start']==old['start']
 assert all(openings[c,a]['rngSeed']==meta['rngSeed'] for a in arms)
 assert openings[c,'v1']['sampler'] is None
 picked=verify_selection(meta)
 assert picked is not None and meta['sampler']==old['sampler']
 assert openings[c,'v1']['seed']==old['seed']==meta['seed']
 if c in ('300-h1','300-u1'):assert picked>0

 terrace=meta['terraces']
 assert len(terrace)==2 and not old['terraces'] and r[0]['budget']==t[0]['budget']
 assert meta['stock']==old['stock'] and meta['lakeColumns']==old['lakeColumns']
 assert {e['side'] for e in terrace}=={0,1}
 assert meta['protectedColumns'][0]>0 and meta['protectedColumns'][1]<meta['size']-1
 for h in terrace:
  width=h['end']-h['from']+1
  assert len(h['levels'])==width and max(h['levels'])-min(h['levels'])<=1
  assert sum(h['levels'])==h['volume'] and h['movedHeightUnits']>0
  assert h['waterReadyInterval'][1]-h['waterReadyInterval'][0]+1>=(width+2)//3
 zones=physicalZones[c,'terrace']
 assert all({z['side'] for z in d}=={0,1} for d in zones.values())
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
 results.append({'case':c,'terraceGeometry':terrace,'samplerEvidence':meta['sampler'],'nativeLiveOriginalRootedInBothTerraces':zones,'size':meta['size'],'fresh':meta['fresh'],'season':meta['season'],'safety':dict(safety),
  'seedlingsRooted12':[x[12]['day4CohortActuallyRooted'] for x in (b,r,t)],
  'seedlingsEdible12':[x[12]['day4CohortRootedEdible'] for x in (b,r,t)],
  'realDaughterSeeds35':[x[35]['actualOpeningGrassDaughterSeeds'] for x in (b,r,t)],
  'trueG2Age7':[x[42]['trueGrassG2Age7'] for x in (b,r,t)],
  'timeWater':[[(d,x[d]['physicalBasin'][0]) for d in (0,1,4,7,12,14,21,28,35)] for x in (b,r,t)],
  'fungalFounderBy4':[x[4]['liveIndependentOpeningFungi'] for x in (b,r,t)],
  'lateFood':[exposure(x,15,35,lambda v:v['rootedFood'][1]) for x in (b,r,t)],
  'lateMeals':[weekly(x,14,35,range(5)) for x in (b,r,t)]})
fresh=[r for r in results if r['fresh']]
assert len(fresh)==6 and all(r['size']==300 for r in results)
atleast5=sum(r['seedlingsRooted12'][2]>=r['seedlingsRooted12'][0]+2 for r in fresh)>=5
zone_success={season:any(r['season']==season and all(z['actualOpeningEdible']>0 for z in r['nativeLiveOriginalRootedInBothTerraces'][12])
                         for r in fresh) for season in seasons}
actual_nursery=all(zone_success.values()) and sum(all(z['actualOpeningEdible']>0 for z in r['nativeLiveOriginalRootedInBothTerraces'][12]) for r in fresh)>=5
heldout={season:any(r['season']==season and r['trueG2Age7'][2]>0 and r['trueG2Age7'][2]>r['trueG2Age7'][0]
                    and r['seedlingsRooted12'][2]>=r['seedlingsRooted12'][0]+2 and not r['safety'] for r in fresh) for season in seasons}
guarded=all(not r['safety'] for r in results)
accepted=guarded and atleast5 and all(heldout.values()) and actual_nursery
label='VALID_WET_BANK_300_BOUNDED_SAMPLER_ADMISSION' if accepted else 'VALID_WET_BANK_300_BOUNDED_SAMPLER_GATE_NOT_MET'
out.mkdir(parents=True,exist_ok=True)
z={'label':label,'head':head,'base':base,'exactRuns':len(observed),'guarded':guarded,'heldoutG2':heldout,'betterDay12AtLeast5':atleast5,'actualNurseryGate':actual_nursery,'actualDay12UsableGrassInBothTerracesBySeason':zone_success,'cases':results,
   'scope':'bounded 300-only optional generator; v1 original request, rich matched effective geometry, same geometry terrace; no normal REPRO-10/LIFE-120/performance claim or release'}
(out/'summary.json').write_text(json.dumps(z,indent=2,sort_keys=True)+'\n')
print(label,len(results),sorted(r['case'] for r in results if r['safety']))
if not accepted:sys.exit(3)
