#!/usr/bin/env python3
"""Require exact true transport parity except one real paid N transfer."""
from pathlib import Path
import copy,json,sys,collections
def parse(p):
 d={}
 for l in Path(p).read_text().splitlines():
  if 'ACTUAL_SECOND_RESERVE_CONTROL ' in l:
   r=json.loads(l.split('ACTUAL_SECOND_RESERVE_CONTROL ',1)[1]);k=(r['case'],r['seed']);assert k not in d;d[k]=r
 assert set(d)=={(c,s)for c in range(18)for s in range(1,33)}
 return d
def true_seeds(r):
 t=r['afterFiniteBranch']['trial']['records'];owner=r['owner']
 seeds=[dict(id=i,birth=x['birth'])for i,x in enumerate(t)if x['species']=='Seed'and x['parent']==owner]
 assert r['trueDirectSeedIds']==seeds and all(5376<=x['birth']<=5880 for x in seeds)
 assert t[owner]['species']=='Plant'and t[owner]['parent']is None
 return len(seeds)
def verify_pay(r,n):
 p,=r['receipts'];assert p['owner']==r['owner']and p['rootSite']==r['root']and p['donorSite']==r['donor']
 assert (p['rootMineralBefore'],p['rootMineralAfter'])==(n,n+1)
 assert p['rootWater']>0 and p['donorWater']>0 and p['donorTemperature']>0 and p['donorMineralBefore']==p['donorMineralAfter']+1
 x=r['afterTransport'];i=r['root'];j=r['donor'];assert x['cells'][i][2]//16==n+1 and x['cells'][j][1]//16==p['donorMineralAfter']
def total(r):
 return [r[k]['stock']for k in('before','afterTransport','afterFiniteBranch')]
off,on=map(parse,sys.argv[1:3]);out=[];neg=pay=oldpay=0;counts=collections.Counter()
for key,a in sorted(off.items()):
 b=on[key];case,seed=key;assert not a['enabled']and b['enabled']and a['before']==b['before']
 assert a['root']==b['root']and a['donor']==b['donor']and a['owner']==b['owner']
 assert len(set(map(tuple,total(a)+total(b))))==1
 for r in (a,b):
  assert r['before']['rng']==r['afterTransport']['rng']
  assert r['before']['trial']==r['afterTransport']['trial']
  assert r['before']['birth']==r['afterTransport']['birth']and r['before']['temperature']==r['afterTransport']['temperature']
 extra=case in (0,1,2,11,12,13,16)
 if extra:
  assert not a['receipts'];verify_pay(b,1);pay+=1
  expected=copy.deepcopy(a['afterTransport']);i=a['root'];j=a['donor']
  an=expected['cells'][i];dn=expected['cells'][j]
  assert an[0]==11 and dn[0]==23 and an[2]//16==1 and dn[1]//16>=1
  an[2]+=16;dn[1]-=16
  assert expected==b['afterTransport']
 else:
  assert a['receipts']==b['receipts'] and a['afterTransport']==b['afterTransport'] and a['afterFiniteBranch']==b['afterFiniteBranch'];neg+=1
  if case==3:verify_pay(a,0);verify_pay(b,0);oldpay+=1
  else:assert not a['receipts']
 old,new=true_seeds(a),true_seeds(b)
 counts['oldTrueSeed']+=old;counts['newTrueSeed']+=new
 counts['increase']+=new>old;counts['decrease']+=new<old;counts['equal']+=new==old
 out.append(dict(case=case,seed=seed,actualSecondPayment=extra,oldOriginalPaid=a['receipts'],newActualPaid=b['receipts'],oldFiniteBranchSeeds=a['trueDirectSeedIds'],newFiniteBranchSeeds=b['trueDirectSeedIds']))
assert (pay,neg,oldpay)==(224,352,32)
print(json.dumps(dict(scope="Actual native controlled root transfer and finite original branch exposure only; not ordinary ecology or qualification",actualPairs=len(out),actualSecondPayments=pay,exactUnchangedPairs=neg,originalN0PaymentsEachArm=oldpay,protectedLastSeedPairs=64,actualFiniteBranchComparison=dict(counts),comparisons=out),indent=2))
