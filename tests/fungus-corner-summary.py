import sys,json,collections
from pathlib import Path
lines=Path(sys.argv[1]).read_text().splitlines()
def rows(tag):
    return [json.JSONDecoder().raw_decode(s.split(tag,1)[1])[0] for s in lines if tag in s]
def key(r):
    return (r['habitat'],r['season'],r['seed'],r['arm'],r['id'] if 'id' in r else r['terminal']['id'])
founders=rows('FUNGUS_COLD_HOLDOUT '); dead={key(r):r for r in founders if r['outcome']=='Exhausted'}
witnesses=rows('FUNGUS_CORNER '); exact={key(r):r for r in witnesses}
assert len(founders)==384
assert len(exact)==len(witnesses) and set(dead)==set(exact)
for k,r in exact.items():
    d=r['terminal']; assert d['tick']-k[1]*96000==dead[k]['ticks']
    assert 0<=d['open_diagonal_food']<=d['diagonal_food']<=4
    assert 0<=d['orth_wood']+d['orth_litter']+d['orth_reserve_only']<=4
def stat(rr):
    eligible=[r['terminal'] for r in rr if 1<=r['terminal']['temp']<=42 and
              (r['terminal']['water'] or r['terminal']['orth_water']) and
              not r['terminal']['orth_wood'] and not r['terminal']['orth_litter']]
    return dict(exhausted=len(rr),eligible_without_orth_food=len(eligible),
                open_corner=sum(x['open_diagonal_food']>0 for x in eligible),
                blocked_corner=sum(x['diagonal_food']>0 and not x['open_diagonal_food'] for x in eligible),
                reserve_only_orth=sum(x['orth_reserve_only']>0 for x in eligible),
                distant=sum(x['distant_food'] for x in eligible))
for h in (0,1):
 for arm in (2,3):
  rr=[x for x in witnesses if x['habitat']==h and x['arm']==arm]
  print(json.dumps(dict(habitat=h,arm=arm,**stat(rr),seasons={s:stat([r for r in rr if r['season']==s]) for s in range(4)}),sort_keys=True))
