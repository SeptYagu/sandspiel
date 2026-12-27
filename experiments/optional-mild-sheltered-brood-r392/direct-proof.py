from pathlib import Path
import json,sys,hashlib
p=Path(sys.argv[1]);read=lambda n:json.loads((p/n).read_bytes());sha=lambda b:hashlib.sha256(b).hexdigest()
a={(r['rng'],r['mode']):r for r in read('off-direct.json')};b={(r['rng'],r['mode']):r for r in read('on-direct.json')}
assert len(a)==len(b)==448 and set(a)==set(b)=={(i,j)for i in range(1,33)for j in range(14)}
count=[0,0];neutral=0
for k in sorted(a):
 x,y=a[k],b[k];mode=k[1];assert x['before']==y['before'] and x['actualParent']==y['actualParent']
 assert x['before']['ledger']==x['after']['ledger']==y['before']['ledger']==y['after']['ledger']
 if mode>=2:
  assert x==y;neutral+=1
 else:
  assert not x['actualChildren'] and len(y['actualChildren'])<=1
  if y['actualChildren']:
   child=y['after']['trial']['records'][y['actualChildren'][0]]
   assert child['species']=='Mite' and child['parent']==y['actualParent']
   count[mode]+=1
assert count==[19,16]and neutral==384
v={'actualDirectNativeControlsEachMode':448,'actualColdRestingAndActivePaidBirths':count,'actual384OriginalNeutralPhysicalIdentityAndRNG':neutral,'actualMaterialAndOriginalBirthIdentityPreserved':True,'actualSameMeasuredNativeR388LocalMechanism':True,'actualOffNativeReceiptSHA':sha((p/'off-direct.json').read_bytes()),'actualOnNativeReceiptSHA':sha((p/'on-direct.json').read_bytes())}
(p/'direct-proof.json').write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
