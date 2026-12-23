from pathlib import Path
from hashlib import sha256
import json,os,sys
root,out=map(Path,sys.argv[1:])
DAY=9600;PHASE=1200
def load(case,arm):
 p=root/f'r181-world-{case}-{arm}'
 assert (p/'source').read_text().splitlines()[0]==os.environ['GITHUB_SHA']
 manifest={}
 for line in (p/'evidence.sha256').read_text().splitlines():
  h,f=line.split('  ./',1)
  assert f not in manifest and '/' not in f and h==sha256((p/f).read_bytes()).hexdigest()
  manifest[f]=h
 assert set(manifest)=={x.name for x in p.iterdir() if x.is_file()}-{'evidence.sha256'}
 assert manifest['Cargo.lock']=='d9da96469540b2ca4a8849c567ef226e497addfd6c091976cdddef195b525dff'
 x=json.loads((p/'native.json').read_bytes())
 assert x['case']==case and x['arm']==arm
 assert x['opening']==json.loads((p/'opening.json').read_bytes())
 return x
cases=['g300-a','w300-w','w450-a','g450-w'];rows=[]
for case in cases:
 a,b=load(case,'off'),load(case,'on')
 keep=set(a)-{'arm','readOnlyAnchoredLeafObservation'}
 assert {k:a[k] for k in keep}=={k:b[k] for k in keep} and not a['readOnlyAnchoredLeafObservation']
 d=b['days'];m=b['opening'];start=m['openingTick'];end=start+14*DAY
 assert len(d)==15 and all(r['day']==i and r['tick']==start+i*DAY and
       (sum(r['water']),sum(r['mineral']))==(m['W'],m['N']) for i,r in enumerate(d))
 # These are native literal species census slots produced by the new field,
 # not legacy ecology_stats woody enum indexes.
 assert d[0]['actualCellsBySpecies']==[len(m['authoredTreeSeeds']),0,0,0,m['G'],0,0,0,0]
 seeds={v[0]:v for v in b['initialTreeSeeds']}
 assert len(seeds)==len(b['initialTreeSeeds'])==len(m['authoredTreeSeeds'])
 assert all(v[1]==start for v in seeds.values())
 trees={r[0][0]:r for r in b['realOriginalPlantedDescendants']}
 assert len(trees)==len(b['realOriginalPlantedDescendants'])
 obs={r['id']:r for r in b['readOnlyAnchoredLeafObservation']}
 assert len(obs)==len(b['readOnlyAnchoredLeafObservation']) and set(obs)<=set(trees)
 counts={"initialSeeds":len(seeds),"actualGerminatedOwnedTrees":len(trees),"observedColdAny":0,
   "qualifiedWindow":0,"eligibleButNoPaidPhotoWithinSeven":0,"truePaidEarlyPhoto":0,"ownSevenRootAndLeaf":0,
   "firstPaidLeafAt2Or3":0,"actualEarlyTerminalAmongGerminated":0,"actualColdBeforeAnyPhoto":0}
 casequalified=[]
 for person, (v,seed,sample,tail) in trees.items():
  _,born,finish=v
  assert person>seed and seed in seeds and start<=born<=end and seeds[seed][2]==[born,'Germinated']
  term=finish[0] if finish is not None else end
  assert born<=term<=end
  if finish and term-born<7*DAY:counts['actualEarlyTerminalAmongGerminated']+=1
  if sample is not None:
   tick,(roots,leaves)=sample
   assert 7*DAY<=tick-born<8*DAY and born<=tick<=end
   if roots and leaves:counts['ownSevenRootAndLeaf']+=1
  if person not in obs:continue
  o=obs[person];l,c,p=o['firstLeaf'],o['firstCold'],o['firstPhoto']
  if l is not None:
   t,src,j,temp,pre,post,new=l
   assert src!=j and born<=t<=term and pre[0]==post[0]+1 and pre[1]==post[1]+1 and pre[2]>post[2]
   assert new['species']=='TreeLeaf' and new['rb']==1
   if temp in (2,3):counts['firstPaidLeafAt2Or3']+=1
  if p is not None:
   t,i,j,temp,light,pre,post,steam=p
   assert i!=j and 4<=temp<=44 and light>=33 and pre[0]==post[0]+1 and post[1]==min(100,pre[1]+22)
   assert steam['species']=='Steam' and born<=t<=term
   if t-born<=7*DAY:counts['truePaidEarlyPhoto']+=1
  if c is None:continue
  assert l is not None
  t,i,j,temp,light,e,w=c
  assert i!=j and temp in (2,3) and light>=33 and e<=80 and w>0 and l[0]<=t<=term and t-born<7*DAY
  ph=o['coldPhases'];dd=o['coldDays']
  assert len(ph)==len(set(ph)) and dd==sorted({p//8 for p in ph}) and (t-born)//PHASE==ph[0]
  assert all(0<=k<56 for k in ph) and 0<len(ph)<=o['actualDistinctColdTicks']
  counts['observedColdAny']+=1
  counts['actualColdBeforeAnyPhoto']+=int(p is None or t<p[0])
  if len(ph)>=4 and len(dd)>=2 and born<=end-7*DAY:
   counts['qualifiedWindow']+=1
   missing=(p is None or p[0]-born>7*DAY)
   counts['eligibleButNoPaidPhotoWithinSeven']+=int(missing)
   casequalified.append({"owner":person,"seed":seed,"actualBirth":born,"finish":finish,
     "firstLeaf":l,"firstCold":c,"firstPhoto":p,"actualColdPhases":ph,"ownSeven":sample,"groundedAtEnd":tail})
 subset=counts['qualifiedWindow']>=3 and counts['eligibleButNoPaidPhotoWithinSeven']>=1
 rows.append(dict(case=case,counts=counts,matchedFullStockCheckpoints=15,broadExposureCandidate=subset,qualifiedIdentities=casequalified))
group={r['case'][1:4] for r in rows if r['broadExposureCandidate']}
status='R181_ACTUAL_STOCK_EXPOSURE_ONLY' if group=={'300','450'} else 'R181_INSUFFICIENT_BROAD_STOCK_EXPOSURE'
out.write_text(json.dumps(dict(status=status,noSpeciesOrGameRulesChanged=True,notCausalOrPublicationEvidence=True,
                 noNormalVersusExpiryOffComparison=True,results=rows),sort_keys=True,indent=2)+'\n')
print(status)
