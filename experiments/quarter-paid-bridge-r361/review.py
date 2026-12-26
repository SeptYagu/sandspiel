from pathlib import Path
import sys,json,hashlib
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_bytes())
def seal(p):
 for l in(p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha(p/n.removeprefix('./'))==h
def validate(r):
 f=r['actualQuarterBridgeFinalEvidence'];packets=f['actualAllPacketFundingRows'];ends=f['actualAllQuarterFinishRows'];roots=f['actualAllRootedChildReceipts'];meals=f['actualAllActualQuarterMealReceipts'];live=f['actualFinalIndependentPhysicalOwnerSlots'];words=f['actualFinalPhysicalCheckpointWords']
 mode=r['actualMode'];floor=2 if mode=='wet2-paid'else 1
 ids={};fromf0=0
 for tick,cell,parent,children,w,e,res_w,unused,head_w,head_n,head_e in packets:
  assert len(children)==len(w)==len(e)==4 and len(set(children))==4 and children==list(range(children[0],children[0]+4))
  assert 0<=parent<children[0] and 0<=cell<450*450 and head_n==0 and head_w>=floor and sum(w)+res_w==head_w and sum(e)+unused==head_e
  assert all(v in [0,1]for v in w) and all(v>=12 for v in e)
  if head_w==1:assert mode=='wet1-paid' and head_e>=48 and unused==0
  else:assert head_w>=2 and head_e>=76 and e==[19]*4
  for child in children:
   assert child not in ids;ids[child]=(parent,tick)
   fromf0+=int(parent<100 and tick<r['actualNormalF0AssignedLifeLimitTicks'])
 terminals={};positions={}
 for id,parent,tick,cause,p,w in ends:
  assert id in ids and ids[id][0]==parent and ids[id][1]<=tick and id not in terminals
  assert 0<=p[0]<900 and 0<=p[1]<900 and w in [0,1]
  terminals[id]=(tick,cause)
 for p,id,parent in live:
  assert id in ids and ids[id][0]==parent and id not in terminals and id not in positions.values()
  assert 0<=p[0]<900 and 0<=p[1]<900 and tuple(p)not in positions
  positions[tuple(p)]=id
 assert len(terminals)+len(positions)==len(ids)
 assert len(words)%5==0
 physical=set();quarter=0;water=0;last=-1
 for index,meta,born,husk_q,husk_w in zip(*(iter(words),)*5):
  assert last<index<4*450*450;last=index
  if meta:
   assert meta>>16==1 and (meta>>8)&255 in [0,1] and 12<=meta&255<=100
   p=(index//900,index%900);physical.add(p);assert ids[positions[p]][1]==born
   quarter+=1;water+=(meta>>8)&255
  else:assert born==0 and (husk_q or husk_w)
  quarter+=husk_q;water+=husk_w
 assert physical==set(positions) and quarter%4==0
 rootids=set();mealids=set()
 for id,child,tick,land,bed,a,b in roots:
  assert terminals[id]==(tick,'Germinated') and id not in rootids and child>id and bed==land+1
  assert a['species']==b['species']=='Soil' and a['ra']==b['ra']+1 and a['rb']==b['rb']+1 and a['clock']==b['clock']
  rootids.add(id)
 for id,tick,cell,a,b,dw,donor_e in meals:
  assert terminals[id]==(tick,'Eaten') and id not in mealids and a['species']==b['species']=='Mite' and dw in [0,1] and donor_e>=12
  assert (b['rb']&15)-(a['rb']&15)==dw and b['rb']>>4==a['rb']>>4 and b['ra']==min(100,a['ra']+7)
  mealids.add(id)
 assert rootids=={i for i,(t,c)in terminals.items()if c=='Germinated'} and mealids=={i for i,(t,c)in terminals.items()if c=='Eaten'}
 d=r['actualDaily'][-1];k=d['actualQuarterPhysicalReceipt']
 assert [len(packets),len(ids),len(positions),len(roots),len(meals),quarter,water]==[k['actualPaidPackets'],k['actualIndependentPhysicalGrainBirths'],k['actualLiveGrains'],k['actualGerminations'],k['actualMiteQuarterMeals'],k['actualQuarterMineralInLayer'],k['actualWaterInLayer']]
 assert fromf0<=d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']
 return {'actualPackets':len(packets),'actualIndependentlyPaidPhysicalSeeds':len(ids),'actualTrueF0QuarterSeedsWithinNormalLife':fromf0,'actualQuarterGerminated':len(roots),'actualTrueQuarterMiteMeals':len(meals),'actualQuarterMineralReturned':k['actualQuarterMineralReturned'],'actualQuarterLiving':len(positions),'actualQuarterPhysicalIdentityReceiptComplete':True}
def field(p,baseline):
 r=read(p/'result.json');o=read(p/'opening.json');q=read(baseline/'comparison.json');old=read(baseline/'result.json');ds=r['actualDaily'];od=old['actualDaily']
 assert r['actualMode'] in ('wet2-paid','wet1-paid') and q['actualMode']=='default'
 assert r['actualExactOpeningSHA256']==q['actualOpeningSHA']==sha(p/'opening.json')==sha(baseline/'opening.json')
 assert r['actualSeed']==q['actualSeed']==o['seed'] and r['actual100DirectPlantPaletteFounders'] and r['actualNormalAge'] and r['actualNoFurtherPaintOrSyntheticNutrition'] and r['actualSeparateQuarterCollisionNotPublic']
 assert r['actualInitialBeforePaletteLedger']==old['actualInitialBeforePaletteLedger'] and r['actualAfter100PaletteStructuralN1EachLedger']==q['actualInitialLedger']
 whole=q['actualInitialLedger'];combined=[whole[0],4*whole[1]]
 assert r['actualInitialCombinedWaterQuarterMinerals']==combined and r['actualNormalF0AssignedLifeLimitTicks']==q['actualNormalAssignedFounderLimitTicks']
 assert len(ds)==len(od)==43 and ds[0]['actualCoarseAndIdentitySHA']==q['actualInitialPhysicalIdentitySHA'] and ds[0]['actualFounderLiving']==100
 for day,d in enumerate(ds):
  assert d['actualDay']==day and d['actualTick']==day*9600 and d['actualCombinedWaterQuarterMinerals']==combined
  coarse=d['actualCoarseMaterialLedger'];k=d['actualQuarterPhysicalReceipt']
  assert [coarse[0]+k['actualWaterInLayer'],4*coarse[1]+k['actualQuarterMineralInLayer']]==combined
  assert k['actualIndependentPhysicalGrainBirths']==k['actualPaidPackets']*4
  assert 0<=k['actualLiveGrains']+k['actualGerminations']+k['actualMiteQuarterMeals']<=k['actualIndependentPhysicalGrainBirths']
  assert len(d['actualTrueDirectSeedByFounder'])==100 and sum(d['actualTrueDirectSeedByFounder'])==d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']
  assert d['actualFounderDirectAllSeeds']==d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']+d['actualFounderDirectSeedsAtOrAfterNormalAssignedLimit']
  assert d['actualFounderLiving']+sum(d['actualFounderEndCauses'].values())==100
  assert d['actualDirectG1RootedEdible']<=d['actualDirectG1Rooted']<=d['actualDirectG1Plants']<=d['actualTrueDirectSeedsGerminated']
  if day:
   prev=ds[day-1]['actualQuarterPhysicalReceipt'];assert all(k[x]>=prev[x]for x in ['actualPaidPackets','actualIndependentPhysicalGrainBirths','actualGrainMoves','actualGerminations','actualMiteQuarterMeals','actualQuarterMineralReturned','actualWaterReturned'])
  if k['actualPaidPackets']==0:
   assert d['actualCoarseAndIdentitySHA']==od[day]['actualCompletePhysicalIdentitySHA']
   assert d['actualCoarseMaterialLedger']==od[day]['actualMaterialLedger']
   for key in set(d)&set(od[day]):assert d[key]==od[day][key],key
 evidence=validate(r);v=ds[-1]
 metrics={k:[q['actualFinalMetrics'][k],v[k]]for k in q['actualFinalMetrics'] if k in v}
 metrics['actualLateRootedEdibleGrassCellDays']=[q['actualLateRootedEdibleGrassCellDays'],sum(d['actualAllRootedMatureFoodCells']for d in ds[15:])]
 metrics['actualLateRootedEdibleOwnerDays']=[q['actualLateRootedEdibleOwnerDays'],sum(d['actualDirectG1RootedEdible']for d in ds[15:])]
 return {'actualMode':r['actualMode'],'actualSeed':r['actualSeed'],'actualOpeningSHA':r['actualExactOpeningSHA256'],'actualSource':(p/'source').read_text().splitlines(),'actualBinary':(p/'binary.sha256').read_text().strip(),'actualOldDefaultSource':q['actualSource'],'actualTrueOpening100F0Identical':True,'actualCombinedWaterQuarterMineralLedger':combined,'actualPriorDefaultCandidateMetrics':metrics,'actualPaidQuarterEvidence':evidence,'actualWithinNormalDirectF0Target':v['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']>=1000,'actualNoDefaultOrPriorReplay':True}
if sys.argv[1]=='field':
 p,b=map(Path,sys.argv[2:]);seal(b);(p/'comparison.json').write_text(json.dumps(field(p,b),sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
 raw,baseline,out=map(Path,sys.argv[2:]);out.mkdir(exist_ok=True);rows=[]
 for p in sorted(raw.iterdir()):
  seal(p);r=read(p/'result.json');b=baseline/('r360-field-default-'+r['actualSeed']);seal(b);q=field(p,b);assert q==read(p/'comparison.json');rows.append(q)
 assert {(r['actualSeed'],r['actualMode'])for r in rows}=={(a,b)for a in ['r360-grass-founder-034','r360-wet-shore-founder-052']for b in ['wet2-paid','wet1-paid']}
 assert len({tuple(r['actualSource'])for r in rows})==1 and len({r['actualBinary']for r in rows})==1
 (out/'summary.json').write_text(json.dumps({'actualFourNewCandidateFields':rows,'actualOriginalR360DefaultRawNotRerun':True,'actualIndependentQuarterPhysicsResearchNotPublic':True},sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
