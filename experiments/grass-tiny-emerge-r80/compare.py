import json,re,sys
from pathlib import Path
d=Path(sys.argv[1]);out=Path(sys.argv[2])
def read(path,k):
    pat=re.compile(r'^(?:test [A-Za-z0-9_:]+ \.\.\. )?'+k+r' (\{.*\})$')
    (v,)=[json.loads(m.group(1)) for s in path.read_text().splitlines() if (m:=pat.fullmatch(s))]
    return v
old=read(d/'compact.log','R78_NATIVE')
assert old==dict(stockSingleSeed=1,oldRealTinyBirths=8,fixedRealTinyBirths=4,sameNativePass=9672,actualBlockedLiveLowerHead=1,
                 rootedLivingOwnerRetained=True,oneHeadControlSame=True,onePhaseLaterSame=True,disabledStateEqual=True,worldMaterialClosed=True)
v=read(d/'native.log','R80_NATIVE')
assert [v[k] for k in ('stockSameActualVigor','tinyLegacyVigor','tinyStockVigor')]==[55,19,55]
assert v['unchangedMaterialAndFirstTransition'] is True and v['trueTinyWithoutMineralNoShortCircuit'] is True
t=v['d1AndD7SameOwnerCases']
assert [w['seed'] for w in t]==[53021,44003,77903,157589]
for w in t:
    k=w['germinations']
    assert type(k) is int and k>=0
    for age in ['d1','d7']:
        assert len(w[age])==2
        for pair in w[age]:
            assert len(pair)==2 and all(type(x) is int for x in pair) and 0<=pair[1]<=pair[0]<=k
counts=lambda age,idx:[sum(k[age][i][idx] for k in t) for i in (0,1)]
root=counts('d1',0);edible=counts('d7',1)
qualified=(sum(w['germinations']>0 for w in t)>=2 and root[1]>=root[0] and edible[1]>edible[0]
           and all(w['d7'][1][1]>=w['d7'][0][1] for w in t))
v={'label':'R80_PAID_TINY_EMERGENCE_VIGOR_QUALIFIES_FOR_FIELD_ONLY' if qualified else 'R80_PAID_TINY_EMERGENCE_VIGOR_NOT_ADMITTED',
   'mechanism':v,'legacyPhysicalGuard':old,'actualDay1Rooted':root,'actualDay7Edible':edible,'release':False}
out.write_text(json.dumps(v,sort_keys=True,indent=2)+'\n')
print(v['label'])
