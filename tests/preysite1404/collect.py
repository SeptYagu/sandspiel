"""Aggregate only preregistered development arms; never assert improvement or replace a null with a rerun."""
from pathlib import Path as P
from collections import Counter
import json,sys
def get(p):return json.loads(p.read_text())
def series(dir):
 r=get(dir/'arm.json');d=get(dir/'diagnostic.json');f=r['f0'];kids=r['f1']
 units=d['units'];pred=[u for u in units if u['species']=='Predator'];fung=[u for u in units if u['species']=='Fungus']
 incoming=[u for u in pred if u['from']=='arrival'];births=[u for u in pred if u['from']=='offspring']
 assert len(incoming)==d['visits'][7]
 assert all((u['food'][4]>0)==(u['first_meal_age'] is not None) for u in pred)
 counts=[day['stats'][25:27] for day in r['days']];assert len(counts)==6 and all(c==counts[0] for c in counts),counts
 daily=[day['records'] for day in r['days']]
 assert len(pred)==len(incoming)+len(births) and sum(u['end'] is None for u in pred)==daily[-1][4][0]
 a=dict(env=r['env'],season=r['season'],size=r['size'],visits=d['visits'],
     immigrants=len(incoming),fed=sum(u['food'][4]>0 for u in incoming),meal=sum(u['food'][4] for u in pred),
     children=len(births),children_end=sum(u['end'] is None for u in births),alive=daily[-1][4][0],first_meals=[u['first_meal_age'] for u in incoming if u['first_meal_age'] is not None],
     predators=[(u['from'],u['birth'],u['end'],u['food'][4]) for u in pred],
     fungus=[len(fung),sum(u['end'] is None for u in fung),sum(u['from']=='offspring' for u in fung)],mites=daily[-1][3],
     f0_alive=sum(bool(g['plant'] and g['plant']['alive']) for g in f),f0_root=sum(bool(g['plant'] and g['plant']['retained']) for g in f),
     f1_emitted=len(kids),f1_root=sum(bool(g['plant'] and g['plant']['proven']) for g in kids),totals=counts)
 return a
if __name__=='__main__':
 root=P(sys.argv[1]);summary={}
 for env,season in [('grassland',2),('mountain',1),('wetland',2),('grassland',0)]:
  for name in ['v264','long','prey','both']:
   key=f'{env}-{season}-{name}';a=series(root/key);summary[key]=a
   assert [a['env'],a['season']]==[env,season]
   assert a['totals']==summary[f'{env}-{season}-v264']['totals']
   print('P1',key,json.dumps({k:v for k,v in a.items() if k not in ('predators','totals')}),a['totals'][0],flush=True)
 (root/'summary.json').write_text(json.dumps(summary,indent=2))
