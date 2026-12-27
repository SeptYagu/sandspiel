# Research-only comparison. Every positive/negative result is retained;
# never labels this experiment a formal release or changes baseline pins.
import base64, hashlib, json, sys
from pathlib import Path
from subprocess import run
root=Path(sys.argv[1])
src=Path(__file__).parent
base=[json.loads(s) for s in (src/'sand-native-mite-food-recruitment-actual-20261227.ndjson').read_text().splitlines()]
factor_names=('off','mite','prey','both')
case_names=('grass-300','wet-450','fungal-300','fungal-450')
summary={'scope':'isolated independent research, actual current source build only; no production, full release remains HOLD','factor':{},'comparisons':{},'missingOrFailed':[]}
def check(condition,msg):
 if not condition:summary['missingOrFailed'].append(msg)
 return bool(condition)
def json_log(p,expected):
 if not p.exists():return None
 try:
  rows=[json.loads(s) for s in p.read_text().splitlines() if s.startswith('{')]
  if len(rows)!=expected:return None
  return rows
 except Exception:return None
def controlled(rows):
 for x in rows:
  b=base64.b64decode(x['compactAllActualRowsBase64'])
  if len(b)!=1024*18 or hashlib.sha256(b).hexdigest()!=x['allActualRowsSHA256']:return False
  if x['result']['eligibleFalseExpected']!=0:return False
 return True
def summary_field(rows):
 return [{k:r[k] for k in ('tick','germ','grassBirths','grass','seed','fungus','mites','predators','trees','pool','actualArrivals','actualBirths','actualDeathsByCause','populationResidual','cellsSha')} for r in rows]
full_control,full_field={},{}
for f in factor_names:
 d=root/('natural-arrival-factor-'+f); record={'statuses':{},'controls':{},'worlds':{}}
 summary['factor'][f]=record
 if not check(d.is_dir(),f+' missing entire artifact'):continue
 if not check((d/'evidence.sha256').is_file(),f+' absent evidence manifest'):continue
 verify=run(['sha256sum','--strict','--check','evidence.sha256'],cwd=d,capture_output=True,text=True)
 if not check(verify.returncode==0,f+' artifact bytes disagree with manifest'):continue
 if not check((d/'status.txt').exists(),f+' missing run statuses'):continue
 for line in (d/'status.txt').read_text().splitlines():
  k,v=line.split('=',1);record['statuses'][k]=int(v)
 check(record['statuses'].get('native-suite')==0,f+' native full suite did not pass')
 check(record['statuses'].get('paired-replay')==0,f+' failed genuine same-source 104-row native/WASM parity')
 for k in ('wasm-pack','native-replay','mineral-ledger','grass-stage','straight-material','forest-native-wasm','controlled'):
  check(record['statuses'].get(k)==0,f+' failed or absent '+k)
 # A historical state-pin difference is a separate research result. Must be
 # unchanged for OFF; never rewrites old pins or grants release for ON.
 if f=='off':
  check(record['statuses'].get('native-history')==0,'OFF native historical pins drifted')
  check(record['statuses'].get('historical-replay')==0,'OFF actual original historical replay drifted')
 else:
  record['historicalReplayExit']=record['statuses'].get('historical-replay')
 ctrl=json_log(d/'controlled.log',9)
 if check(ctrl is not None and controlled(ctrl),f+' controlled actual rows missing or invalid'):
  full_control[f]={x['mode']:x for x in ctrl}
  for x in ctrl:record['controls'][x['mode']]=x['result']
  check(set(full_control[f])=={x['mode'] for x in base},f+' incorrect control fixture coverage')
 for name in case_names:
  rows=json_log(d/('field-'+name+'.log'),2)
  if not check(record['statuses'].get('field-'+name)==0 and rows is not None,f+' missing/failed actual field '+name):continue
  plan,actual=rows
  good=plan.get('name')==actual.get('name')==name and actual.get('kind')=='actual'
  good=good and actual['rows'][-1]['tick']==(115200 if plan['days']==12 else 38400)
  good=good and all(r['populationResidual']==[0,0] for r in actual['rows'])
  check(good,f+' actual field receipts incomplete: '+name)
  full_field[(f,name)]=rows
  record['worlds'][name]={'plan':plan,'actual':summary_field(actual['rows']),'wallMs':actual['wallMs'],'cpu':actual['cpu'],'peakRssKiB':actual['peakRssKiB']}
 if f=='off':
  stock=json_log(d/'stock-wet-450.log',2)
  check(record['statuses'].get('stock-wet-450')==0 and stock is not None,'OFF stock actual field missing')
  if stock is not None and (f,'wet-450') in full_field:
   candidate=full_field[(f,'wet-450')]
   check(stock[0]==candidate[0] and stock[1]['rows']==candidate[1]['rows'],'OFF fresh exact public stock vs patched complete actual D4 rows differ')
if 'off' in full_control:
 for x in base:
  q=full_control['off'].get(x['mode'])
  check(q is not None and q['allActualRowsSHA256']==x['allActualRowsSHA256'] and q['completeStateAndRngSeal']==x['completeStateAndRngSeal'],'OFF actual 1024 per-seed rows/state/RNG drift '+x['mode'])
for f in factor_names[1:]:
 if f not in full_control or 'off' not in full_control:continue
 rows=full_control[f]; form={}
 for mode,q in rows.items():
  old=full_control['off'][mode]['result'];actual=q['result']
  form[mode]={'miteDelta':actual['eligibleMite']-old['eligibleMite'],'predatorDelta':actual['eligiblePredator']-old['eligiblePredator'],'eligible':actual['eligible']}
 if f in ('mite','both'):
  for mode in ('fungus4','treeSeed4','leaf4-root','grass3-fungus1'):
   check(form[mode]['miteDelta']>0,f+' no actual expected alternate recruitment gain '+mode)
 elif f=='prey':
  check(form['leaf4-stem']['predatorDelta']<0,'prey-only no real zero-prey false-colony suppression')
 if f in ('prey','both'):
  check(rows['leaf4-stem']['result']['eligiblePredator']==0,f+' zero-prey canopy still recruits predator')
 check(rows['organic4']['result']['eligibleMite']==0,f+' dry nonfood organic mints Mite')
 summary['comparisons'][f]={'controlled':form,'field':{}}
 for name in case_names:
  if (f,name) not in full_field or ('off',name) not in full_field:continue
  pa,a=full_field[(f,name)];pb,b=full_field[('off',name)]
  check(pa==pb,f+' different paid opening, no valid comparison '+name)
  for r,t in zip(a['rows'],b['rows']):
   check(r['tick']==t['tick'] and sum(r['water'])==sum(t['water']) and sum(r['minerals'])==sum(t['minerals']),f+' resource/tick mismatch '+name)
  diffs=[]
  for r,t in zip(a['rows'],b['rows']):
   diffs.append({'tick':r['tick'],**{k:r[k]-t[k] for k in ('germ','grassBirths','grass','seed','fungus','mites','predators')},
    'trueMiteBirths':r['actualBirths'][0]-t['actualBirths'][0],'truePredatorBirths':r['actualBirths'][1]-t['actualBirths'][1],
    'naturalMiteArrivals':r['actualArrivals'][5]-t['actualArrivals'][5],'naturalPredatorArrivals':r['actualArrivals'][6]-t['actualArrivals'][6],
    'miteDeathsByCause':[x-y for x,y in zip(r['actualDeathsByCause'][:5],t['actualDeathsByCause'][:5])],
    'treeDelta':[x-y for x,y in zip(r['trees'],t['trees'])],'poolDelta':[x-y for x,y in zip(r['pool'],t['pool'])]})
  summary['comparisons'][f]['field'][name]=diffs
summary['qualification']='HOLD: research only; positive and mixed-negative effects retained, no claim of LIFE-120, tenfold normal lifetime, default release, browser or live-device acceptance.'
print(json.dumps(summary,indent=2))
if summary['missingOrFailed']:sys.exit(1)
