"""Summarize read-only native observations; exact matched-age comparison."""
import json, sys
from collections import Counter
from pathlib import Path
p=Path(sys.argv[1]); worlds={}; evidence={}
for l in p.read_text().splitlines():
 if 'FX {' not in l: continue
 e=json.loads(l.split('FX ',1)[1]); k=e['k']
 if k=='world':
  w=(e['seed'],e['off']);worlds[w]=[e]; continue
 worlds[w].append(e)
assert len(worlds)==10
for (seed,off),ev in sorted(worlds.items()):
 head=ev[0]; start=head['start']; first=head['first']
 def t(e):return e['s']-start
 natives=[(i,e) for i,e in enumerate(ev) if e['k']=='kill' and t(e)==first and not e['v']['arrival'] and e['v']['parent'] is None]
 assert natives
 witnesses=[(t(e),e['hash']) for e in ev if e['k']=='witness' and e['exact_bytes']]
 assert [v[0] for v in witnesses]==[137,9737]
 wout={'seed':seed,'off':off,'witnesses':witnesses,'kills':[]}
 for idx,kill in natives:
  prior=ev[:idx];id=kill['v']['id']; aid=kill['a']['id']
  def fmt(g):
   adj=g['adj'];return {'id':g['life']['id'],'xy':g['xy'],'e':g['e'],'w':g['water'],'temp':g['t'],'threat':g['threat'],'grass':sum(a[2]=='Plant' for a in adj),'fungus':sum(a[2]=='Fungus' for a in adj),'passable':sum(a[3] for a in adj),'flee_exits':[a[:3] for a in adj if a[6]],'own_support':g['ground']}
  prey=next(g for g in kill['group'] if g['life']['id']==id)
  moves=[(t(e),e['k'],e['xy'],e['dest']) for e in prior if e['k'] in ('flee','fall','target','wander') and e['id']==id and first-96<=t(e)]
  acts=[(t(e),e['xy'],e['e_after'],e['rest']) for e in prior if e['k']=='action' and e['id']==id and first-96<=t(e)]
  charges=[(t(e),e['e'],e['e_after'],e['cost']) for e in prior if e['k']=='action' and e['id']==aid and e['cost']>0]
  atk=[(t(e),e['xy'],e['e_after']) for e in prior if e['k']=='action' and e['id']==aid and t(e)>=first-16]
  k={'elapsed':first,'attacker':kill['a'],'attacker_xy':kill['axy'],'attacker_energy':kill['ae'],'prey':fmt(prey),'matched':[fmt(g) for g in kill['group'] if g['life']['id']!=id],'prey_moves_96':moves,'prey_updates_96':acts,'attacker_updates_16':atk,'observed_attacker_payments':charges}
  wout['kills'].append(k)
 snap=next(e for e in ev if e['k']=='snapshot' and t(e)==1535)
 wout['snapshot1535']=[fmt(g) for g in snap['group']]
 evidence[(seed,off)]=wout
 print('FX-FACT '+json.dumps({'seed':seed,'off':off,'t':first,'v':id,'a':kill['a'],'ae':kill['ae'],'coords':[kill['axy'],prey['xy']],'grass':k['prey']['grass'],'flee_exits':k['prey']['flee_exits'],'lastmoves':moves[-3:],'lastupdates':acts[-3:],'charges':charges[-4:],'controls':[(g['id'],g['grass'],len(g['flee_exits'])) for g in k['matched']],'state_bytes_equal_at':[a for a,b in witnesses]},separators=(',',':')))
for seed in range(8,13):
 a=evidence[seed,False];b=evidence[seed,True];assert a['kills']==b['kills'] and a['snapshot1535']==b['snapshot1535']
print('FX-PAIRS 5/5 mode pairs same native encounters and matched geometry; 20 full archived state witnesses and 10 initial digests')
Path('founder-exposure.json').write_text(json.dumps(list(evidence.values()),indent=2))
