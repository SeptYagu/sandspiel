#!/usr/bin/env python3
"""Reconcile reference assay identities and paired seasons after an exact build."""
import argparse, csv, hashlib, json
from collections import Counter, defaultdict
from pathlib import Path

p=argparse.ArgumentParser()
p.add_argument('root',type=Path)
p.add_argument('sha')
a=p.parse_args()
root=a.root
digest=lambda data:hashlib.sha256(data).hexdigest()
runs,expected={},{}
offsets=[137,9737,96000,192000,288000,384000,480000]
for f in sorted(root.glob('*/0.json')):
    parts=f.parent.name.split('-')
    assert len(parts)==3
    season,seed,arm=map(int,parts)
    assert arm in (0,1)
    previous=None
    for i,t in enumerate(offsets):
        raw=(f.parent/f'{i}.json').read_bytes()
        entry=json.loads(raw); run=entry['run']
        check=(f.parent/f'{i}.sha256').read_text().strip()
        assert check==digest(raw) and entry['index']==i
        assert run['sha']==a.sha and run['seed']==seed and run['season']==season and run['no_expiry']==bool(arm)
        assert int(entry['state']['ticks'])-run['start']==t
        assert entry['previous']==(previous or run['initial'])
        if i==0:runs[f.parent.name]=run
        assert runs[f.parent.name]==run
        previous=check
    expected[f.parent.name]=previous
assert len(runs)==40
for name,run in runs.items():
    peer=name[:-1]+str(int(not run['no_expiry']))
    assert all(runs[peer][k]==run[k] for k in ('sha','rules','seed','season','start','ledger'))

by_run,by_group=defaultdict(list),defaultdict(list)
with (root/'individuals.csv').open() as f:
    for row in csv.DictReader(f):
        w=row['world'];run=runs[w]
        assert row['sha']==a.sha and row['head']==expected[w]
        if row['cohort']!='founders':continue
        assert row['parent']=='' and int(row['birthTick'])==run['start']
        assert int(row['observed'])==int(row['endTick'])-int(row['birthTick'])>0
        if run['no_expiry']:assert row['cause']!='Expired'
        by_run[w].append(row)
        by_group[(row['season'],row['arm'],row['species'])].append(row)
        by_group[('all',row['arm'],row['species'])].append(row)
expected_counts={'Plant':25,'Mite':4,'Predator':1}
for w,rows in by_run.items():
    assert len({r['id'] for r in rows})==len(rows)
    assert Counter(r['species'] for r in rows)==expected_counts
assert len(by_run)==40
table={}
with (root/'cohorts.csv').open() as f:
    for r in csv.DictReader(f):
        if r['season'].startswith('seed-') or r['cohort']!='founders':continue
        k=(r['season'],r['arm'],r['species'])
        rows=by_group[k]
        n=len(rows); total=sum(int(x['observed']) for x in rows)
        assert n==int(r['n']) and total==int(r['total'])
        alive=sum(int(x['alive']) for x in rows)
        assert alive==int(r['alive']) and n-alive==int(r['dead'])
        assert abs(total/n/9600-float(r['days']))<=0.00000051
        assert len({x['designMeanTicks'] for x in rows})==1
        assert abs(int(rows[0]['designMeanTicks'])/9600*1.2-float(r['targetDays']))<1e-10
        assert Counter(x['cause'] for x in rows)==Counter(json.loads(r['causes']))
        table[k]=r
assert len(by_group)==len(table)==30
print('paired worlds',len(runs)//2,'validated segment digests',len(runs)*len(offsets),
      'founders across both modes',sum(len(x) for x in by_run.values()))
print('season,species,N,alive,normal-observed-days,age-off-days-or-lower-bound,fixed-target-days,status')
for season in ('spring','summer','autumn','winter','all'):
    for species in ('Plant','Mite','Predator'):
        off=table[season,'no-expiry',species];normal=table[season,'normal',species]
        print(','.join([season,species,off['n'],off['alive'],normal['days'],off['days'],off['targetDays'],off['status']]))
summer=by_group['summer','no-expiry','Predator']
short=sum(int(r['observed'])<4*9600 for r in summer)
print('summer founders lost before day 4:',short,'/',len(summer),Counter(r['cause'] for r in summer))
