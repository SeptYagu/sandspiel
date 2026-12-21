"""Keep the original file intact; extract exact 12+1 native markers from copies."""
from pathlib import Path
import re,sys,json
p=Path(sys.argv[1]);dst=Path(sys.argv[2])
s=p.read_text()
assert re.search(r'^test result: ok\. 2 passed; 0 failed;',s,re.M)
mk=("FUNGUS_WARM_FAST_BOUNDARY","FUNGUS_WARM_FAST_RECOVERY")
ns=("warm_fungal_fast_wait_only_existing_maintenance","warm_fungal_fast_wait_for_existing_falling_litter")
pat=r'^test botany::fungus_warm_fast::('+'|'.join(ns)+r') \.\.\. ('+'|'.join(mk)+r') '
def tidy(m):
    assert ns.index(m.group(1))==mk.index(m.group(2))
    return m.group(2)+" "
clean,n=re.subn(pat,tidy,s,flags=re.M)
assert n in (0,1,2)
for a,count in zip(mk,(12,1)):
    orig=[i.split(a+" ",1)[-1] for i in s.splitlines() if a+" " in i]
    fixed=[i.split(a+" ",1)[-1] for i in clean.splitlines() if i.startswith(a+" ")]
    assert len(fixed)==count and fixed==orig
    for row in fixed: json.loads(row)
dst.write_text(clean)
