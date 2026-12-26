"""Independent actual detrital food substitution and local N safeguards. Reuse sealed R339 fields."""
from pathlib import Path
import hashlib,json,sys,os,collections
P=Path(__file__).resolve().parent;Q=P.parent/'mite-paid-detrital-energy-r339'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
s=s.replace("'crown-wet-litter-near-detrital-energy-mineral')\")","'crown-wet-litter-near-detrital-energy-mineral','crown-wet-litter-near-detrital-energy-producer-preferred','crown-wet-litter-near-detrital-energy-mineral-producer-contact')\")")
a="   assert r['actualDetritalDecayProgressDebit']==4 and r['actualDetritalDerivedEnergy']==8 and r['actualNoNativeFoodAdjacent'] and r['actualCriticalWaterRouteNotBlocked']"
b="""   assert r['actualDetritalDecayProgressDebit']==4 and r['actualDetritalDerivedEnergy']==8 and r['actualCriticalWaterRouteNotBlocked']
   replaced=r.get('actualReplacedNativeProducerBefore');contact=r.get('actualProtectedProducerContact',[])
   assert r['actualNoNativeFoodAdjacent']==(replaced is None)
   if replaced is not None:
    pos,producer_cell=replaced;assert producer_cell['species'] in ('Plant','Seed','TreeSeed','TreeLeaf') and r['actualDetritalMode']==1
    assert 0<max(abs(pos//300-r['actualMitePosition']//300),abs(pos%300-r['actualMitePosition']%300))<=1
   for pos,producer_cell in contact:
    assert producer_cell['species'] in ('Plant','Seed') and r['actualDetritalMode']==2
    assert abs(pos//300-r['actualFoodPosition']//300)+abs(pos%300-r['actualFoodPosition']%300)==1
   if 'actualExtraMineralWouldBePaidWithoutGuard' in r:assert r['actualExtraMineralWouldBePaidWithoutGuard']==(r['actualDetritalMode']==2 and a[2]==0 and pb['ra']>>4>=2)"""
assert s.count(a)==1;s=s.replace(a,b)
a="   assert g[2]==int(mode==2 and a[2]==0 and pb['ra']>>4>=2)";b="   assert g[2]==int(mode==2 and a[2]==0 and pb['ra']>>4>=2 and not contact)"
assert s.count(a)==1;s=s.replace(a,b)
q={'__file__':str(Q),'__name__':'r341_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable'];detrital=q['detrital']
source=['e533ba9a51024782800c54130921972715a3ae8e','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
binary='0482ab519dd696a164f79f5af3295a926f818e320ad334501ac8735f330bbef2'
seals={('grassland','energy'):'c27bd7a553cc81fbd66099458de7528504959eca9e31315f0fe1f51258cffe91',('wetland','energy'):'d7846a7fa8df2fbfccca24b5f296695ee923ea478a287fdac96964b5916739f9',('grassland','energy-mineral'):'104490c8dab695dc2e632e897cf84d4bafb1c4528eeb08e4593fd00e28244426',('wetland','energy-mineral'):'8cbe6d126cb54a431577940f817c39d4d8275ca526b7ac88ff239bdf2d419684'}
new_keys={'actualReplacedNativeProducerBefore','actualProtectedProducerContact','actualExtraMineralWouldBePaidWithoutGuard'}
def normalize(r):return {k:v for k,v in r.items()if k not in new_keys}
def first_match(a,b,r,mode):
 k=['actualTick','actualMite','actualMitePosition','actualMiteBefore']
 if mode=='energy':
  where,visible=r['actualReplacedNativeProducerBefore'];old=[x for x in a['actualAllMiteMealReceipts']if all(x[z]==r[z]for z in k) and x['actualFoodPosition']==where and x['actualFoodBefore']['species'] in ('Plant','Seed','TreeSeed','TreeLeaf')]
 else:
  k+=['actualFoodPosition','actualFoodBefore'];old=[x for x in a['actualAllMiteMealReceipts']if all(x[z]==r[z]for z in k) and x['actualGainEWN']==[8,0,1]]
 assert len(old)==1,(mode,r,old);return old[0]
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];mode='energy' if b['arm'].endswith('producer-preferred')else'energy-mineral'
 assert a['arm']=='crown-wet-litter-near-detrital-'+mode and b['arm']==a['arm']+('-producer-preferred'if mode=='energy'else'-producer-contact')
 assert digest(A/'evidence.sha256')==seals[env,mode] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binary
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
 common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True);rows,by=detrital(b)
 changed=[r for r in rows if r['actualReplacedNativeProducerBefore']is not None or r['actualProtectedProducerContact']]
 for r in changed:
  assert (mode=='energy')==(r['actualReplacedNativeProducerBefore']is not None)
  assert (mode=='energy-mineral')==bool(r['actualProtectedProducerContact'])
  assert r['actualGainEWN']==[8,0,0]
 first=changed[0]if changed else None;old_witness=None
 if first:
  t=first['actualTick'];n=(t-b['openingTick']-1)//9600+1;assert daytable(A)[:n]==daytable(B)[:n]
  assert [normalize(x)for x in a['actualAllMiteMealReceipts']if x['actualTick']<t]==[normalize(x)for x in b['actualAllMiteMealReceipts']if x['actualTick']<t]
  for key,tk in [('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
  old_witness=first_match(a,b,first,mode)
 else:
  n=9;assert daytable(A)==daytable(B);assert [normalize(x)for x in a['actualAllMiteMealReceipts']]==[normalize(x)for x in b['actualAllMiteMealReceipts']]
 stages=collections.Counter(r['actualLineageCategory']for r in changed);types=collections.Counter(r['actualReplacedNativeProducerBefore'][1]['species']for r in changed if r['actualReplacedNativeProducerBefore']is not None)
 return {'environment':env,'priorMode':mode,'actualR339Prior':old,'actualNew':new,'actualRealPaidDetritalByTrueLineage':by,'actualPolicyChangeReceiptCount':len(changed),'actualPolicyChangeOwners':len({r['actualMite']for r in changed}),'actualPolicyChangeByLineage':dict(stages),'actualReplacedVisibleFoodSpecies':dict(types),'actualFirstChangedReceipt':first,'actualPriorSameIdentityAndPaymentWitness':old_witness,'actualMatchedEarlierDailyRows':n,'actualGenuineMaterialAndF0IdentityClosed':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='4ef4f5c892c16194568abe66be392dccb14fb0d4d60d2cde4b2c1c51864dfa48'
  hist=read(prior/'summary.json');assert hist['actualSource']==source[0];results=[];binary=None
  for env in ('grassland','wetland'):
   for mode,key in [('energy','actualEnergyOnly'),('energy-mineral','actualEnergyAndSpareMineral')]:
    f=raw/('r341-r342-f0-'+env+'-'+mode);seal(f);r=read(f/'comparison.json');assert r['environment']==env and r['actualGenuineMaterialAndF0IdentityClosed']
    assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]]
    t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
    prev=next(v for v in hist['actualFourNormal100F0Fields']if v['environment']==env);assert r['actualR339Prior']==prev[key]['actualNewPaidDetrital'];results.append(r)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualFourNewNormal100F0Fields':results,'actualFourR339ExactFieldsReusedNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
