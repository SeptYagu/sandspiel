"""Compare exact current independent native OFF and ON physical maintenance fixtures."""
from pathlib import Path
import sys,json
A,B=map(Path,sys.argv[1:]);prefix='MITE_MILD_MAINTENANCE_REAL_CASE '
def rows(p):
 v=[json.loads(l[len(prefix):])for l in p.read_text().splitlines()if l.startswith(prefix)];assert len(v)==384
 d={(x['seed'],x['mode']):x for x in v};assert len(d)==384
 return d
a,b=rows(A),rows(B);assert a.keys()==b.keys();paid=deferred=neutral=0
for k in a:
 x,y=a[k],b[k];i=x['index'];assert x['material']==y['material'] and x['before']==y['before']
 mode=x['mode']
 if mode in (0,7):
  assert all(x['cells'][j]==y['cells'][j]for j in range(len(x['cells']))if j!=i)
  X,Y=x['cells'][i],y['cells'][i]
  if mode==0:
   assert X['species']==Y['species']=='Mite' and (X['ra'],Y['ra'])==(93,94) and X['rb']==Y['rb']
   assert x['birth']==y['birth']and x['heat']==y['heat']and x['rng']==y['rng'];paid+=1
  else:
   assert X['species']=='Organic' and Y['species']=='Mite' and Y['ra']==1 and Y['rb']==x['before']['rb'];deferred+=1
 else:assert x==y,k;neutral+=1
assert(paid,deferred,neutral)==(48,48,288)
print(json.dumps({'actualNativePairs':384,'actualOneUnit':paid,'actualDeferredExhaustion':deferred,'actualNeutralOtherCases':neutral},indent=2))
