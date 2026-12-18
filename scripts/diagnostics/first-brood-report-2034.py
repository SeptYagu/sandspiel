import ast,collections,glob,hashlib,json,pathlib,sys,statistics
from pathlib import Path
def read(p,tag):return [json.loads(s[len(tag)+1:]) for s in Path(p).read_text().splitlines() if s.startswith(tag+' ')]
if sys.argv[1]=='parse':
    path,season,panel,moist,off,arm=sys.argv[2:];season=int(season);off=int(off)
    # Exact historic baseline/treatment digests include the entire shared life and litter-flow output.
    tree=ast.parse(Path('scripts/diagnostics/predator-report-2019.py').read_text())
    expect=next(ast.literal_eval(n.value) for n in ast.walk(tree) if isinstance(n,ast.Assign) and any(isinstance(t,ast.Name) and t.id=='expected' for t in n.targets))
    main=sorted(read(path,'ORGANIC_FLOW'),key=lambda w:(w['seed'],w['scene']))
    digest=hashlib.sha256(json.dumps(main,sort_keys=True,separators=(',',':')).encode()).hexdigest()
    if panel=='replication' and moist=='stock':
        assert digest==expect[f'{season}:{off}:{int(arm=="active")}'],(digest,season,off,arm)
    obs=read(path,'FIRST_BROOD');assert len(main)==len(obs)==18
    out=[];worlds={(r['seed'],r['scene']):r for r in obs}
    for w in main:
        r=worlds[w['seed'],w['scene']];rows=r['rows'];life=w['life'][0]
        assert len([a for a in rows if not a['arrival'] and a['parent'] is None])==1==life[0]
        assert sum(a['broods'] for a in rows)==life[3]
        assert r['off']==bool(off)
        out.append(dict(**r,arm=arm,panel=panel,moist=moist,oldDigest=digest,life=life))
    Path(f'proof/{arm}-{off}.json').write_text(json.dumps(out,separators=(',',':')))
    print('MATCH',panel,moist,season,off,arm,digest)
    sys.exit()
worlds=[w for f in Path(sys.argv[2]).rglob('*.json') for w in json.loads(f.read_text())]
assert len(worlds)==(8+4)*4*18, len(worlds)
def agg(data):
    N=[0]*9;MASK=[0]*16;F=[[] for _ in range(7)]; ages=[0]*13; bdays=[0]*13; end=[];live=0;energy=0;allbirths=0
    days=[[0]*6 for _ in range(13)]
    for a in data:
        q=a['meter'];N=[v+w for v,w in zip(N,q['n'])];MASK=[v+w for v,w in zip(MASK,q['mask'])]
        for j in range(7):
            if q['first'][j] is not None:F[j].append(q['first'][j])
        for d,ls in enumerate(q['by_age']):
            for j,x in enumerate(ls):days[d][j]+=x
        end.append(a['ageEnd']);live+=a['end'] is None;energy+=q['deficit_e'];allbirths+=a['broods']
    return dict(n=len(data),alive=live,life=round(sum(end)/max(len(end),1)/9600,3),allbirths=allbirths,
       hit=[len(x) for x in F],firstMedian=[round(statistics.median(x)/9600,3) if x else None for x in F],
       exposure=N,masks=MASK,energyShort=energy,byAge=days)
def emit(panel,moist,off,sg,arm,selected,cohort):
    data=[a for w in selected for a in w['rows'] if (cohort=='founder' and a['parent'] is None and not a['arrival']) or (cohort=='children' and a['parent'] is not None)]
    res=agg(data);print('COHORT '+json.dumps(dict(panel=panel,moist=moist,off=off,group=sg,arm=arm,cohort=cohort,**res),separators=(',',':')))
for panel in ['replication','holdout']:
 for moist in ['stock','dry','wet']:
  for off in [False,True]:
   for arm in ['stock','active']:
    candidates=[w for w in worlds if (w['panel'],w['moist'],w['off'],w['arm'])==(panel,moist,off,arm) and w['scene']<2]
    for sg,pick in [('all',lambda w:True),('autumn-mixed',lambda w:w['scene']==1 and w['season']==2),('autumn-ordinary',lambda w:w['scene']==0 and w['season']==2)]:
     for cohort in ['founder','children']:emit(panel,moist,off,sg,arm,[w for w in candidates if pick(w)],cohort)
