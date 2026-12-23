from collections import Counter
from hashlib import sha256
from pathlib import Path
from statistics import median
import json,os,re,sys

src,out=map(Path,sys.argv[1:])
H=['stage','temperature','light','energy','physical-space','calendar']
B=['stage','temperature','light','energy','mineral','physical-space']
D=9600
cases=('f0-g-s','f0-w-u','g300-s','w450-u')
def valid(folder,name):
 p=src/folder; mf=p/'evidence.sha256'; assert mf.is_file()
 items={}
 for row in mf.read_text().splitlines():
    sig,key=row.split('  ./',1); assert re.fullmatch('[0-9a-f]{64}',sig) and re.fullmatch('[.A-Za-z0-9_-]+',key)
    assert key not in items and sha256((p/key).read_bytes()).hexdigest()==sig
    items[key]=sig
 assert set(x.name for x in p.iterdir() if x.is_file())==set(items)|{'evidence.sha256'}
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 assert items["Cargo.lock"]=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 return json.loads((p/name).read_bytes())
g=valid('r152-guard','guard.json')
assert g['native'] and g['exactOnOffPairs']==131 and g['mineralOnlyNoBranch']==g['calendarOnlyNoHead']==g['fixedPaidHead']==1
assert sum(g[k] for k in ('rngOrdinaryPaidBranches','rngActualPaidClones','rngNoBranch'))==128
assert min(g[k] for k in ('rngOrdinaryPaidBranches','rngActualPaidClones','rngNoBranch'))>0
worlds=[]
for case in cases:
 a=valid(f'r152-world-{case}-on','native.json')
 b=valid(f'r152-world-{case}-off','native.json')
 assert a['case']==b['case']==case and a['configuration']=='on' and b['configuration']=='off'
 assert b['survey'] is None and a['survey'] is not None
 for k in ('opening','normalAge','start','checks'):assert a[k]==b[k]
 assert a['normalAge'] is True and len(a['checks'])==46
 assert all(day==i and t==a['start']+D*i and len(h)==64 and w==a['checks'][0][-1] for i,(day,t,h,rng,w) in enumerate(a['checks']))
 owners=a['survey']['owners']; real=a['survey']['paidPhysicalBirths']
 by={x['id']:x for x in owners};assert len(by)==len(owners)
 lineage={(v[0],v[1],v[2]) for v in real}
 assert len(lineage)==len(real) and len({v[1] for v in real})==len(real)
 assert lineage=={(x['id'],i,t) for x in owners for i,t in x['children']}
 borne=Counter((o,t//D,route) for o,_,t,_,route in real);assert all(r in (0,1) for _,_,r in borne)
 never=0; censored=0; days=0; later_owners=set(); gap=[]; snapshots=[]
 agg=Counter(); unique={}; inclusive=Counter(); actual_clones=0; ready_opportunities=0
 for x in owners:
    o, born, terminal=x['id'],x['planted'],x['terminal']
    end=terminal[0] if terminal is not None else a['checks'][-1][1]
    births=[t for _,t in x['children']]
    assert all(born<=t<=end for t in births)
    seen=set()
    for day,h,b,leaves in x['days']:
       assert day not in seen;seen.add(day)
       assert len(h)==len(b)==64 and all(j>=0 for j in h+b) and leaves>=0
       assert h[0]==borne[o,(a['start']+day*D)//D,0]
       assert b[0]>=borne[o,(a['start']+day*D)//D,1]
    never+=int(not births); censored+=int(terminal is None)
    if not births or terminal is None:continue
    last=max(births);gap.append((end-last)/D)
    for day,h,b,leaves in x['days']:
       t=a['start']+day*D
       # Only entire known normal-life days >=1 day after the last actual direct child.
       if t<last+D or t<born or t+D>end or not (sum(h)>0):continue
       days+=1;later_owners.add(o);actual_clones+=leaves
       assert h[0]==0
       markers={v for i,v in enumerate(H) if h[1<<i]}|{v for i,v in enumerate(B) if b[1<<i]}
       markers.discard('stage')
       inclusive.update(markers)
       if b[0]:
          # Fully qualified branch cells but no actual seeds; do not increment any veto.
          tag='native-branch-window-no-true-seed';ready_opportunities+=b[0]
       elif len(markers)==1:tag=next(iter(markers))
       elif markers:tag='multiple-alternative-hurdles'
       else:tag='no-single-nonage-hurdle'
       agg[tag]+=1;unique.setdefault(tag,set()).add(o)
       snapshots.append((o,day,tag))
 assert days==sum(agg.values())
 qualifies=sorted(k for k,v in agg.items() if k in set(H+B)-{'stage'} and len(unique[k])>=8 and v*2>days)
 worlds.append({"case":case,"genuineOwners":len(owners),"noDirectSeedOwners":never,"censoredOwners":censored,"realNewSeeds":len(real),
                "byRoute":dict(Counter(v[4] for v in real)),"medianCompleteAfterLastSeedDays":median(gap) if gap else None,
                "quietCompleteOwnerDays":days,"quietOwners":len(later_owners),"termAbsoluteDayStart":a['start']/D,
                "exclusiveGroups":dict(agg),"distinctOwnersPerGroup":{k:len(v) for k,v in unique.items()},"inclusiveWitnessOnly":dict(inclusive),
                "quietActualSameOwnerClones":actual_clones,"quietQualifiedUnsuccessfulBranchCells":ready_opportunities,
                "qualifiedSingleGroup":qualifies,"fixedQuietOwnerDayClassification":snapshots})
admit=sorted(set.intersection(*(set(x['qualifiedSingleGroup']) for x in worlds)))
report={"status":"R152_STOCK_EVIDENCE_FOR_NEXT_HYPOTHESIS" if admit else "R152_STOCK_NO_COMMON_SINGLE_HURDLE",
        "eligibleGroups":admit,"matchingWorlds":worlds,"nativeGuard":g,"observerNoninterfering":True,
        "notCausal":True,"noTreatment":True,"noRelease":True}
out.write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print(report['status'])
sys.exit(0 if admit else 2)
