"""Fail-closed stock only comparator; no candidate or ecological claim."""
import json,os,re,sys
from pathlib import Path
ROOT=Path(sys.argv[1])
BASE='98451fc1bf50fd9da1fe1dd5ef3fd91b1cfa5d0f'
CASES={'f0-0':(0,100,'controlled'),'f0-120':(20,100,'controlled'),
       'm300-n20':(10,0,'natural'),'m450-n20':(20,0,'natural')}
def records(d,key):
    return [json.loads(l[len(key)+1:]) for l in (d/'run.log').read_text().splitlines() if l.startswith(key+' ')]
result={}
head=os.environ['GITHUB_SHA']
assert re.fullmatch('[0-9a-f]{40}',head)
assert {d.name for d in ROOT.iterdir() if d.is_dir()}=={f'vapor-{case}-{arm}' for case in CASES for arm in ('off','on')}
for case,(season,n,kind) in CASES.items():
    dirs={a:ROOT/f'vapor-{case}-{a}' for a in ('off','on')}
    by={}
    led={}
    for arm,path in dirs.items():
        meta=(path/'meta.txt').read_text().splitlines()
        assert meta[:4]==[head,BASE,case,arm],meta[:4]
        row,=records(path,'R65_STOCK_SCOUT')
        assert (row['label'],row['arm'],row['day0'],row['days'],row['initial_founders'])==(case,arm,season*9600,14,n)
        by[arm]=row
        led[arm]=records(path,'R65_STOCK_DAY')
        assert [s[0] for s in led[arm]]==list(range(15))
        assert all(s[1]==9600*(season+s[0]) and s[2:4]==led[arm][0][2:4] for s in led[arm])
        ds=(path/'state.sha256').read_text().splitlines()
        assert len(ds)==15
        assert all(re.fullmatch(r'[a-f0-9]{64}  day-%02d.raw'%i,line) for i,line in enumerate(ds))
    assert (dirs['off']/'state.sha256').read_bytes()==(dirs['on']/'state.sha256').read_bytes(),case
    assert led['off']==led['on'],case
    assert by['off']['observed'] is None and by['off']['eligible_owner_count']==0
    obs=by['on']['observed']
    assert obs['attempt']>0 and obs['attempt']==obs['ordinary_success']+obs['no_target']
    assert obs['no_target']==obs['no_air_tile']+obs['sealed_beyond']+obs['hidden_claim']+obs['true_geometry']
    assert obs['true_geometry']==sum(obs['exact_stage_gas'])==sum(obs['exact_day'].values())
    assert obs['true_geometry']==obs['eligible_young']+obs['eligible_mature']+obs['eligible_old']
    assert 0<=obs['own_vapor_rooted']<=min(obs['eligible_rooted'],obs['own_vapor_true_geometry'])
    assert 0<=obs['own_vapor_true_geometry']<=min(obs['true_geometry'],obs['own_vapor_on_paid_gate'])
    assert 0<=obs['own_vapor_on_paid_gate']<=obs['attempt']
    owners=obs['owners']
    assert len(owners)==by['on']['eligible_owner_count']
    assert obs['true_geometry']==sum(r['count'] for r in owners.values())
    assert obs['eligible_rooted']==sum(r['rooted_count'] for r in owners.values())
    assert all(0<=x['rooted_count']<=x['count'] and led['on'][0][1]<=x['first_tick']<=x['last_tick']<=led['on'][-1][1] for x in owners.values())
    for r in obs['samples']:
        assert str(r['owner']) in owners and r['energy']>=65 and r['reserve_n']>0
        assert r['gas'][0] in (4,20,21)
        assert not r['current_parent_vent'] or r['gas'][0]==20
    root=sum(1 for x in owners.values() if x['rooted_count']>0)
    result[case]={'kind':kind,'rooted_owners':root,'all_exact_owners':len(owners),'exact_checkpoint_parity':True,
       'resources':led['on'][0][2:4],'daily_state_sha256':(dirs['on']/'state.sha256').read_text().splitlines(),
       'observe':obs}
total=sum(x['rooted_owners'] for x in result.values())
widespread=sum(x['rooted_owners']>=5 for x in result.values())
natural=sum(x['rooted_owners']>=5 and x['kind']=='natural' for x in result.values())
envelope=total>=20 and widespread>=2 and natural>=1
name='VALID_STOCK_EXPOSURE_PRESENT' if envelope else 'VALID_STOCK_EXPOSURE_INSUFFICIENT'
summary=dict(classification=name,total_distinct_rooted_owners=total,widespread=widespread,natural=natural,
   interpretation="Real observed stock branch opportunities only. No candidate or ecological acceptance.",cases=result)
Path(sys.argv[2]).write_text(json.dumps(summary,sort_keys=True,indent=2)+'\n')
print('RECEIPT_CLASS='+name)
print('cases:',[(k,v['rooted_owners'],v['observe']['true_geometry'],v['observe']['attempt']) for k,v in result.items()])
sys.exit(0 if envelope else 3)
