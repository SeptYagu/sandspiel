from pathlib import Path
from hashlib import sha256
import json,sys
base,out=map(Path,sys.argv[1:])
def read(d,n):return json.loads((d/n).read_bytes())
def rawsha(b):return sha256(b).hexdigest()
exact=__import__('os').environ['GITHUB_SHA']
def provenance(d):
 ids=(d/'source').read_text().splitlines()
 assert ids[0]==exact and len(ids)==3
 p={}
 for line in (d/'evidence.sha256').read_text().splitlines():
  h,k=line.split('  ./',1)
  assert k not in p and '/' not in k and rawsha((d/k).read_bytes())==h
  p[k]=h
 assert set(p)=={f.name for f in d.iterdir() if f.is_file()}-{'evidence.sha256'}
 return p
guard_p=base/'r158-guard';hg=provenance(guard_p)
guard=read(guard_p,'guard.json')
assert guard['native'] and guard['parityPairs']==5 and guard['noTreatment']
def counts(days):
    return [len({i for i,_ in days}),len({(i,t) for i,t in days})]
def sum_for(rows,bins):
    return sum(rows[j][k][2]+rows[j][k][3] for j in range(2) for k in bins)
labels=('g300-s','w300-u','g450-a','w450-s')
rows=[]
for label in labels:
    runs=[]
    for tag in ('off','on'):
        d=base/f'r158-world-{label}-{tag}';p=provenance(d)
        assert p['Cargo.lock']==hg['Cargo.lock']
        runs.append(read(d,'native.json'))
    gold,on=runs
    controls={'survey','arm'}
    assert all(x['case']==label and x['normalAge'] and len(x['checks'])==43 for x in runs)
    assert gold['survey'] is None and gold['arm']=='off' and on['arm']=='on'
    assert {k:v for k,v in gold.items() if k not in controls}=={k:v for k,v in on.items() if k not in controls}
    s=on['survey'];assert s['volumes'] and len(s['directions'])==2 and len(s['owner'])==3
    for row in s['firstBonds']:
       a,b=row['before'];c,d=row['after']
       assert all(x+y==z+w for x,y,z,w in zip(a,b,c,d))
       p,q=row['ids'];x,y=row['stamps']
       assert row['class']==(0 if p==q else 1 if x==y else 2)
    ids=set(x[0] for x in on['actualOpeningParents'])
    # Qualification concerns real opening parent lineages, not every later
    # rise in density. Broader all-generation totals are retained separately.
    dd=s['trueDonorDays']; rr=s['trueRecipientDays']
    idd=s['bothDirectBedsDifferentStampDonorDays']; idr=s['bothDirectBedsDifferentStampRecipientDays']
    conservative=s['lowerLastMineralDonorsWithAlreadyFedUpperPlant']
    assert set(map(tuple,conservative))<=set(map(tuple,idd))
    root=[x for x in conservative if x[0] in ids]; help_=[x for x in idr if x[0] in ids]
    n,nd=counts(root);hn,hnd=counts(help_)
    qualified=n>=5 and nd>=10 and nd>hnd
    real=on['actualParentSeeds']
    assert len({r[0] for r in real})==len(real)
    rows.append(dict(case=label,ObserverIdentityParity=True,normalAge=True,opening=on['opening'],
       distinctOriginalParentPlants=len(ids),actualAllParentSeeds=len(real),
       actualTrueOpeningParentSeeds=sum(r[-1] for r in real),allDonors=counts(dd),allRecipients=counts(rr),
       markerSufficientDirectBedDonors=counts(idd),markerSufficientDirectBedRecipients=counts(idr),
       eligibleLowerOpeningDonorsWhenUpperAlreadyFed=[n,nd],actualGiftsToTotallyMineralFreeAnyAge=counts(s['actualForeignGiftsToNoReserveAnyAge']),
       qualifierNeighborBenefits=[hn,hnd],
       actualSameOwnerMineral=sum_for(s['volumes'],[0]),
       actualDistinctOwnerMineral=sum_for(s['volumes'],[1,2]),exactStateCheckpoints=43,qualifies=qualified))
gate=sum(x['qualifies'] for x in rows)>=3
result=dict(status='R158_EXPOSURE_SUPPORTS_ONLY_A_LATER_TEST' if gate else 'R158_CROSS_CANOPY_NOT_ADMITTED',
    noTreatment=True,noReproductionOrBenefitClaim=True,guard=guard,worlds=rows,qualifyingMaps=sum(x['qualifies'] for x in rows))
out.write_text(json.dumps(result,sort_keys=True,indent=2)+'\n')
print(result['status'])
sys.exit(0 if gate else 2)
