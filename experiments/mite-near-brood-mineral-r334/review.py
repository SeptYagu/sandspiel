"""Actual combined lower demand and broad early versus same lower demand and near existing brood funding."""
from pathlib import Path
import hashlib,json,sys,os,collections
P=Path(__file__).resolve().parent;Q=P.parent/'mite-detrital-low-demand-r331'/'review.py'
s=Q.read_text().replace("'crown-wet-litter-early-demand')","'crown-wet-litter-early-demand','crown-wet-litter-near-demand')")
q={'__file__':str(Q),'__name__':'r331_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source=['444cf5ff2acffa9b0518407fdf28fd0f1efa2e57','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binsha='eacd1119743c2d73d37924d0f5aaeffa9d364512c260a04401e23fc07ffb6423'
seals={'grassland':'d3ff4eea6d7e9064bf9a44c8266b642dd6bdd49fdad529de8407331006299e8e','wetland':'892df10b623dd243d85f47ea0e69fef2ad2ca88106f1f6c544f0082d9b310bd9'}
def wait(r):return (((r['actualBirthStamp']-1)*37*8)%1200-r['actualTick']%1200)%1200
def funding(a):
 seen=collections.Counter();next_birth={};founders={x['id'] for x in a['founders']}
 for r in a['actualWindowRows']:
  if r['outcome']=='actual-birth':next_birth.setdefault(r['parent'],set()).add(r['tick'])
 for r in a['actualLitterSupplements']:
  w=wait(r);assert (w==0)==r['actualOriginalBroodWindowDue'];f=r['actualF0'];assert (r['actualMite']in founders)==f
  k=('F0' if f else 'other-generations-or-residents');seen[k+'-all']+=1
  if w<=672:seen[k+'-within-one-maintenance']+=1
  if f and r['actualTick']+w in next_birth.get(r['actualMite'],set()):seen[k+'-actual-next-window-birth']+=1
 return dict(seen)
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment']
 assert digest(A/'evidence.sha256')==seals[env] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binsha
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 assert a['arm']=='crown-wet-litter-early-demand' and b['arm']=='crown-wet-litter-near-demand';common(A,B)
 assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 assert all(wait(x)<=672 for x in b['actualLitterSupplements'])
 r=b['actualFarLitterRefusals'];first=r['actualFirstFarEligibleRouteRefused'];counts=r['actualRepeatedFarEligibleRouteRefusalsNotPayments']
 assert len(counts)==2 and 0<=r['actualDistinctRealOwnerRefused']<=sum(counts) and (first is None)==(sum(counts)==0)
 if first:
  assert wait(first)==first['actualTicksUntilBrood']>672
  keys=('actualMite','actualF0','actualTick','actualBirthStamp','actualMiteBefore','actualLitterBefore','miteCell','litterCell')
  m=[x for x in a['actualLitterSupplements']if all(x[k]==first[k]for k in keys)];assert len(m)==1 and wait(m[0])==wait(first)
  t=first['actualTick'];n=(t-b['openingTick']-1)//9600+1
  assert daytable(A)[:n]==daytable(B)[:n]
  assert [x for x in a['actualLitterSupplements']if x['actualTick']<t]==[x for x in b['actualLitterSupplements']if x['actualTick']<t]
 else:
  n=9
  assert a=={k:v if k!='arm'else a['arm']for k,v in b.items()if k not in ('actualFarLitterRefusals','actualDetritalAlternativeExposureNotMeals')}
  assert daytable(A)==daytable(B)
 return {'environment':env,'actualOldCombined':rich(A,'early',True),'actualNewNearCombined':rich(B,'early',True),'actualOldRealFundingTiming':funding(a),'actualNewRealFundingTiming':funding(b),'actualFarRefusalsNotPayments':r,'actualSamePhysicalDailyPrefixBeforeFirstFarRefusal':n,'actualClosedFounderAndAllGenerationRealMaterial':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='ede938bd335d654dbc3639595a52d45134dd3e80d05bec9b8812342af65d8768'
  v=read(prior/'summary.json');assert v['actualSource']==source[0]
  rows=[];binary=None
  for env,label in [('grassland','actualGrasslandFourArms'),('wetland','actualWetlandFourArms')]:
   d=raw/('r334-f0-'+env);seal(d);r=read(d/'comparison.json');assert r['environment']==env and r['actualNewNearCombined']==rich(d,'early',True)
   b=(d/'binary.sha256').read_text().strip();binary=b if binary is None else binary;assert binary==b
   assert r['actualOldCombined']==v[label]['actualNew'];r['actualPriorDueOnly']=v[label]['actualDueOnly'];r['actualPriorEarlyOnly']=v[label]['actualEarlyOnly'];r['actualPriorLowerDemandOnly']=v[label]['actualLowerDemandOnly'];rows.append(r)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualBinary':binary,'actualTwoNewOrdinary100F0Fields':rows,'actualOldComparatorsReusedNotRerun':True,'noProductOrPublication':True},indent=2,sort_keys=True)+'\n')
