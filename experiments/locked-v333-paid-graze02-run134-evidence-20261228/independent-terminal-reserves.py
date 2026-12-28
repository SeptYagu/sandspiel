"""Exact final tissue state for each of the one hundred founder IDs; do not infer cause of a reserve shortage from this record."""
from pathlib import Path
import sys,json,collections
def one(path):
 data=json.loads((Path(path)/'actual-terminal-trial.json').read_text());assert not data['no_expiry']
 rates=collections.defaultdict(collections.Counter);windows=collections.defaultdict(list);items=collections.defaultdict(collections.Counter)
 for i,v in enumerate(data['records'][:100]):
  assert v['species']=='Plant'and v['parent']is None and not v['arrival']
  if v['finish']is None:k='stillLiving';continue
  t,k=v['finish'];j,c,age=v['endpoint'];assert c['species']=='Plant' and t>=v['birth'];e,w,n=c['ra'],c['rb']&15,c['rb']>>4
  g=rates[k];g['n']+=1;g['Wzero']+=int(w==0);g['Nzero']+=int(n==0);g['WandNzero']+=int(w==n==0);g['bothPresent']+=int(w>0 and n>0);g['E23to45FoodSideOnly']+=int(23<=e<=45);g['E1or2']+=int(e in [1,2]);g['endByD3']+=int(t<=v['birth']+3*9600);g['endD3to20']+=int(v['birth']+3*9600<t<=v['birth']+20*9600);g['endAfterD20']+=int(t>v['birth']+20*9600)
  items[k][str((e,w,n))]+=1
 return {k:dict(v,finalTissueEWNFrequencies=items[k])for k,v in rates.items()}
print(json.dumps({'prior':one(sys.argv[1]),'new':one(sys.argv[2]),'label':'Actual last individual tissue and recorded category; sampled stock is before final update, not proof of why food, water, or mineral was scarce.'},indent=2))
