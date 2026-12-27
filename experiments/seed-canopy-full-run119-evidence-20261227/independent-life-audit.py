import io,zipfile,hashlib,json,csv
from pathlib import Path
BASE='b72407973f07b6cbf9f27c7c98d2657ae0729b01'
CAND='cf73d78a2c3fee45b278e8b75c3c3d4600ac9645'
H=lambda b:hashlib.sha256(b).hexdigest()
def rows(z,n): return list(csv.DictReader(io.TextIOWrapper(z.open(n),encoding='utf-8',newline='')))
def audit(z,source):
    seeds=((16,73,191,1,2),(3,4,5,6,7),(8,9,10,11,12),(13,14,15,17,18))
    expected={'cohorts.csv','individuals.csv','timeline.csv'}
    data={}; heads={}; phys=0
    for season, ss in enumerate(seeds):
      for seed in ss:
       for arm in (0,1):
        w=f'{season}-{seed}-{arm}'; expected.add(f'{w}/limits.json'); chunks=[]; prev=None; run=None
        for i in range(7):
          n=f'{w}/{i}'; expected.update([n+'.json',n+'.sha256']); raw=z.read(n+'.json'); digest=H(raw)
          assert z.read(n+'.sha256').decode().strip()==digest,(w,i,'hash')
          j=json.loads(raw); r=j['run']
          if i==0: run=r;prev=r['initial']; assert r['sha']==source and (r['season'],r['seed'],r['no_expiry'])==(season,seed,bool(arm))
          assert r==run and j['index']==i and j['previous']==prev,(w,i,'chain')
          prev=digest; chunks.append(j['state']);phys+=1
        heads[w]=prev
        data[w]=({k:v for k,v in run.items() if k!='sha'},chunks,json.loads(z.read(f'{w}/limits.json')))
    assert len(z.namelist())==len(set(z.namelist()))==len(expected)==603
    assert set(z.namelist())==expected and len(data)==40 and phys==280
    individuals=rows(z,'individuals.csv')
    assert len(individuals)==7167,(source,len(individuals))
    for r in individuals:
      assert r['sha']==source and r['head']==heads[r['world']]
      del r['sha'];del r['head']
    return data,individuals,z.read('cohorts.csv'),z.read('timeline.csv')
def qualify(baseline_zip,candidate_zip):
    with zipfile.ZipFile(baseline_zip) as zb,zipfile.ZipFile(candidate_zip) as zc:
      b=audit(zb,BASE);c=audit(zc,CAND)
      assert b==c,'OFF native physical/true lineage/ledger or report regression'
    return dict(scope='strict normal official LIFE gate regression; not all species LIFE-120 goal',filesEach=603,worlds=40,checkpoints=280,individuals=7167,statesAndLineageExact=True,onlySourceSHAAndHashChainNormalized=True)

if __name__=='__main__':
    import sys
    p=Path(sys.argv[1]);q=Path(sys.argv[2])
    assert H(p.read_bytes())=='2f6b2f1c5cc4308c8dad6ed12bd05926ac905d8cafe6baf3769020a1f931f1ec'
    assert H(q.read_bytes())=='96639c65c2c6bffbc7aaa66744894291ed84fc37247e68c4573987bb59f3177b'
    print(json.dumps(qualify(p,q),indent=2))
