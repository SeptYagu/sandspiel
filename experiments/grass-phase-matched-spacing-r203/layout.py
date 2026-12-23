from pathlib import Path
from collections import Counter
import json,sys
base=list(range(76,76+3*100,3))
def profile(pos):
 xs=sorted(pos);g=[b-a for a,b in zip(xs,xs[1:])]
 return (sum(v<=3 for v in g),max(g),sum(xs))
orig=frozenset(base);cur=set(orig);positions={x:x for x in base}
while True:
 a,b,_=profile(cur);best=None
 for x in sorted(cur):
  for y in (x-192,x+192):
   if not 6<=y<=442 or y in cur:continue
   n=(cur-{x})|{y};p=profile(n)
   if p[:2]>=(a,b):continue
   key=(*p[:2],abs(p[2]-profile(orig)[2]),x,y)
   if best is None or key<best[0]:best=(key,n,x,y)
 if best is None:break
 _,cur,x,y=best;old=next(k for k,v in positions.items() if v==x);positions[old]=y
spread=[positions[x] for x in base]
assert set(spread)==cur and len(cur)==len(spread)==100
assert all((a-b)%192==0 for a,b in zip(base,spread))
assert Counter(a%192 for a in base)==Counter(a%192 for a in spread)
assert profile(orig)==(99,3,22450) and profile(cur)==(72,9,22450)
result=dict(width=449,height=41,base=base,spread=spread,absPhaseCycle=192,baseProfile=profile(orig),spreadProfile=profile(cur),
            row=14,changed=sum(a!=b for a,b in zip(base,spread)))
assert result["changed"]==14
Path(sys.argv[1]).write_text(json.dumps(result,sort_keys=True,separators=(",",":"))+"\n")
