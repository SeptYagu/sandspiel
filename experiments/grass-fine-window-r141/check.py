from collections import Counter
from pathlib import Path
import json,sys
p,o=map(Path,sys.argv[1:])
cases=json.loads(p.read_bytes())
rs=[]
assert [x["evolution"] for x in cases]==[341771502,341771527,341771538,341771559]
for a in cases:
    assert a["phaseBudgetChecks"]==10800 and a["sameStateEveryDay"] is True
    assert len(a["budget"])==2 and all(x>0 for x in a["budget"])
    ids={r[1] for r in a["roots"]};assert ids
    input_ids=set(a["originalActualSeeds"]);assert len(input_ids)==4
    orig_ids={r[1] for r in a["roots"] if r[0] in input_ids};assert orig_ids
    assert all(r[1] in ids and (r[8]==0 and r[9]==3 or r[8]>0 and r[9]==r[8]-1) for r in a["trueBirths"])
    seen=set();totals=[0]*12;roots=Counter();s5=set();s10=set();s11=set();months=set()
    for id,day,v,birth,parent,terminal in a["observed"]:
        assert id in ids and (id,day) not in seen and parent is not None and birth>=0
        seen.add((id,day));assert len(v)==12 and all(x>=0 for x in v)
        assert v[0]>=v[1]>=v[2]>=max(v[3:10]) and min(v[3],v[4])>=v[5]
        assert min(v[5],v[7])>=v[10] and min(v[5],v[9])>=v[11]
        if id not in orig_ids:continue
        if v[5]:s5.add(id)
        if v[10]:s10.add(id)
        if v[11]:s11.add(id)
        if v[2]:months.add((id,day))
        roots[id]+=v[2]
        totals=[a+b for a,b in zip(totals,v)]
    assert totals[0]>0
    rs.append(dict(evolution=a["evolution"],roots=len(ids),originalRootedParents=len(orig_ids),qualifiedParents=len({i for i,k in roots.items() if k}),
       fundedParentDays=len(months),actualPhysicalBirths=len(a["trueBirths"]),clockWindowParents=len(s5),
       softAlternativesAtRealWindowParents=len(s10),verticalAlternativesAtRealWindowParents=len(s11),totals=totals))
support={k:sum(x[n]>=2 for x in rs) for k,n in (
    ("currentClockTemporalSize","qualifiedParents"),
    ("compatibleGasAtRealClock","softAlternativesAtRealWindowParents"),
    ("verticalOpeningAtRealClock","verticalAlternativesAtRealWindowParents"))}
status="R141_ALTERNATE_FINE_ROUTE_HAS_REPLICATED_EXPOSURE" if max(support["compatibleGasAtRealClock"],support["verticalOpeningAtRealClock"])>=2 else "R141_NO_REPLICATED_ALTERNATE_FINE_ROUTE"
o.write_text(json.dumps(dict(status=status,behaviorUnchanged=True,observedOnly=True,notASeedGain=True,
  tallyLabels=["physicalAlive","mature","eligibleResourceLight","eligibleDay","eligibleStride","originalCombinedWindow",
  "existingDestination","gasTransitOnly","ordinarySeedOnlyNotLegalGas","aboveIndependentClearanceOnly",
  "gasesInExactWindow","verticalInExactWindow"],cases=rs,replicatedSupport=support),indent=2,sort_keys=True)+"\n")
print(status)
