"""Actual 480 native direct update records in both exact compiled feature modes."""
import json,sys
from pathlib import Path
P=Path('proof');tag='MITE_EARLY_DETRITAL_REAL_CASE '
def rows(p):
 a=[json.loads(l[len(tag):])for l in p.read_text().splitlines()if l.startswith(tag)];m={(r['seed'],r['mode']):r for r in a};assert len(a)==len(m)==480;return m
A=rows(P/'control-native-full.log');B=rows(P/'candidate-native-full.log');assert A.keys()==B.keys();counts=[0]*10
for (seed,mode),a in A.items():
 b=B[seed,mode];assert a['priorRng']==b['priorRng'] and a['material']==b['material'] and a['litterBefore']==b['litterBefore'] and a['rootMiteBefore']==b['rootMiteBefore']
 if mode>=2:assert a==b;counts[mode]+=1;continue
 old,new=a['litterAfter'],b['litterAfter'];assert old['species']==new['species']=='Organic'and old['ra']>>4==2 and new['ra']>>4==1 and old['ra']&15==new['ra']&15 and (old['rb'],old['clock'])==(new['rb'],new['clock'])
 if mode==1:
  assert a['livingMites']==b['livingMites']==1 and a['livingMiteStoredN']==0 and b['livingMiteStoredN']==1 and a['birth']==b['birth'] and a['heat']==b['heat'] and a['actualRng']==b['actualRng']
  m=[i for i,x in enumerate(a['cells'])if x['species']=='Mite'];assert len(m)==1 and b['cells'][m[0]]['species']=='Mite';j=3*9+4
  for k,(x,y)in enumerate(zip(a['cells'],b['cells'])):
   if k==m[0]:assert x['rb']&15==y['rb']&15 and x['rb']>>4==0 and y['rb']>>4==1 and {a:b for a,b in x.items()if a!='rb'}=={a:b for a,b in y.items()if a!='rb'}
   elif k!=j:assert x==y
 else:assert a['livingMites']==1 and b['livingMites']in(1,2)and b['livingMiteStoredN']+b['livingMites']==2
 counts[mode]+=1
assert counts==[48]*10
(P/'direct-proof.json').write_text(json.dumps({'actualDirectNativePaidOriginalDueContexts':48,'actualDirectNativeEarlierPaidContextsNoImmediateBirth':48,'actualDirectNativeNeutralContexts':384,'actualSameDependencyControl':True,'actualMaterialAndOriginalBroodAndRNG':True},indent=2,sort_keys=True)+'\n')
