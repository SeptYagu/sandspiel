"""Actual one-unit upward warm wet fertility gradient with independent existing R352 comparators."""
from pathlib import Path
import json,os,collections,sys
P=Path(__file__).resolve().parent;Q=P.parent/'mite-isolated-last-organic-r344'/'review.py'
s=Q.read_text().split("\nif __name__=='__main__':",1)[0]
needle="'crown-wet-litter-near-detrital-energy-mineral-isolated-last')"
assert s.count(needle)==1;s=s.replace(needle,"'crown-wet-litter-near-detrital-energy-mineral-isolated-last','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-near-spare-seed-priority','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare-seed-priority','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare-seed-alternative','crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare-vertical-wet-mineral')")
q={'__file__':str(Q),'__name__':'r348_r344_common'};exec(compile(s,str(Q),'exec'),q)
read=q['read'];digest=q['digest'];seal=q['seal'];rich=q['rich'];common=q['common'];daytable=q['daytable']
source2=['42d0b8b7a08820b9db720222b2ada7b614c1cb9a','5cb81060dec156b9c3192f00fdd579b1a1d6621c','826e480b79b182483c8b572a928661675d4957f6']
source3=['d47353a95906d99ec83dfcee5414b5a29effc9f1',*source2[1:]]
bin2='b450203502dc85b17b4cb31246eabd353133f730a2e5e06dda084f3d8f189a70'
bin3='20636ba5c8c429dd9535192cfa325fe1c6c5239d4bba02ffb2bdc03b19aee867'
seals2={'grassland':'1598471ac338713b337c72cfafc2db598a8a5fb1ef2abe2bf67a09a3da326e90','wetland':'a75272cdd18d5f4685af32da6d13a85cd40d08da8d1863624c97dc25eca6e32f'}
seals3={'grassland':'8ca5a052017d2ed9eddeb768952b3dc3b85df8c2cc67ccbf109b5d6a3633564c','wetland':'748664ff186710e84a295d1a27dec2dc9b443da8ab15f87f38761c741eb50c25'}
arm0='crown-wet-litter-near-detrital-energy-mineral-isolated-last-small-graze-ready-broad-spare'
def pair(A,C,B):
 seal(A);seal(C);a,c,b=read(A/'window.json'),read(C/'window.json'),read(B/'window.json');env=a['environment']
 assert env in seals2 and a['arm']==arm0 and c['arm']==arm0+'-seed-priority' and b['arm']==arm0+'-vertical-wet-mineral'
 assert digest(A/'evidence.sha256')==seals2[env] and digest(C/'evidence.sha256')==seals3[env]
 assert (A/'source').read_text().splitlines()==source2 and (C/'source').read_text().splitlines()==source3 and (A/'binary.sha256').read_text().strip()==bin2 and (C/'binary.sha256').read_text().strip()==bin3
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source2[1:]]
 common(A,B);common(C,B);assert 'MITE_WINDOW_NEUTRAL'in(B/'neutral.log').read_text()
 old,prior,new=rich(A,'early',True),rich(C,'early',True),rich(B,'early',True);assert old==read(A/'comparison.json')['actualSpareMineralAppetite']
 total=b['actualR355VerticalPaid'];empty=b['actualR355VerticalPaidIntoEmpty'];contact=b['actualR355VerticalPaidWithHydratedZeroNPlantContact'];assert 0<=contact<=empty<=total
 initial,final=b['actualR355InitialMineralCompartments'],b['actualR355FinalMineralCompartments'];assert len(initial)==len(final)==9 and all(x>=0 for x in initial+final) and sum(initial)==sum(final)==b['finalLedger'][1]
 uptake=b['actualR355GrassMineralFlow'];assert len(uptake)==7 and uptake[0]==b['openingTick'] and uptake[1]==b['openingTick']+76800 and uptake[2]==1 and all(x>=0 for x in uptake[3:])
 first=b['actualR355FirstVerticalPaid'];root=b['actualR355FirstRootContact'];assert (first is not None)==(total>0) and(root is not None)==(contact>0)
 def check(r):
  x,y,x1,y1=(r[k]for k in ('actualUpperBefore','actualLowerBefore','actualUpperAfter','actualLowerAfter'))
  assert x['species']==y['species']==x1['species']==y1['species']=='Soil'and x['rb']>0 and y['rb']>0 and y['ra']>=x['ra']+2
  assert x1==dict(x,ra=x['ra']+1) and y1==dict(y,ra=y['ra']-1)
  assert r['actualUpperTemperature']>0 and r['actualLowerTemperature']>0 and r['actualHydrologyTick']//8%2==0
  i,j=r['actualUpper'],r['actualLower'];assert j==i+1 and i//300==j//300 and 0<=i<j<90000
  assert b['openingTick']<=r['actualTick']<=b['openingTick']+76800
 if first:check(first)
 if root:check(root);assert root['actualUpperBefore']['ra']==0 and root['actualHydratedZeroNPlantContacts']>0
 n=9
 if first:
  t=first['actualTick'];n=max(1,(t-b['openingTick']-1)//9600+1);assert daytable(A)[:n]==daytable(B)[:n]
  for k,tk in [('actualAllMiteMealReceipts','actualTick'),('actualLitterSupplements','actualTick'),('actualWindowRows','tick')]:assert [v for v in a[k]if v[tk]<t]==[v for v in b[k]if v[tk]<t]
 else:
  assert daytable(A)==daytable(B)
  for k in ('actualAllMiteMealReceipts','actualLitterSupplements','actualWindowRows','founders','actualMiteDiscountReceipts','finalLedger','direct'):assert a[k]==b[k]
 return {'environment':env,'arm':b['arm'],'actualPriorR352SameOpening':old,'actualR353VisiblePrioritySameOpening':prior,'actualR355UpwardWetMineral':new,'actualInitialMineralStocksNotBioavailability':initial,'actualFinalMineralStocksNotBioavailability':final,'actualLivingGrassMineralFlowSeparateFromIndividualSoilParticleProvenance':uptake,'actualOneUnitVerticalMineralTransfers':total,'actualVerticalTransfersIntoPreviouslyZeroN':empty,'actualVerticalZeroNTransfersWithHydratedZeroNGrassContact':contact,'actualFirstPhysicalPaidVertical':first,'actualFirstPhysicalPaidAtHydratedZeroNGrassContact':root,'actualPriorSameCompleteDailyPrefix':n,'actualMaterialClosureNoSyntheticNutrition':True,'actualContactNotProofThatSameMineralWasAbsorbedByRoot':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,C,B=map(Path,sys.argv[2:]);(B/'comparison.json').write_text(json.dumps(pair(A,C,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,out=map(Path,sys.argv[2:]);results=[];binary=None
  for env in ('grassland','wetland'):
   f=raw/('r355-f0-'+env+'-broad-vertical-wet-mineral');seal(f);r=read(f/'comparison.json')
   assert r['environment']==env and r['arm']==arm0+'-vertical-wet-mineral' and r['actualMaterialClosureNoSyntheticNutrition'] and (f/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*source2[1:]]
   t=(f/'binary.sha256').read_text().strip();binary=t if binary is None else binary;assert binary==t;results.append(r)
  out.mkdir(exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinary':binary,'actualTwoNewVerticalWetMineralFields':results,'actualOldR352AndR353NotRerun':True,'noProductOrPublish':True},indent=2,sort_keys=True)+'\n')
