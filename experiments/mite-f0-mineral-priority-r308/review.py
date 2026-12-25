"""Exact original controls and two new ordinary mineral-choice worlds."""
import json,sys,hashlib,collections
from pathlib import Path
P=Path(__file__).resolve().parent;prev=P.parent/'mite-f0-diet-producer-r307'/'review.py'
scope={'__file__':str(prev)}
code=prev.read_text().split("if sys.argv[1]=='summary':",1)[0]
code=code.replace("('control','crown','crown-wet')","('control','crown','crown-wet','crown-wet-mineral')").replace("if arm!='crown-wet':","if arm not in ('crown-wet','crown-wet-mineral'):")
exec(compile(code,str(prev),'exec'),scope)
read=scope['read'];one=scope['one'];old_match=scope['old_match'];check_seal=scope['check_seal'];daytable=scope['daytable'];records=scope['records'];digest=scope['digest']
locks=read(P/'prior-combo.json')
def choices(d):
 a=read(d/'window.json');rows=a['actualMineralChoices'];by=collections.Counter();f0=0;gain=[0,0,0]
 for x in rows:
  assert x['oldIndex']!=x['j'] and x['before'][2]==0 and x['oldGain'][2]==0
  v=x['actualGain'];assert v==x['expectedGain'] and v[2]>0 and all(x['oldGain'][k]<=v[k]for k in (0,1))
  assert [x['actualAfter'][k]-x['before'][k]for k in range(3)]==v
  assert x['rank'] in (0,1,2)
  if x['rank']==0:assert x['actualPartial']
  if x['rank']==2:assert x['localActualSeeds']>=2
  if x['actualF0']:f0+=1;gain=[u+w for u,w in zip(gain,v)]
  by[str(x['rank'])]+=1
 return {'actualAllMiteMineralChoices':len(rows),'actualF0MineralChoices':f0,'actualF0ChoiceGainsEWN':gain,'actualChoiceRanks':dict(by)}
def summary(old,prior,new):
 r=old_match(old,new,one(new/'window.json'));env=r['environment']
 assert check_seal(prior)==locks[env]['members']
 assert records(prior,'MITE_F0_START')==records(new,'MITE_F0_START') and records(prior,'MITE_F0_PLACED')==records(new,'MITE_F0_PLACED')
 assert (prior/'opening.json').read_bytes()==(new/'opening.json').read_bytes()
 assert (prior/'source').read_text().splitlines()[1:]==(new/'source').read_text().splitlines()[1:]
 old_r=read(prior/'summary.json');assert old_r['arm']=='crown-wet'
 prev=one(prior/'window.json');assert all(old_r[k]==v for k,v in prev.items())
 assert old_r['actualDayTable'][0]==r['actualDayTable'][0]
 assert 'MITE_WINDOW_NEUTRAL' in(new/'neutral.log').read_text()
 r.update(choices(new));r['actualPreviousCrownWet']=old_r
 return r
if sys.argv[1]=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[]
 for env in ('grassland','wetland'):
  d=A/f'r308-f0-{env}';check_seal(d);r=read(d/'summary.json')
  assert r['environment']==env and r['arm']=='crown-wet-mineral'
  base=one(d/'window.json');assert all(r[k]==v for k,v in base.items())
  assert all(r[k]==v for k,v in choices(d).items());rows.append(r)
 (B/'summary.json').write_text(json.dumps({'realTwoNewMatchedOrdinaryF0Fields':rows,'actualNoProduction':True,'actualSource':'5cb81060dec156b9c3192f00fdd579b1a1d6621c'},indent=2,sort_keys=True)+'\n')
else:
 old,prior,new=map(Path,sys.argv[1:]);r=summary(old,prior,new);(new/'summary.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
