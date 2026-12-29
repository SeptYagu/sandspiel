"""Independent actual 450 native exact original mother/descendant/live lineage audit."""
from pathlib import Path
import sys,json,collections
p=Path(sys.argv[1]);rows=[json.loads(x)for x in(p/'actual-450-lineage.ndjson').read_text().splitlines()];o=rows[0];daily=rows[1:-1];end=rows[-1]
t=json.loads((p/'actual-terminal-trial.json').read_text());R=t['records'];q=json.loads((p/'actual-quarter-receipts.json').read_text())
B=1199;DL=331200;MDL=62400;END=404399
assert not t['no_expiry'] and not t['rest'] and t['cooldown']==0
assert len(daily)==47 and [r['tick']for r in daily]==sorted([B,*[B+d*9600 for d in range(1,43)],MDL,MDL+16,DL,DL+16])
assert o['actualSelfFundedQualificationProfile'] is True and o['actualOldMiteNormalPaidBrood'] is False and o['actualPaidLitterInsteadProducer'] is False and o['actualPaidSoilDrinkSpareMineral'] is False and o['actualRealDiagonalSoilRoot'] is True and o['actualPaidYoungPlantMinimumGraze'] is True and o['actualSupportedDensityRoll'] is True and o['actualExposedPaidHuskMineral'] is False and o['actualPaidDirectRootReserveGraze'] is True and o['actualCompletePaidGrainMineral'] is False and o['actualPaidSoilDirectBrood'] is False and o['actualGravityIsolatedRootSeat'] is False and o['actualNeededCrowdedFineInsteadPlant'] is True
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
di=json.loads((p/'actual-real-diagonal-soil-root.json').read_text());anchors={};visits=0;parents=set()
def geom(i,k,path):
 assert all(0<=v<450*450 for v in (i,k,path))
 x,y=divmod(i,450);a,b=divmod(k,450);assert b==y+1 and abs(x-a)==1 and path in (i+1,a*450+y)
for v in di['actualAnchorContexts']:
 i,k,path,owner=v['root'],v['soil'],v['path'],v['owner'];geom(i,k,path)
 assert (owner,i,k,path)not in anchors
 r=R[owner];assert r['species']=='Plant'and r['birth']<=v['first']<=v['last']<=(r['finish']or[END])[0]
 assert v['firstSoil']['species']=='Soil'and v['firstPath']['species']=='Empty'and v['visits']>0
 anchors[(owner,i,k,path)]=v;visits+=v['visits'];parents.add(owner)
paid=collections.Counter();paid_owners=set();f0=collections.Counter()
for v in di['actualWaterMineralPayments']:
 i,k,path,owner,t=v['root'],v['soil'],v['path'],v['owner'],v['tick'];geom(i,k,path)
 z=anchors[(owner,i,k,path)];assert z['first']<=t<=z['last']
 a,b=v['rootBefore'],v['rootAfter'];c,d=v['soilBefore'],v['soilAfter'];dw,dn=v['waterPaid'],v['mineralPaid']
 assert a['species']==b['species']=='Plant'and c['species']==d['species']=='Soil'and v['actualPath']['species']=='Empty'
 assert dw in (0,1)and dn in (0,1)and dw+dn>0 and v['soilTemperature']>0
 assert b['ra']==a['ra']and (b['rb']&15)==(a['rb']&15)+dw and (b['rb']>>4)==(a['rb']>>4)+dn
 assert d['ra']==c['ra']-dn and d['rb']==c['rb']-dw and (dn==0 or d['ra']>=1)
 assert v['rootStamp']==R[owner]['birth']//1200+1
 paid['water']+=dw;paid['mineral']+=dn;paid_owners.add(owner)
 if owner<100:f0['water']+=dw;f0['mineral']+=dn
proof=dict(actualUniqueAnchorContexts=len(anchors),actualAnchorVisitsNotDistinctIndividuals=visits,actualDistinctAnchoredOwners=len(parents),actualOriginal100OwnersAnchored=sum(i<100 for i in parents),actualDistinctPaidOwners=len(paid_owners),actualPaymentRows=len(di['actualWaterMineralPayments']),actualPaid=dict(paid),actualOriginal100Paid=dict(f0),actualTruePhysicalRootAndDebitProof=True)
g1={i for i,r in enumerate(R)if r['species']=='Plant'and r['parent']in seeds}
young=json.loads((p/'actual-paid-young-graze.json').read_text());young_plants=set();young_mites=set();actual_young=collections.Counter()
for v in young:
 tick,owner,mit,i,j=v['tick'],v['plant'],v['mite'],v['miteSite'],v['plantSite'];assert i!=j and 0<=i<450*450 and 0<=j<450*450
 a,b,c,d=v['miteBefore'],v['miteAfter'],v['plantBefore'],v['plantAfter'];dw,dn,e=v['waterPaid'],v['storedMineralPaid'],v['energyPaid']
 assert a['species']==b['species']=='Mite' and c['species']==d['species']=='Plant' and b['clock']==a['clock']and d['clock']==c['clock']
 aw,an,cw,cn=a['rb']&15,a['rb']>>4,c['rb']&15,c['rb']>>4
 assert 13<=c['ra']<46 and c['ra']-e>=12 and b['ra']==a['ra']+e>=72 and d['ra']==c['ra']-e>0
 assert e==min(24,100-a['ra'],c['ra']-12)>0
 assert dw==min(cw,1,6-aw)and dn==min(cn,1,14-an)
 assert (b['rb']&15,b['rb']>>4,d['rb']&15,d['rb']>>4)==(aw+dw,an+dn,cw-dw,cn-dn)
 assert aw+dw>0 and an+dn>0
 oldsmall=23<=c['ra']<46 and an>0 and aw+cw>0 and min(24,100-a['ra'],c['ra']-22)>0 and a['ra']+min(24,100-a['ra'],c['ra']-22)>=72
 assert not oldsmall
 pr=R[owner];mr=R[mit]
 assert pr['species']=='Plant'and mr['species']=='Mite'and pr['birth']==v['plantBirth']<=tick<=(pr['finish']or[END])[0]and mr['birth']<=tick<=(mr['finish']or[END])[0]
 assert v['plantStamp']==pr['birth']//1200+1 and 0<=tick//1200-pr['birth']//1200<4
 x,y=divmod(i,450);a1,b1=divmod(j,450);assert max(abs(x-a1),abs(y-b1))==1
 young_plants.add(owner);young_mites.add(mit);actual_young['energy']+=e;actual_young['water']+=dw;actual_young['mineral']+=dn
youngproof=dict(actualYoungBiteCount=len(young),actualDistinctPreservedYoungPlantOwners=len(young_plants),actualDistinctGrazers=len(young_mites),actualOriginal100MiteRecipients=sum(i in range(100,200)for i in young_mites),actualG1Owners=sum(i in g1 for i in young_plants),actualPaid=dict(actual_young),actualPreservedStructuralMaternalOwnershipAndRealDebits=True)
# Each physical roll must belong to the exact actual paid packet inventory.
packets={}
for tick,head,parent,ids,ws,es,*rest in q['actualAllPacketFundingRows']:
 for n,idx in enumerate(ids):
  assert idx not in packets;packets[idx]=(parent,[tick,ws[n],es[n]])
rolls=q['actualSupportedDensityRolls'];moved=collections.Counter();firstroll={};density_drop=0
for r in rolls:
 seed,pa,tick=r['seed'],r['parent'],r['tick'];a1,b1=r['from'];a2,b2=r['to'];sa,sb=r['supportFrom'],r['supportTo']
 assert 0<=a1<900 and 0<=a2<900 and 0<=b1<900 and b1==b2 and b1%2==0
 assert a2==a1+(-1 if a1%2==0 else 1) and a1//2!=a2//2
 assert len({seed,sa,sb})==3 and packets[seed]==(pa,r['grain']) and packets[sa][1]==r['supportFromGrain'] and packets[sb][1]==r['supportToGrain']
 for i in (seed,sa,sb):
  z=R[i];assert z['species']=='Seed' and z['birth']==packets[i][1][0]<=tick<=(z['finish']or[END])[0]
  if i==seed:assert z['birth']<tick
 ls,lt=r['sourceLanes'],r['targetLanes'];j1=a1%2;j2=a2%2
 src,dst=r['sourceDensity'],r['targetDensity']
 assert len(ls)==len(lt)==4 and src==sum(x is not None for x in ls) and dst==sum(x is not None for x in lt)
 assert src>=dst+2 and ls[j1]==r['grain'] and ls[j1+2]==r['supportFromGrain'] and lt[j2] is None and lt[j2+2]==r['supportToGrain']
 assert r['sourceCell']['species'] in ('Empty','Steam','Cloud','Gas') and r['targetCell']['species'] in ('Empty','Steam','Cloud','Gas')
 assert all(x>=0 for x in r['physicalBankStock'])
 density_drop+=src*src+dst*dst-(src-1)**2-(dst+1)**2;moved[seed]+=1;firstroll.setdefault(seed,tick)
# A latter paid germination and a prior roll are association, not the
# counterfactual saved-seed count. The original true rooting ledger remains.
roots={r[0]:r for r in q['actualAllRootedChildReceipts']}
germinated={i for i in moved if i in roots}
assert all(firstroll[i]<=roots[i][2] for i in germinated)
rollproof=dict(actualNewLevelRollOperations=len(rolls),actualDistinctPaidGrainsMoved=len(moved),
 actualOriginalF0QuarterSeedsMoved=sum(i in seeds for i in moved),actualLaterPaidRootingMovedGrains=len(germinated),
 actualLaterPaidRootingMovedF0Grains=sum(i in seeds for i in germinated),actualLocalDensitySquaredReductionSummed=density_drop,
 actualTwoRealSupportingGrainsAndNoOverwrite=True,firstOperationTick=min(firstroll.values(),default=None))
# Actual exposed existing quarter husks, not complete grain/soil mining.
shells=q.get('actualExposedPaidHuskMineral',[]);assert not shells;mites=set();protected=set();first_shell={};paid_quarters=0
for v in shells:
 t,m,i,s,pa=v['tick'],v['mite'],v['miteSite'],v['selectedSeed'],v['selectedParent']
 x,y=divmod(i,450);sx,sy=v['selectedSlot'];assert 0<=x<450 and 0<=y<450 and abs(x-sx//2)+abs(y-sy//2)==1
 a,b=v['before'],v['after'];assert a['species']==b['species']=='Mite' and 72<=a['ra']<=79 and a['ra']==b['ra'] and a['clock']==b['clock'] and a['rb']%16>0 and a['rb']>>4==0 and b['rb']==a['rb']+16
 assert v['miteTemperature']>=3 and v['miteTemperature']<=42
 mrec=R[m];srec=R[s];stamp=v['miteStamp'];jitter=(((stamp*0x97f4a7c1)&0xffffffff)>>16)%16;age=(t//1200+1-stamp)%65535
 assert mrec['species']=='Mite' and mrec['birth']<=t<=(mrec['finish']or[END])[0] and stamp==mrec['birth']//1200+1 and 2<=age<32+jitter
 assert srec['species']=='Seed' and srec['parent']==pa and srec['birth']<=t<=(srec['finish']or[END])[0] and packets[s]==(pa,v['selectedGrain'])
 assert v['bankStockBefore'][0]==v['bankStockAfter'][0] and v['bankStockBefore'][1]-v['bankStockAfter'][1]==4
 total=0;seen=set()
 for r in v['donors']:
  ox,oy=r['slot'];k=r['site'];assert 0<=ox<900 and 0<=oy<900 and k==ox//2*450+oy//2 and tuple(r['slot'])not in seen;seen.add(tuple(r['slot']))
  px,py=divmod(k,450);assert abs(px-x)+abs(py-y)<=1
  assert r['siteTemperature']>0 and (r['siteCell']['species']=='Mite'if k==i else r['siteCell']['species']in('Empty','Steam','Cloud','Gas'))
  if r['belowSite'] is not None:
   assert py<449 and r['belowSite']==k+1
   below=r['belowCell']['species'];assert below not in ('Plant','Seed','TreeRoot','TreeStem','TreeLeaf','TreeSeed','Fungus') and not(below=='Soil'and r['belowTemperature']>0)
  else:assert py==449 and r['belowCell']is None
  f,g=r['before'],r['after'];pay=r['actualPaidQuarters'];assert 1<=pay<=4 and f[0]-g[0]==pay and f[1]==g[1] and g[0]>=0
  total+=pay
 assert total==4 and v['actualWholeMineralPaid']==1
 paid_quarters+=total;mites.add(m);protected.add(s);first_shell.setdefault(m,t)
initial=mites&set(range(100,200))
later=collections.Counter(r['parent']for r in R if r['species']=='Mite'and r['parent']in initial and first_shell[r['parent']]<=r['birth']<=MDL)
shellproof=dict(actualExposedShellTransactions=len(shells),actualPaidQuarterMineral=paid_quarters,actualPaidWholeMiteN=paid_quarters//4,actualDistinctMiteRecipients=len(mites),actualOriginal100Recipients=len(initial),actualDistinctSelectedLiveSeedsPreservedAtAction=len(protected),actualDirectF0SelectedSeeds=sum(i in seeds for i in protected),actualLaterMiteDirectBirthsAssociationOnly=sum(later.values()),actualLaterMiteParentsAssociationOnly=len(later),firstActionTick=min(first_shell.values(),default=None))
# True rooted basal producer partial bite, without fabricated mineral or
# requiring that the actual grazer reach its later 72E brood reserve now.
rootgrazes=json.loads((p/'actual-paid-direct-root-graze.json').read_text());rgplant=set();rgmite=set();rgpay=collections.Counter();first_rg={}
for v in rootgrazes:
 tick,owner,m,i,j,k=v['tick'],v['plant'],v['mite'],v['miteSite'],v['plantSite'],v['rootSite']
 x,y=divmod(j,450);sx,sy=divmod(k,450);mx,my=divmod(i,450)
 assert all(0<=q<450*450 for q in (i,j,k)) and max(abs(mx-x),abs(my-y))==1
 assert (sx==x and sy==y+1)or(sy==y and abs(sx-x)==1)
 assert v['rootBed']['species'] in ('Soil','Organic')and v['rootBedTemperature']>0
 a,b,c,d=v['miteBefore'],v['miteAfter'],v['plantBefore'],v['plantAfter'];dw,dn,bite=v['waterPaid'],v['storedMineralPaid'],v['energyPaid']
 aw,an,cw,cn=a['rb']&15,a['rb']>>4,c['rb']&15,c['rb']>>4
 assert a['species']==b['species']=='Mite'and c['species']==d['species']=='Plant'and a['clock']==b['clock']and c['clock']==d['clock']
 assert aw>0 and an>0 and a['ra']<=79 and 23<=c['ra']<46
 assert bite==min(24,100-a['ra'],c['ra']-22)>0 and b['ra']==a['ra']+bite<72 and d['ra']==c['ra']-bite==22
 assert dw==min(cw,1,6-aw)and dn==min(cn,1,14-an)and (b['rb']&15,b['rb']>>4,d['rb']&15,d['rb']>>4)==(aw+dw,an+dn,cw-dw,cn-dn)
 pr,mr=R[owner],R[m];assert pr['species']=='Plant'and pr['birth']==v['plantBirth']<=tick<=(pr['finish']or[END])[0]and mr['species']=='Mite'and mr['birth']<=tick<=(mr['finish']or[END])[0]
 stamp=v['plantStamp'];jitter=(((stamp*0x97f4a7c1)&0xffffffff)>>16)%32;age=(tick//1200+1-stamp)%65535
 assert stamp==pr['birth']//1200+1 and 4<=age<256+jitter
 rgplant.add(owner);rgmite.add(m);first_rg.setdefault(owner,tick);rgpay['energy']+=bite;rgpay['water']+=dw;rgpay['mineral']+=dn
rg_after=collections.Counter(r['parent']for r in R if r['species']=='Seed'and r['parent']in rgplant and r['birth']>=first_rg[r['parent']])
rgproof=dict(actualNewDirectRootGrazes=len(rootgrazes),actualDistinctRootOwners=len(rgplant),actualOriginal100RootOwners=sum(i<100 for i in rgplant),actualG1RootOwners=sum(i in g1 for i in rgplant),actualDistinctMiteRecipients=len(rgmite),actualOriginal100MiteRecipients=sum(i in range(100,200)for i in rgmite),actualPaid=dict(rgpay),actualLaterPaidRootOwnerSeedsAssociationOnly=sum(rg_after.values()),firstActionTick=min(first_rg.values(),default=None))
# One true grouped meal: four ordinary actual bite receipts and the
# subsequent exact newly-paid structural shell mineral transfer.
groups=q.get('actualCompletePaidGrainMineralMeals',[]);assert not groups;meal_by_seed={r[0]:r for r in q['actualAllActualQuarterMealReceipts']};assert len(meal_by_seed)==len(q['actualAllActualQuarterMealReceipts'])
group_seeds=set();group_mites=set();group_first={};group_backups=set();group_energy=group_water=0
for v in groups:
 t,m,i,j=v['tick'],v['mite'],v['miteSite'],v['targetCell'];x,y=divmod(i,450);jx,jy=divmod(j,450)
 assert abs(x-jx)+abs(y-jy)==1 and v['targetCoarse']['species']in('Empty','Steam','Cloud','Gas')
 a,b,c=v['before'],v['afterFourOrdinaryGrainMeals'],v['after'];aw=a['rb']%16;an=a['rb']//16
 assert a['species']==b['species']==c['species']=='Mite' and aw>0 and an==0 and a['ra']<72<=b['ra']==c['ra'] and c['rb']==b['rb']+16 and b['rb']//16==0
 assert a['clock']==b['clock']==c['clock'] and 3<=v['miteTemperature']<=42
 stamp=v['miteStamp'];jitter=(((stamp*0x97f4a7c1)&0xffffffff)>>16)%16;age=(t//1200+1-stamp)%65535
 assert R[m]['species']=='Mite'and R[m]['birth']<=t<=(R[m]['finish']or[END])[0]and stamp==R[m]['birth']//1200+1 and 2<=age<32+jitter
 previous=a;total_energy=total_water=0;unique=set();assert len(v['grains'])==4
 for r in v['grains']:
  s,pa=r['id'],r['parent'];sx,sy=r['slot'];assert sx//2==jx and sy//2==jy and s not in group_seeds and tuple(r['slot'])not in unique
  unique.add(tuple(r['slot']));group_seeds.add(s)
  assert packets[s]==(pa,r['grain'])and R[s]['species']=='Seed'and R[s]['parent']==pa and R[s]['birth']<t and R[s]['finish']==[t,'Eaten']
  g=meal_by_seed[s];assert g[1:3]==[t,i]and g[3]==previous;dw,ed=g[5],min(g[6],7)
  assert g[4]['ra']==previous['ra']+ed and (g[4]['rb']&15)==(previous['rb']&15)+dw and g[4]['rb']>>4==0
  assert r['olderHusk'][0]==r['remainingHusk'][0]and r['olderHusk'][1]+r['grain'][1]-dw==r['remainingHusk'][1]and r['actualNewQuarterIngested']==1
  previous=g[4];total_energy+=ed;total_water+=dw
 assert previous==b and total_energy==b['ra']-a['ra'] and total_water==b['rb']%16-aw
 bs=v['backupSeed'];bx,by=v['backupSlot'];assert bs not in {r['id']for r in v['grains']}and abs(x-bx//2)+abs(y-by//2)==1 and(bx//2,by//2)!=(jx,jy)
 assert v['backupCoarse']['species']in('Empty','Steam','Cloud','Gas')and packets[bs]==(v['backupParent'],v['backupGrain']) and R[bs]['birth']<t<=(R[bs]['finish']or[END])[0]
 assert v['bankStockBefore'][0]-v['bankStockAfter'][0]==total_water and v['bankStockBefore'][1]-v['bankStockAfter'][1]==4 and v['actualWholeMineralPaid']==1
 group_backups.add(bs);group_mites.add(m);group_first.setdefault(m,t);group_energy+=total_energy;group_water+=total_water
initial_group=group_mites&set(range(100,200))
group_children=collections.Counter(r['parent']for r in R if r['species']=='Mite'and r['parent']in initial_group and group_first[r['parent']]<=r['birth']<=MDL)
groupproof=dict(actualGroupedMealActions=len(groups),actualFourStructuralQuarterGrainsIngested=len(group_seeds),actualRealMiteN=len(groups),actualPaidGrainEnergy=group_energy,actualPaidGrainWater=group_water,actualOriginalF0DirectGrainsIngested=sum(i in seeds for i in group_seeds),actualDistinctOtherBackupGrainsAliveAtAction=len(group_backups),actualDistinctMites=len(group_mites),actualOriginal100MiteRecipients=len(initial_group),actualLaterInitialMiteChildrenAssociationOnly=sum(group_children.values()),firstActionTick=min(group_first.values(),default=None))
# Real selected coarse Plant is unbitten at action; an already
# orthogonally adjacent crowded real fine seed pays the ordinary one
# grain E/W meal. At least one other true same-cell grain remains.
alternatives=json.loads((p/'actual-needed-crowded-fine-instead-plant.json').read_text());spent=set();kept=set();mites=set();plants=set();first_m={};first_p={};cost=collections.Counter();mature_rows=0;ready_rows=0
for v in alternatives:
 tick,m,pl,seed,pa,i,j,k=v['tick'],v['mite'],v['producer'],v['seed'],v['seedParent'],v['miteSite'],v['producerSite'],v['fineCell']
 x,y=divmod(i,450);jx,jy=divmod(j,450);kx,ky=divmod(k,450);sx,sy=v['slot']
 assert all(0<=q0<202500 for q0 in(i,j,k))and max(abs(x-jx),abs(y-jy))==1 and abs(x-kx)+abs(y-ky)==1 and (sx//2,sy//2)==(kx,ky)
 a,b,c,d=v['miteBefore'],v['miteAfter'],v['producerBefore'],v['producerAfter'];dw,de=v['waterPaid'],v['energyPaid']
 aw,an=a['rb']%16,a['rb']//16;assert a['species']==b['species']=='Mite'and an>0 and 0<a['ra']<=79 and 3<=v['miteTemperature']<=42
 assert a['ra']<72 and de>0 or aw==0 and dw>0
 assert c==d and c['species']=='Plant'and v['fineCoarseBefore']['species']in('Empty','Steam','Cloud','Gas')and v['rngBefore']==v['rngAfter']
 assert (b['ra'],b['rb'],b['clock'])==(min(100,a['ra']+de),a['rb']+dw,a['clock'])and v['storedMineralPaid']==0
 assert seed not in spent and packets[seed]==(pa,v['grain']) and R[seed]['species']=='Seed'and R[seed]['parent']==pa and R[seed]['birth']<=tick and R[seed]['finish']==[tick,'Eaten']
 spent.add(seed);assert de==min(v['grain'][2],7) and dw==min(v['grain'][1],6-aw)
 meal=meal_by_seed[seed];assert meal[1:3]==[tick,i]and meal[3]==a and meal[4]==b and meal[5]==dw
 count=v['densityBefore'];assert 2<=count<=4 and v['densityAfter']==count-1 and len(v['remainingGenuineGrains'])==count-1
 slots={tuple(v['slot'])};ids={seed}
 for r in v['remainingGenuineGrains']:
  sid=r['seed'];xx,yy=r['slot'];assert (xx//2,yy//2)==(kx,ky)and tuple(r['slot'])not in slots and sid not in ids
  slots.add(tuple(r['slot']));ids.add(sid);kept.add(sid);assert packets[sid]==(r['parent'],r['grain'])and R[sid]['birth']<=tick<=(R[sid]['finish']or[END])[0]
 assert v['bankStockBefore'][0]-v['bankStockAfter'][0]==dw and v['bankStockBefore'][1]==v['bankStockAfter'][1]
 assert R[m]['species']=='Mite'and R[m]['birth']<=tick<=(R[m]['finish']or[END])[0]and R[pl]['species']=='Plant'and R[pl]['birth']<=tick<=(R[pl]['finish']or[END])[0]
 st=v['miteStamp'];age=(tick//1200+1-st)%65535;jitter=(((st*0x97f4a7c1)&0xffffffff)>>16)%16
 assert st==R[m]['birth']//1200+1 and age<48+jitter and v['matureAtUpdate']==(2<=age<32+jitter)
 mites.add(m);plants.add(pl);first_m.setdefault(m,tick);first_p.setdefault(pl,tick);cost['energy']+=de;cost['water']+=dw
 mature_rows+=int(v['matureAtUpdate']);ready_rows+=int(b['ra']>=72 and b['rb']%16>0)
initial_m=mites&set(range(100,200));initial_p=plants&set(range(100))
last_m=collections.Counter(r['parent']for r in R if r['species']=='Mite' and r['parent']in initial_m and first_m[r['parent']]<=r['birth']<=MDL)
last_p=collections.Counter(r['parent']for r in R if r['species']=='Seed' and r['parent']in initial_p and first_p[r['parent']]<=r['birth']<=DL and not r['arrival'])
neededproof=dict(actualRealSelectedPlantSubstitutions=len(alternatives),actualRealSingleSeedsIngested=len(spent),actualOriginalF0SeedsIngested=len(spent&seeds),actualDistinctOtherSameCellGrainsPreservedAtAction=len(kept),actualDistinctMiteRecipients=len(mites),actualOriginal100MiteRecipients=len(initial_m),actualDistinctLivingPlantOwnersPreservedAtAction=len(plants),actualOriginal100PlantOwnersPreservedAtAction=len(initial_p),actualMatureRecipientMeals=mature_rows,actualAfterReadyEnergyWaterMineralRows=ready_rows,actualPaid=dict(cost),actualOriginalMiteLaterDirectBirthAssociationOnly=sum(last_m.values()),actualOriginalPlantLaterSeedAssociationOnly=sum(last_p.values()),firstActionTick=min(first_m.values(),default=None))
print(json.dumps(dict(scope='Actual native original100 plant and original100 mite lineage, pure ancestor-family stable population from real individual births/deaths with natural immigration separate. No publication or LIFE120.',scene=o['scene'],actualInitialExact200Payments=True,actualDirectF0GrassSeedsWithinNormalLimit=len(seeds),actualDirectF0GrassSeedsByMother=f0direct_by,actualDirectF0GrassNormalGoalReached=len(seeds)>=1000,actualOriginal100MiteDirectNormalByParent=mite_direct_by,actualOriginal100MiteDirectNormal=direct_mite_normal,actualOriginal100MiteDirectNormalGoalReached=direct_mite_normal>=1000,actualWholeFieldMitePeak=all_peak,actualWholeFieldPeakTick=all_tick,actualOriginalMiteFamilyLivePeak=pure_peak,actualOriginalMiteFamilyPeakTick=pure_tick,actualFirstOriginalFamilyLive1000=first_live,actualFirstOriginalFamilyDescendants1000=first_desc,actualFirstOriginalMiteDirectNormal1000=first_direct,actualOriginalMiteFamilyAtNormalLimit=state(MDL),actualOriginalMiteFamilyFinal=state(END),actualPaidQuarterPackets=payment["actualPaidQuarterPackets"],actualPaymentProof=payment,actualDiagonalSoilRootProof=proof,actualPaidYoungGrazeProof=youngproof,actualSupportedDensityRollProof=rollproof,actualExposedPaidHuskProof=shellproof,actualPaidDirectRootReserveGrazeProof=rgproof,actualGroupedCompleteGrainMineralProof=groupproof,actualNeededCrowdedFineInsteadPlantProof=neededproof,actualNoExpiry=False,actualWholeWaterAndQuarterMinerals=o['actualStock']),indent=2))
