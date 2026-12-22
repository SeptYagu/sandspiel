import json
import re
import sys
from pathlib import Path
s=Path(sys.argv[1]).read_text()
assert s.count("test result: ok. 1 passed; 0 failed;")==1
v,=re.findall(r"(?m)^(?:test [a-zA-Z0-9_:]+ \.\.\. )?R94_NATIVE (\{[^\n]+\})$",s)
r=json.loads(v)
assert r["negativeOutward"]==["wall","stone","immediate-dry","real-bank-slot"]
assert r["noneCountedAsNewSeed"] is True
assert r["noOccupiedGridOrSiblingReplacement"] is True
paired=r["independentActualPayingRootExtensions"]
assert [t["rng"] for t in paired]==[53021,73973] and len(paired)==2
for t in paired:
    root,seed,born,at,origin,target,bed,n0,n1,w0,w1,count=t["paidOriginalLateralAdult"]
    assert born>9672 and at>born
    assert root!=seed and root!=t["retainedOriginalSibling"] and count>=2
    assert (origin,target,bed)==(77,65,66) and n0==n1+1 and w0>=0 and w1>0
    assert t["actualRooted320Tick"]==at+320
    assert t["openedAtRealNativeEnergy"]>=55 and born < t["openingActualTick"] < at
    assert t["stockBlockedAtExactReceipt"] is True and t["exactAgePreserved"] is True
assert any(x["actualSameOwnerRootedVigorous7"] is True for x in paired)
out=dict(classification="R94_NATIVE_SAME_OWNER_OUTGROWTH_ONLY",native=r)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+"\n")
print(json.dumps(out,sort_keys=True))
