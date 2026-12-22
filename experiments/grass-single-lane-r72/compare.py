from pathlib import Path
import re,sys,json
proof={}
matcher=re.compile(r'(?:^|^test [A-Za-z0-9_:]+ \.\.\. )R72_GUARD ')
for l in Path(sys.argv[1]).read_text().splitlines():
    if (m:=matcher.match(l)):
        r=json.loads(l[m.end():]);assert r['kind'] not in proof;proof[r['kind']]=r
assert set(proof)=={'same_fall_and_distance','physical_quarter_area','ordinary_root_and_whole_meal','hard_negative'}
a=proof['same_fall_and_distance']; assert len(a['actualAdoption'])==len(a['physicalMove'])==1 and a['newIds']==0 and a['closed']
m,=a['physicalMove'];assert m[0]==a['actualAdoption'][0][0] and m[1][0]==m[2][0] and m[1][1]+1==m[2][1]
b=proof['physical_quarter_area']; q=b['actualSlots'];assert len(q)==2 and len(set(r[1] for r in q))==2
assert q[0][0][0]//4==q[1][0][0]//4 and q[0][0][1]==q[1][0][1] and q[0][0][0]!=q[1][0][0]
assert b['newIds']==0 and b['pairedWAndN']
c=proof['ordinary_root_and_whole_meal'];assert c['closed'] and c['oldBehaviors']
assert [c[x] for x in ('rootEnergy','rootWater','rootReserve','realNaturalMealEnergy','realNaturalMealWater','realNaturalMealN')]==[55,3,2,30,2,2]
assert proof['hard_negative']['sameStock'] and proof['hard_negative']['replacement'] is False
out=dict(label='R72_EXACT_SAME_BODY_QUARTER_WIDTH_ONLY',actualNewSeeds=0,production=False,normalEcologyAdmission=False,proof=proof)
Path(sys.argv[2]).write_text(json.dumps(out,sort_keys=True,indent=2)+'\n')
print(out['label'])
