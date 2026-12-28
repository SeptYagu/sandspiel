"""Independent actual 450 native exact original mother/descendant/live lineage audit."""
from pathlib import Path
import sys,json,collections
p=Path(sys.argv[1]);rows=[json.loads(x)for x in(p/'actual-450-lineage.ndjson').read_text().splitlines()];o=rows[0];daily=rows[1:-1];end=rows[-1]
t=json.loads((p/'actual-terminal-trial.json').read_text());R=t['records'];q=json.loads((p/'actual-quarter-receipts.json').read_text())
B=1199;DL=331200;MDL=62400;END=404399
assert not t['no_expiry'] and not t['rest'] and t['cooldown']==0
assert len(daily)==47 and [r['tick']for r in daily]==sorted([B,*[B+d*9600 for d in range(1,43)],MDL,MDL+16,DL,DL+16])
assert o['actualSelfFundedQualificationProfile'] is True and o['actualOldMiteNormalPaidBrood'] is False and o['actualPaidLitterInsteadProducer'] is True
assert o['kind']=='actual-opening' and o['actual200RealPaidOpening']and o['actualNoLaterNutrition']and o['actualNormalPlantDeadline']==DL and o['actualNormalMiteDeadline']==MDL
assert [r['species']for r in R[:200]]==['Plant']*100+['Mite']*100
assert all(r['parent']is None and not r['arrival']and r['birth']==B for r in R[:200])
used=set()
for label,ids,species,br,body,pay in [('actualPlantReceipts',range(100),'Plant',55,17,[1,2]),('actualMiteReceipts',range(100,200),'Mite',65,1,[1,1])]:
 a=o[label];assert len(a)==100
 for r,i in zip(a,ids):
  assert r['actualOriginalId']==i and r['actualBirthStamp']==1 and r['paid']==pay
  assert r['site'] not in used and r['bed'] not in used and r['bed']==r['site']+1;used|={r['site'],r['bed']}
  before,after=r['sourceBefore'],r['sourceAfter'];assert before['species']==after['species']=='Soil'and before['ra']-after['ra']==pay[1]and before['rb']-after['rb']==pay[0]
  assert r['brush']['species']==species and r['brush']['ra']==br and r['brush']['rb']==0
  cell=r['plantAfter'if species=='Plant'else'miteAfter'];assert cell['species']==species and cell['rb']==body and cell['ra']==(70 if species=='Plant' else 65)
owned=set(range(100,200));mite={i:r for i,r in enumerate(R)if r['species']=='Mite'}
for i,r in mite.items():
 if i<200:continue
 parent=r['parent']
 if parent is None:assert r['arrival']
 else:
  assert not r['arrival']and parent<i and parent in mite and mite[parent]['birth']<=r['birth'] and (mite[parent]['finish']is None or r['birth']<=mite[parent]['finish'][0])
  if parent in owned:owned.add(i)
def state(tick):
 counts=collections.Counter()
 for i,r in mite.items():
  if r['birth']>tick:continue
  if i>=200:
   if r['parent']is None:counts['all_mite_immigrants']+=1
   else:
    counts['all_mite_births']+=1
    if i in owned:
     counts['original_family_true_descendants']+=1
     counts['original_family_descendants_by_initial_normal_limit']+=r['birth']<=MDL
    if r['parent']in range(100,200):
     counts['original_mite_direct_births']+=1;counts['original_mite_direct_by_normal_limit']+=r['birth']<=MDL
  if r['finish']is None or r['finish'][0]>tick:
   counts['all_mite_living']+=1
   counts['original_mite_living']+=i in range(100,200)
   counts['original_family_living']+=i in owned
   counts['independent_immigrant_family_living']+=i not in owned
 keys=['all_mite_births','all_mite_immigrants','all_mite_living','original_mite_living','original_family_living','original_family_true_descendants','original_family_descendants_by_initial_normal_limit','original_mite_direct_births','original_mite_direct_by_normal_limit','independent_immigrant_family_living']
 return {k:counts[k]for k in keys}
events=sorted({B}|{r['birth']for r in mite.values()}|{r['finish'][0]for r in mite.values()if r['finish']});assert events[-1]<=END
pure_peak=all_peak=0;first_live=first_desc=first_direct=None;pure_tick=all_tick=B
for tick in events:
 a=state(tick)
 if a['original_family_living']>pure_peak:pure_peak=a['original_family_living'];pure_tick=tick
 if a['all_mite_living']>all_peak:all_peak=a['all_mite_living'];all_tick=tick
 if first_live is None and a['original_family_living']>=1000:first_live=tick
 if first_desc is None and a['original_family_true_descendants']>=1000:first_desc=tick
 if first_direct is None and a['original_mite_direct_by_normal_limit']>=1000:first_direct=tick
assert end['actualOriginalFamilyLivePeak']==pure_peak and end['actualWholeFieldMitePeak']==all_peak
assert end['actualFirstOriginalFamilyLive1000']==first_live and end['actualFirstOriginalFamilyDescendants1000']==first_desc and end['actualFirstOriginalDirectNormal1000']==first_direct
assert end['actualFinalFamily']==state(END) and end['actualFamilyChecks']>=50400 and end['actualInitial100Plants']==end['actualInitial100Mites']==100
peaks=[json.loads(x)for x in(p/'actual-450-family-peak.ndjson').read_text().splitlines()]
for v in peaks:
 a=state(v['tick']);assert a==v['actualFamily'] and a['all_mite_living']==v['actualCoarseMites']and v['actualPhysicalStock']==o['actualStock']
assert peaks[-1]['actualFoundingMitesLivePeak']==pure_peak and peaks[-1]['actualWholeFieldMitePeak']==all_peak
assert any(v['actualFamily']['original_family_living']==pure_peak for v in peaks)and any(v['actualFamily']['all_mite_living']==all_peak for v in peaks)
for v in daily:
 assert state(v['tick'])==v['actualFamily'] and v['physical']['stats'][15]==v['actualFamily']['all_mite_living'] and v['actualStock']==o['actualStock'] and v['actualGraph']['independentOwnerOracleFalseEdges']==0
 assert v['physical']['tick']==v['tick']
seeds={i:r for i,r in enumerate(R)if r['species']=='Seed'and r['parent']is not None and r['parent']<100 and r['birth']<=DL}
assert len(seeds)==daily[-1]['actualGrassLineage']['directF0SeedCountByNormalDeadline']
from audit_self_funded_quarter_payments import audit_payments
side=daily[-1]['physical']['seed'];side_count=sum(side[k]for k in range(3,len(side),3))
expected_packets=daily[-1]['actualBank']['actualPhysicalCounters'][0]
payment=audit_payments(q,R,450,DL,END,expected_packets,side_count)
assert payment['actualRealF0DirectNormal']==len(seeds)
f0direct_by=[0]*100
for r in seeds.values():f0direct_by[r['parent']]+=1
mite_direct_by=[0]*100
for v in mite.values():
 if v['parent'] in range(100,200) and v['birth']<=MDL and not v['arrival']:mite_direct_by[v['parent']-100]+=1
direct_mite_normal=state(MDL)['original_mite_direct_by_normal_limit']
assert sum(mite_direct_by)==direct_mite_normal
# All native new actions carry real target identities and real donor material.
rows=json.loads((p/'actual-paid-litter-instead-producer.json').read_text())
owners=collections.Counter();target_kinds=collections.Counter();plant_owners=set();seed_owners=set();original_mites=set();original_plants=set()
for v in rows:
 i,j,k,tk,owner=v['miteSite'],v['donorSite'],v['targetSite'],v['tick'],v['mite']
 assert len({i,j,k})==3 and all(0<=m<450*450 for m in (i,j,k))
 a,b,d,e=v['before'],v['after'],v['donorBefore'],v['donorAfter']
 w,n=a['rb']&15,a['rb']>>4;dw,dn=d['ra']&15,d['ra']>>4
 assert a['species']==b['species']=='Mite' and 72<=a['ra']<=79 and w>0 and n==0 and b['ra']==a['ra']and b['rb']==(16|w)and b['clock']==a['clock']
 assert d['species']==e['species']=='Organic' and v['donorTemperature']>0 and e['ra']==((dn-1)<<4)|dw and e['rb']==d['rb']and e['clock']==d['clock']
 assert len(v['donorCardinalSpecies'])==4 and v['donorContactsLivingProducer']==any(s in ('Plant','Seed','TreeRoot','TreeStem','TreeLeaf','TreeSeed')for s in v['donorCardinalSpecies'])
 assert (dn>=3 if v['donorContactsLivingProducer'] else dn>=2) and 3<=v['miteTemperature']<=42
 assert v['actualPaidMineral']==1 and v['targetBefore']==v['targetAfter']
 x,y=divmod(i,450);u,w0=divmod(j,450);assert max(abs(x-u),abs(y-w0))==1
 mt=R[owner];assert mt['species']=='Mite' and mt['birth']<=tk<=(mt['finish']or[END])[0]
 stamp=mt['birth']//1200+1;age=tk//1200+1-stamp;jitter=((stamp*0x97f4a7c1&0xffffffff)>>16)%16
 assert v['miteStamp']==stamp and 2<=age<32+jitter
 owners[owner]+=1
 if 100<=owner<200:original_mites.add(owner)
 kind=v['targetKind'];target_kinds[kind]+=1
 if kind=='Plant':
  assert v['targetQuarter'] is None and v['targetBefore']['species']=='Plant'and v['targetBefore']['ra']<46
  pr=v['targetPlantOwner'];r=R[pr];assert r['species']=='Plant'and r['birth']<=tk<=(r['finish']or[END])[0]
  plant_owners.add(pr)
  if pr<100:original_plants.add(pr)
 else:
  assert kind=='Quarter'and v['targetPlantOwner'] is None
  u,w0=divmod(k,450);assert abs(x-u)+abs(y-w0)==1
  qv=v['targetQuarter'];i0=qv['id'];r=R[i0];assert r['species']=='Seed'and r['parent']==qv['parent']and r['birth']==qv['born']<=tk<=(r['finish']or[END])[0]
  assert (qv['slot'][0]//2)*450+qv['slot'][1]//2==k
  seed_owners.add(i0)
proof=dict(actualMineralOnlyPayments=len(rows),actualTargetKinds=dict(target_kinds),actualRecipients=len(owners),actualOriginalMiteRecipients=len(original_mites),actualOriginalMitePayments=sum(owners[i]for i in original_mites),actualDistinctImmediatelyUntouchedPlantOwners=len(plant_owners),actualOriginalPlantOwnersImmediatelyUntouched=len(original_plants),actualDistinctImmediatelyUntouchedQuarterSeeds=len(seed_owners),actualPaidMineralAndTrueTargetIdentityExact=True)
print(json.dumps(dict(scope='Actual native original100 plant and original100 mite lineage, pure ancestor-family stable population from real individual births/deaths with natural immigration separate. No publication or LIFE120.',scene=o['scene'],actualInitialExact200Payments=True,actualDirectF0GrassSeedsWithinNormalLimit=len(seeds),actualDirectF0GrassSeedsByMother=f0direct_by,actualDirectF0GrassNormalGoalReached=len(seeds)>=1000,actualOriginal100MiteDirectNormalByParent=mite_direct_by,actualOriginal100MiteDirectNormal=direct_mite_normal,actualOriginal100MiteDirectNormalGoalReached=direct_mite_normal>=1000,actualWholeFieldMitePeak=all_peak,actualWholeFieldPeakTick=all_tick,actualOriginalMiteFamilyLivePeak=pure_peak,actualOriginalMiteFamilyPeakTick=pure_tick,actualFirstOriginalFamilyLive1000=first_live,actualFirstOriginalFamilyDescendants1000=first_desc,actualFirstOriginalMiteDirectNormal1000=first_direct,actualOriginalMiteFamilyAtNormalLimit=state(MDL),actualOriginalMiteFamilyFinal=state(END),actualPaidQuarterPackets=payment["actualPaidQuarterPackets"],actualPaymentProof=payment,actualPaidLitterProducerProof=proof,actualNoExpiry=False,actualWholeWaterAndQuarterMinerals=o['actualStock']),indent=2))
