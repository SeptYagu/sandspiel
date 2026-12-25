"""Actual mild hydrated maintenance payments; keep real litter mineral, separate same-state debit counterfactual."""
from pathlib import Path
import sys,json,collections
P=Path(__file__).resolve().parent;root=P.parent/'mite-f0-diet-producer-r307'/'review.py'
s=root.read_text().split("\nif sys.argv[1]=='summary':",1)[0]
s=s.replace("('control','crown','crown-wet')","('control','crown','crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter','crown-wet-demand','crown-wet-litter-demand')").replace("if arm!='crown-wet':","if arm not in ('crown-wet','crown-wet-mineral','surplus-foliage','surplus-cluster','crown-wet-litter','crown-wet-demand','crown-wet-litter-demand'):")
s=s.replace('maintenance=drink=vent=0','maintenance=drink=vent=litter=0').replace('a0[2]+g[2]-b[2]','a0[2]+g[2]+q.get("litter_mineral",0)-b[2]').replace("maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent']","maintenance+=q['maintenance'];drink+=q['drinking'];vent+=q['vent'];litter+=q.get('litter_mineral',0)").replace('initial[2]+totals[2]-debit[2]','initial[2]+totals[2]+litter-debit[2]')
c={'__file__':str(root)};exec(compile(s,str(root),'exec'),c)
read=c['read'];one=c['one'];old_match=c['old_match'];check_seal=c['check_seal'];records=c['records'];r307=read(P.parent/'mite-f0-mineral-priority-r308'/'prior-combo.json');r313=read(P/'prior-r313-lock.json')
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
def actual_discounts(doc):
 rows=doc['actualMiteDiscountReceipts'];counts=collections.defaultdict(lambda:[0,0,0])
 found={x['id']:x['actualLifeAccount']for x in doc['founders']};seen=set()
 for x in rows:
  i=x['parent'];a,b=x['before'],x['after'];d=x['actualDebit'];old=x['oldPolicyCounterfactualDebit'];phase=x['paidPhase'];stride=x['stride']
  assert i in found and (i,x['tick'])not in seen;seen.add((i,x['tick']))
  assert stride==84 and phase%stride==0 and (phase//stride)%2==0 and x['tick']//8==phase
  assert 3<=x['temperature']<=42 and a[1]>0 and a[1:]==b[1:]
  assert a[0]-b[0]==d and 0<=old-d<=1 and old<=a[0]
  q=counts[i];q[0]+=1;q[1]+=d;q[2]+=old
 for i,f in found.items():
  n,d,old=counts[i]
  assert [n,d,old]==[f['discounted_payments'],f['discounted_actual_debit'],f['discounted_same_state_counterfactual_debit']]
  assert d<=f['maintenance']
 return {'actualDiscountedF0Payments':len(rows),'actualF0Beneficiaries':sum(v[0]>0 for v in counts.values()),
         'actualDiscountedF0Debits':sum(v[1]for v in counts.values()),
         'sameStateOldPolicyCounterfactualDebits':sum(v[2]for v in counts.values()),
         'sameStateCounterfactualAvoidedUnits':sum(v[2]-v[1]for v in counts.values()),
         'actualNoWaterMineralOrFoodCredit':True}

if sys.argv[1]=='summary':
 A,B=map(Path,sys.argv[2:]);rows=[]
 for env in ('grassland','wetland'):
  for arm in ('crown-wet-demand','crown-wet-litter-demand'):
   d=A/f'r315-f0-{env}-{arm}';check_seal(d);r=read(d/'summary.json');assert r['environment']==env and r['arm']==arm
   w=read(d/'window.json');q=one(d/'window.json');assert all(r[k]==v for k,v in q.items())
   assert all(r[k]==v for k,v in litter(d).items()) and all(r[k]==v for k,v in actual_discounts(w).items());rows.append(r)
 (B/'summary.json').write_text(json.dumps({'actualFourNewF0Fields':rows,'actualNoProduction':True,'actualComparableHistoricalSource':'5cb81060dec156b9c3192f00fdd579b1a1d6621c'},indent=2,sort_keys=True)+'\n')
else:
 old,prior,detrital,new=map(Path,sys.argv[1:]);r=old_match(old,new,one(new/'window.json'));env=r['environment']
 for d,L,arm in ((prior,r307,'crown-wet'),(detrital,r313,'crown-wet-litter')):
  assert check_seal(d)==L[env]['members']
  assert records(d,'MITE_F0_START')==records(new,'MITE_F0_START') and records(d,'MITE_F0_PLACED')==records(new,'MITE_F0_PLACED')
  assert (d/'opening.json').read_bytes()==(new/'opening.json').read_bytes();assert (d/'source').read_text().splitlines()[1:]==(new/'source').read_text().splitlines()[1:]
  p=read(d/'summary.json');assert p['arm']==arm;v=one(d/'window.json');assert all(p[k]==q for k,q in v.items())
  if arm=='crown-wet-litter':assert all(p[k]==v for k,v in litter(d).items())
  r['actualPreviousCrownWet'if arm=='crown-wet'else'actualPreviousR313Litter']=p
 assert 'MITE_WINDOW_NEUTRAL' in(new/'neutral.log').read_text()
 w=read(new/'window.json');r.update(litter(new));r.update(actual_discounts(w))
 if r['arm']=='crown-wet-demand':assert r['actualAllLitterMineralTransfers']==0
 r['actualPairedBaseArm']='crown-wet' if r['arm']=='crown-wet-demand' else 'crown-wet-litter'
 (new/'summary.json').write_text(json.dumps(r,indent=2,sort_keys=True)+'\n')
