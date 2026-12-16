import collections,hashlib,json,re,sys
from pathlib import Path
TAG='BASIN_JOINT_ACCESS '
STEPS=80
HORIZON=5
seeds=(257,263,269,271,277,281)
rows=[json.JSONDecoder().raw_decode(s[len(TAG):])[0] for s in
      Path(sys.argv[1]).read_text().splitlines() if s.startswith(TAG)]
assert len(rows)==96
assert {(r['season'],r['seed'],r['ordinal']) for r in rows}=={
       (q,s,k) for q in range(4) for s in seeds for k in range(4)}
digest=hashlib.sha256(json.dumps(sorted((r['season'],r['seed'],r['id'],r['ticks'],r['outcome'])
     for r in rows),separators=(',',':')).encode()).hexdigest()
assert digest=='7d6ddca22d809613f67738c8d2c49c089751246631296eb7d03b4c9332dcee40',digest
pair=collections.defaultdict(set)
labels=['alive','temperature_barrier','neither','wet_only','food_only','separate_patches','joint',
        'food_any_temperature','potential_soil_bridge','joint_neighbor_water','joint_stored_water']
for r in rows:
    ticks=r['ticks']
    assert 0<ticks<HORIZON*9600 and r['outcome'] in ('Exhausted','Eaten')
    assert len(r['days'])==HORIZON
    assert re.fullmatch(r'[0-9a-f]{64}',r['paired_state'])
    pair[r['season'],r['seed']].add(r['paired_state'])
    for d,rs in enumerate(r['days']):
        assert len(rs)==len(labels) and all(type(x) is int and x>=0 for x in rs)
        assert rs[0]==max(0,min(STEPS,(ticks+119)//120-d*STEPS)),r
        assert sum(rs[1:7])==rs[0],r
        assert rs[4]+rs[5]+rs[6]<=rs[7]<=rs[0],r
        assert rs[8]<=rs[4]+rs[5]+rs[6] and max(rs[9:])<=rs[6],r
assert len(pair)==24 and all(len(v)==1 for v in pair.values())
for q in range(4):
    group=[r for r in rows if r['season']==q]
    for d in range(HORIZON):
        rr=[r['days'][d] for r in group]
        totals=dict(zip(labels,map(sum,zip(*rr))))
        print(json.dumps(dict(season=q,day=d+1,counts=totals,
          alive_founders=sum(r[0]>0 for r in rr),bridge_founders=sum(r[8]>0 for r in rr),
          joint_founders=sum(r[6]>0 for r in rr)),sort_keys=True))
