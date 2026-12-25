"""Actual dead-litter mineral only, never counted as dietary energy or water."""
from pathlib import Path
import sys,json,collections
P=Path(__file__).resolve().parent;root=P.parent/'mite-f0-diet-producer-r307'/'review.py'
s=root.read_text().split("\nif sys.argv[1]=='summary':",1)[0]
s=s.replace("('control','crown','crown-wet')","('control','crown','crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter')").replace("if arm!='crown-wet':","if arm not in ('crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter'):")
s=s.replace('maintenance=drink=vent=0','maintenance=drink=vent=litter=0').replace('a0[2]+g[2]-b[2]','a0[2]+g[2]+q.get("litter_mineral",0)-b[2]').replace("maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent']","maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent'];litter+=q.get('litter_mineral',0)").replace('initial[2]+totals[2]-debit[2]','initial[2]+totals[2]+litter-debit[2]')
c={'__file__':str(root)};exec(compile(s,str(root),'exec'),c)
read=c['read'];one=c['one'];old_match=c['old_match'];check_seal=c['check_seal'];records=c['records'];r307=read(P.parent/'mite-f0-mineral-priority-r308'/'prior-combo.json');r310=read(P/'prior-r310b-cluster.json')
def litter(d):
 a=read(d/'window.json');q=a['actualLitterSupplements'];f0={x['id']:x['actualLifeAccount']['litter_mineral']for x in a['founders']};counts=collections.Counter()
 for r in q:
  aa,ab,z,b=(r[k]for k in ('actualMiteBefore','actualMiteAfter','actualLitterBefore','actualLitterAfter'))
  assert aa['species']==ab['species']=='Mite' and z['species']==b['species']=='Organic'
  assert aa['ra']==ab['ra'] and aa['rb']&15==ab['rb']&15 and aa['rb']>>4==0 and ab['rb']>>4==1
  assert z['ra']&15==b['ra']&15 and z['ra']>>4==1+(b['ra']>>4) and b['ra']>>4>=1
  assert z['rb']==b['rb'] and z['clock']==b['clock']
  assert [r['actualEnergyGain'],r['actualWaterGain'],r['actualMineralGain']]==[0,0,1] and r['actualRNGUnchangedDuringTransfer']
  if r['actualF0']:counts[r['actualMite']]+=1
 assert all(counts[i]==q for i,q in f0.items()) and all(i in f0 for i in counts)
 return {'actualAllLitterMineralTransfers':len(q),'actualF0LitterMineralTransfers':sum(f0.values()),'actualF0LitterBeneficiaries':sum(v>0 for v in f0.values()),'actualNoLitterEnergyOrWater':True,'actualFoundersNeverReceivedAnyMineralIncludingLitter':sum(x['actualLifeAccount']['food_gain'][2]+x['actualLifeAccount']['litter_mineral']==0 for x in a['founders'])}
if sys.argv[1]=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[]
 for env in ('grassland','wetland'):
  d=A/f'r313-f0-{env}';check_seal(d);r=read(d/'summary.json');assert r['environment']==env and r['arm']=='crown-wet-litter'
  q=one(d/'window.json');assert all(r[k]==v for k,v in q.items());assert all(r[k]==v for k,v in litter(d).items());rows.append(r)
 (B/'summary.json').write_text(json.dumps({'actualTwoNewF0Fields':rows,'actualNoProduction':True,'actualComparableHistoricalSource':'5cb81060dec156b9c3192f00fdd579b1a1d6621c'},indent=2,sort_keys=True)+'\n')
else:
 old,prior,cluster,new=map(Path,sys.argv[1:]);r=old_match(old,new,one(new/'window.json'));env=r['environment']
 for d,L,arm in ((prior,r307,'crown-wet'),(cluster,r310,'surplus-cluster')):
  assert check_seal(d)==L[env]['members']
  assert records(d,'MITE_F0_START')==records(new,'MITE_F0_START') and records(d,'MITE_F0_PLACED')==records(new,'MITE_F0_PLACED')
  assert (d/'opening.json').read_bytes()==(new/'opening.json').read_bytes();assert (d/'source').read_text().splitlines()[1:]==(new/'source').read_text().splitlines()[1:]
  p=read(d/'summary.json');assert p['arm']==arm;v=one(d/'window.json');assert all(p[k]==q for k,q in v.items())
  r['actualPreviousCrownWet'if arm=='crown-wet'else'actualPreviousR310bCluster']=p
 assert 'MITE_WINDOW_NEUTRAL' in(new/'neutral.log').read_text()
 r.update(litter(new));(new/'summary.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
