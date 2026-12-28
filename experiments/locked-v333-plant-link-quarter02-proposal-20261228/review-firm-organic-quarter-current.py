"""Independent actual 450 native exact original mother/descendant/live lineage audit."""
from pathlib import Path
import sys,json,collections
p=Path(sys.argv[1]);rows=[json.loads(x)for x in(p/'actual-450-lineage.ndjson').read_text().splitlines()];o=rows[0];daily=rows[1:-1];end=rows[-1]
t=json.loads((p/'actual-terminal-trial.json').read_text());R=t['records'];q=json.loads((p/'actual-quarter-receipts.json').read_text())
B=1199;DL=331200;MDL=62400;END=404399
assert not t['no_expiry'] and not t['rest'] and t['cooldown']==0
assert len(daily)==47 and [r['tick']for r in daily]==sorted([B,*[B+d*9600 for d in range(1,43)],MDL,MDL+16,DL,DL+16])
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
paid={};rows=q['actualAllPacketFundingRows']
for tick,site,parent,ids,water,energy,residual,unused,W,N,E in rows:
 assert len(ids)==len(water)==len(energy)==4 and N==0 and sum(water)+residual==W and sum(energy)+unused==E and unused==0
 assert (W==1 and E>=48)or(W>=2 and E>=76)
 assert all(0<=x<=1 for x in water)and all(x>=12 for x in energy)
 for i in ids:
  assert i not in paid and R[i]['species']=='Seed'and R[i]['parent']==parent and R[i]['birth']==tick and not R[i]['arrival'];paid[i]=parent
fin=q['actualAllQuarterFinishRows'];alive=q['actualFinalIndependentPhysicalOwnerSlots'];assert len(fin)+len(alive)==len(paid)
assert set(paid)=={r[0]for r in fin}|{r[1]for r in alive}
for i,parent,tick,cause,pos,left in fin:assert paid[i]==parent and R[i]['finish']==[tick,cause]
f0direct_by=[0]*100
for r in seeds.values():f0direct_by[r['parent']]+=1
# Actual prior-to-bite physiological refusal is an event, not a
# saved seed or guaranteed reproductive opportunity. Verify real owner,
# actual physical encoded grain funding, actual consumer identity and fate.
funding={i:(parent,tick,w,e)for tick,site,parent,ids,water,energy,*_ in rows for i,w,e in zip(ids,water,energy)}
ref=q['actualRealPaidNeedRefusals'];ref_ids=set();ref_mites=set();refN=collections.Counter()
for seed,parent,consumer,tick,site,before,pos,E,W,born in ref:
 assert seed in funding and funding[seed]==(parent,born,W,E)and born<=tick and R[seed]['species']=='Seed'
 assert R[seed]['finish']is None or R[seed]['finish'][0]>=tick
 assert consumer in mite and mite[consumer]['birth']<=tick and (mite[consumer]['finish']is None or mite[consumer]['finish'][0]>=tick)
 assert before['species']=='Mite'and before['ra']>=72 and before['rb']&15>0
 assert len(pos)==2 and all(0<=x<900 for x in pos)
 j=(pos[0]//2)*450+pos[1]//2;assert abs(site//450-j//450)+abs(site%450-j%450)==1
 ref_ids.add(seed);ref_mites.add(consumer);refN[before['rb']>>4]+=1
paid_meals=q['actualAllActualQuarterMealReceipts'];paid_meal_ids=set()
for i,tick,site,before,after,dw,E in paid_meals:
 assert i in funding and i not in paid_meal_ids and R[i]['finish']==[tick,'Eaten']
 assert before['species']==after['species']=='Mite'and (before['ra']<72 or before['rb']&15==0)
 assert before['rb']>>4==after['rb']>>4 and after['ra']==min(100,before['ra']+min(E,7))and (before['rb']&15)+dw==after['rb']&15
 paid_meal_ids.add(i)
result_ref=dict(actualPaidNeedRefusalEvents=len(ref),actualDistinctRefusedGrainIDs=len(ref_ids),actualDistinctRefusedInitial100MaternalGrains=sum(paid[i]<100 for i in ref_ids),actualDistinctRealMiteConsumerIDs=len(ref_mites),actualRefusalBeforeN=dict(refN),actualRefusedGrainFates=dict(collections.Counter(R[i]['finish'][1]if R[i]['finish']else'AliveD42'for i in ref_ids)),actualPaidQuarterMeals=len(paid_meals))
rooted=q['actualAllRootedChildReceipts'];proof=q['actualFirmOrganicRootSupportReceipts']
funded_roots={r[0]:r for r in fin if r[3]=='Germinated'}
assert len(rooted)==len(funded_roots)
root_by={r[0]:r for r in rooted};assert len(root_by)==len(rooted) and set(root_by)==set(funded_roots)
organic={}
for seed,child,tick,i,j,k,support,land_t,bed_t,support_t in proof:
 assert seed not in organic and (j,k)==(i+1,i+2) and i%450<448
 assert support['species']=='Soil' and bed_t>0 and support_t>0
 assert seed in root_by and root_by[seed][:5]==[seed,child,tick,i,j]
 organic[seed]=child
actual_root_counts=collections.Counter();actual_organic_fates=collections.Counter();actual_organic_age_days=[]
for seed,child,tick,i,j,before,after in rooted:
 assert seed in paid and R[seed]['finish']==[tick,'Germinated']
 assert R[child]['species']=='Plant' and R[child]['parent']==seed and R[child]['birth']==tick and not R[child]['arrival']
 assert before['species']==after['species'] and j==i+1
 if before['species']=='Soil':
  assert seed not in organic and before['ra']-after['ra']==1 and before['rb']-after['rb']==1
 else:
  assert before['species']=='Organic' and organic[seed]==child and before['ra']&15>0 and before['ra']>>4>1
  assert after['ra']==(((before['ra']>>4)-1)<<4)|((before['ra']&15)-1) and before['rb']==after['rb']
  f=R[child]['finish'];actual_organic_fates[f[1] if f else 'AliveD42']+=1
  actual_organic_age_days.append(((f[0]if f else END)-tick)/9600)
 actual_root_counts[before['species']]+=1
assert len(organic)==actual_root_counts['Organic']
result_roots=dict(actualPaidRootCountsBySubstrate=dict(actual_root_counts),actualPaidFirmOrganicRootCount=len(organic),actualOrganicRootFromOriginal100MaternalGrains=sum(paid[seed]<100 for seed in organic),actualOrganicRootChildFates=dict(actual_organic_fates),actualOrganicRootChildLifetimeDays=actual_organic_age_days)

print(json.dumps(dict(scope='Actual native supported organic quarter root original100 plant and original100 mite lineage, exact paid root evidence and preserved paid-need appetite, pure ancestor-family stable population from real individual births/deaths with natural immigration separate. No publication or LIFE120.',scene=o['scene'],actualInitialExact200Payments=True,actualDirectF0GrassSeedsWithinNormalLimit=len(seeds),actualDirectF0GrassSeedsByMother=f0direct_by,actualWholeFieldMitePeak=all_peak,actualWholeFieldPeakTick=all_tick,actualOriginalMiteFamilyLivePeak=pure_peak,actualOriginalMiteFamilyPeakTick=pure_tick,actualFirstOriginalFamilyLive1000=first_live,actualFirstOriginalFamilyDescendants1000=first_desc,actualFirstOriginalMiteDirectNormal1000=first_direct,actualOriginalMiteFamilyAtNormalLimit=state(MDL),actualOriginalMiteFamilyFinal=state(END),actualPaidQuarterPackets=len(rows),actualPaidNeedEvidence=result_ref,actualPaidRootEvidence=result_roots,actualNoExpiry=False,actualWholeWaterAndQuarterMinerals=o['actualStock']),indent=2))
