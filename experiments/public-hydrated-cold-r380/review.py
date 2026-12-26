from pathlib import Path
import sys,json,hashlib,collections
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_bytes())
def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha(p/n.removeprefix('./'))==h
def runs(values,first):
 out=[]
 for i in range(first,len(values)):
  if values[i]==0:
   if out and out[-1][-1]==i-1:out[-1][-1]=i
   else:out.append([i,i])
 return out
def field(p):
 r=read(p/'result.json');ds=r['actualDaily'];mode=r['actualMode'];source=(p/'source').read_text().splitlines();assert len(source)==4 and source[3]==mode
 assert mode in ('old','cold-rest') and r['actualProductionCoarseQuarterDisabled'] and r['actualNoExternalExtraFeatures'] and r['actualNormalAge'] and r['actualNoFurtherPaintOrSyntheticNutrition'] and r['actual100DirectPlantPaletteFounders']
 assert r['actualExactOpeningSHA256']==sha(p/'opening.json') and r['actualNormalF0AssignedLifeLimitTicks']==331200
 w=read(p/'opening.json');sel=w['selectionCandidates'];assert sel==r['actualFreshGeometrySelection']==read(p/'opening.json.eligible.json')
 assert len(sel)==r['actualSelectedCandidateIndex']+1 and sel[-1]['seed']==r['actualSeed'] and sel[-1]['eligibleSpacing3']>=100 and all(x['eligibleSpacing3']<100 for x in sel[:-1])
 ledger=r['actualAfter100PaletteStructuralN1EachLedger'];before=r['actualInitialBeforePaletteLedger'];assert ledger==[before[0],before[1]+100]
 assert len(ds)==43 and ds[0]['actualFounderLiving']==100 and ds[0]['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']==0
 for d,day in zip(ds,range(43)):
  assert d['actualDay']==day and d['actualTick']==day*9600 and d['actualCoarseMaterialLedger']==ledger
  assert len(d['actualTrueDirectSeedByFounder'])==100 and sum(d['actualTrueDirectSeedByFounder'])==d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']
  assert d['actualFounderLiving']+sum(d['actualFounderEndCauses'].values())==100
  assert d['actualDirectG1RootedEdible']<=d['actualDirectG1Rooted']<=d['actualDirectG1Plants']<=d['actualTrueDirectSeedsGerminated']
  c=d['actualContinuityResourceObservation'];assert sum(c['actualRootedEdibleGrassCellsByOrigin'])==d['actualAllRootedMatureFoodCells']
  assert c['actualDirectG1LivingOwners']>=d['actualDirectG1Rooted']
  assert len({q[0]for q in c['actualDirectG1RootedOwnerCellRows']})==len(c['actualDirectG1RootedOwnerCellRows'])==d['actualDirectG1Rooted']
  for _,row in c['actualDirectG1RootedOwnerCellRows']:
   assert len(row)==14 and sum(row[1:4])==row[0] and all(0<=row[k]<=row[0]for k in (4,5,6,10)) and row[6]<=min(row[4],row[5]) and row[12]<=row[11] and row[13]<=row[11]
 final=ds[-1];children=r['actualFinalTrueDirectG1BirthAndLifetimeRows'];assert len(children)==final['actualDirectG1Plants'] and len({v['owner']for v in children})==len(children)
 for v in children:
  assert 0<=v['actualInitialFounder']<100 and v['actualInitialFounder']<v['actualSeed']<v['owner'] and v['finalLiving']==bool(v['parts'][0])
  if v['finish'] is not None:assert v['finish'][0]>=v['birth'] and not v['finalLiving']
 food=[d['actualAllRootedMatureFoodCells']for d in ds];g1=[d['actualDirectG1RootedEdible']for d in ds]
 last=max(d['actualDay']for d in ds if d['actualFounderLiving']>0)
 k=['actual100FounderObservedTicks','actualFounderLiving','actualFounderEndCauses','actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife','actualTrueDirectSeedsGerminated','actualTrueDirectSeedsEaten','actualDirectG1Plants','actualDirectG1Rooted','actualDirectG1RootedEdible','actualAllRootedMatureFoodCells','actualMiteTrueBirths','actualPredatorTrueBirths','actualAllTrueParentGrassSeeds','actualActualMiteMealCount','actualNaturalArrivals']
 metrics={s:final[s]for s in k};metrics['actualLateRootedEdibleGrassCellDays']=sum(food[15:]);metrics['actualD30To42MinimumFoodCells']=min(food[30:])
 c={'actualTotalFoodZeroDailySamples':runs(food,15),'actualAfterF0DirectG1ZeroDailySamples':runs(g1,last+1),'actualLastF0LivingDailySample':last,'actualDay30To42Continuity':[d['actualContinuityResourceObservation']|{'day':d['actualDay'],'F0':d['actualFounderLiving'],'totalFood':d['actualAllRootedMatureFoodCells'],'directG1Edible':d['actualDirectG1RootedEdible']}for d in ds[30:]],'dailySampleNotContinuousOrActualFoodConsumed':True}
 return {'actualMode':mode,'actualSeed':r['actualSeed'],'actualOpeningSHA':r['actualExactOpeningSHA256'],'actualInitialPhysicalIdentitySHA':ds[0]['actualCoarseAndIdentitySHA'],'actualInitialLedger':ledger,'actualSource':(p/'source').read_text().splitlines(),'actualBinary':(p/'binary.sha256').read_text().strip(),'metrics':metrics,'actualContinuity':c,'actualTrueDirectG1TerminalRows':children,'actualRealCoarseNoQuarter':True}
if sys.argv[1]=='field':
 p=Path(sys.argv[2]);(p/'comparison.json').write_text(json.dumps(field(p),sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
 raw,out=map(Path,sys.argv[2:4]);out.mkdir(exist_ok=True);rows=[]
 for p in sorted(raw.iterdir()):
  seal(p);q=field(p);assert q==read(p/'comparison.json');rows.append(q)
 assert len(rows)==4 and len({(r['actualSeed'],r['actualMode'])for r in rows})==4
 pairs=[]
 for seed in sorted({r['actualSeed']for r in rows}):
  a=next(r for r in rows if r['actualSeed']==seed and r['actualMode']=='old');b=next(r for r in rows if r['actualSeed']==seed and r['actualMode']=='cold-rest')
  assert a['actualOpeningSHA']==b['actualOpeningSHA'] and a['actualInitialPhysicalIdentitySHA']==b['actualInitialPhysicalIdentitySHA'] and a['actualInitialLedger']==b['actualInitialLedger'] and a['actualSource'][1]!=b['actualSource'][1]
  pairs.append({'seed':seed,'actualSameNormalCoarseOpening':True,'actualMetricsOldNew':{k:[a['metrics'][k],b['metrics'][k]]for k in a['metrics']},'actualContinuityOldNew':[a['actualContinuity'],b['actualContinuity']]})
 (out/'summary.json').write_text(json.dumps({'actualFourNormalCoarseFields':rows,'actualTwoPairs':pairs,'actualQuarterExperimentsNotReplayed':True,'actualSameOpeningOnlyColdReservePolicyChanged':True,'noPublicationOrProofOfAllMaps':True},sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
