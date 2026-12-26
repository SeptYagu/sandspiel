"""Independent two actual near-brood isolated lone-N transfers; immutable R339 comparator."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-paid-detrital-energy-r339'/'review.py';s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
s=s.replace("'crown-wet-litter-near-detrital-energy-mineral')\")","'crown-wet-litter-near-detrital-energy-mineral','crown-wet-litter-near-detrital-energy-mineral-isolated-last')\")")
needle="q={'__file__':str(Q),'__name__':'r331_common_r339'};exec(compile(s,str(Q),'exec'),q)"
replace="""a=\"  assert z['ra']&15==b['ra']&15 and z['ra']>>4==1+(b['ra']>>4) and b['ra']>>4>=1\"\nb='''  assert z['ra']&15==b['ra']&15 and z['ra']>>4==1+(b['ra']>>4)
  last=r.get('actualPaidR344LastMineral',False)
  assert last==(b['ra']>>4==0)
  if last:
   assert z['ra']>>4==1 and b['ra']>>4==0
   for sensor in r['actualR344DonorCardinalNeighbors']:
    if sensor is None:continue
    pos,neighbor=sensor;site=r['litterCell'];assert abs(pos//300-site//300)+abs(pos%300-site%300)==1
    assert neighbor['species'] not in ('Plant','Seed','TreeSeed','TreeRoot','TreeStem','TreeLeaf','Fungus')
   assert len(r['actualR344DonorCardinalNeighbors'])==4
   period=1200;due=(r['actualBirthStamp']-1)*37*8%period;assert (due+period-r['actualTick']%period)%period<=672
  else:assert b['ra']>>4>=1'''
assert s.count(a)==1;s=s.replace(a,b)
q={'__file__':str(Q),'__name__':'r331_common_r339'};exec(compile(s,str(Q),'exec'),q)"""
assert s.count(needle)==1;s=s.replace(needle,replace);q={'__file__':str(Q),'__name__':'r344_r339_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable'];detrital=q['detrital']
source=['e533ba9a51024782800c54130921972715a3ae8e','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6'];binary='0482ab519dd696a164f79f5af3295a926f818e320ad334501ac8735f330bbef2'
seals={'grassland':'104490c8dab695dc2e632e897cf84d4bafb1c4528eeb08e4593fd00e28244426','wetland':'8cbe6d126cb54a431577940f817c39d4d8275ca526b7ac88ff239bdf2d419684'}
def pair(A,B):
 seal(A);a,b=read(A/'window.json'),read(B/'window.json');env=a['environment'];assert a['arm']=='crown-wet-litter-near-detrital-energy-mineral' and b['arm']==a['arm']+'-isolated-last'
 assert digest(A/'evidence.sha256')==seals[env] and (A/'source').read_text().splitlines()==source and (A/'binary.sha256').read_text().strip()==binary
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];common(A,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,new=rich(A,'early',True),rich(B,'early',True);assert not any(r.get('actualPaidR344LastMineral')for r in a['actualLitterSupplements'])
 last=[r for r in b['actualLitterSupplements']if r.get('actualPaidR344LastMineral')];first=last[0]if last else None
 n=9
 if first:
  t=first['actualTick'];n=(t-b['openingTick']-1)//9600+1;assert daytable(A)[:n]==daytable(B)[:n]
  for key,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [x for x in a[key]if x[tk]<t]==[x for x in b[key]if x[tk]<t]
  assert not any(r['actualTick']==t and r['actualMite']==first['actualMite']and r['litterCell']==first['litterCell']for r in a['actualLitterSupplements'])
 else:assert daytable(A)==daytable(B) and a['actualLitterSupplements']==b['actualLitterSupplements'] and a['founders']==b['founders']
 counts=collections.Counter(r['actualMite']for r in last if r['actualF0']);return {'environment':env,'actualR339EnergyAndMineral':old,'actualNewIsolatedLastMineral':new,'actualDistinctF0ReceivingLastMineral':len(counts),'actualF0LastMineralPayments':sum(counts.values()),'actualAllGenerationLastMineralPayments':len(last),'actualFirstLastPhysicalPayment':first,'actualPriorSameCompleteDailyPrefix':n,'actualMaterialF0AndNearestRealBroodProtected':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,prior,out=map(Path,sys.argv[2:]);assert digest(prior/'summary.json')=='4ef4f5c892c16194568abe66be392dccb14fb0d4d60d2cde4b2c1c51864dfa48';hist=read(prior/'summary.json');results=[];binary=None
  for env in ('grassland','wetland'):
   f=raw/('r344-f0-'+env+'-energy-mineral');seal(f);r=read(f/'comparison.json');assert r['actualMaterialF0AndNearestRealBroodProtected'] and r['environment']==env
   assert (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source[1:]];t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t
   prev=next(v for v in hist['actualFourNormal100F0Fields']if v['environment']==env);assert r['actualR339EnergyAndMineral']==prev['actualEnergyAndSpareMineral']['actualNewPaidDetrital'];results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualTwoTrueNewPaidLastMineralFields':results,'actualOldTwoExactR339EyesNotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
