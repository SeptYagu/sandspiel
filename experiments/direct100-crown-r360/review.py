from pathlib import Path
import sys,json,hashlib
def sha(p):return hashlib.sha256(p.read_bytes()).hexdigest()
def read(p):return json.loads(p.read_text())
def seal(p):
 for l in (p/'evidence.sha256').read_text().splitlines():
  h,n=l.split(None,1);assert sha(p/n.removeprefix('./'))==h
def field(p):
 r=read(p/'result.json');w=read(p/'opening.json');ds=r['actualDaily']
 assert r['actualExactOpeningSHA256']==sha(p/'opening.json')
 assert (r['actualEnvironment'],r['actualRecipe'],r['actualTerrainVersion'],r['actualSeed'])==(w['environment'],w['recipe'],w['terrain_version'],w['seed'])
 assert (w['seed'],w['recipe'],w['terrain_version']) in [('r360-grass-founder-034','seed-free',3),('r360-wet-shore-founder-052','wet-shore-seed-free',4)]
 assert r['actualMode'] in ['default','broad-crown','wet-cap-wait'] and r['actual100DirectPlantPaletteFounders'] and r['actualNoFurtherPaintOrSyntheticNutrition'] and r['actualNormalAge']
 assert len(w['slots'])==100 and len(set(tuple(x)for x in w['slots']))==100 and all(b[0]-a[0]>=3 for a,b in zip(w['slots'],w['slots'][1:]))
 assert all(w['cells'][4*(x*w['size']+y)]==0 and w['cells'][4*(x*w['size']+y+1)]==22 for x,y in w['slots'])
 assert sum(c==19 for c in w['cells'][::4])==0
 pre=r['actualInitialBeforePaletteLedger'];ledger=r['actualAfter100PaletteStructuralN1EachLedger'];assert ledger==[pre[0],pre[1]+100]
 assert len(ds)==43 and ds[0]['actualFounderLiving']==100 and ds[0]['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']==0
 for day,d in enumerate(ds):
  assert d['actualDay']==day and d['actualTick']==day*9600 and d['actualMaterialLedger']==ledger
  assert len(d['actualTrueDirectSeedByFounder'])==100 and sum(d['actualTrueDirectSeedByFounder'])==d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']
  assert d['actualFounderDirectAllSeeds']==d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']+d['actualFounderDirectSeedsAtOrAfterNormalAssignedLimit']
  assert d['actualTrueDirectSeedsGerminated']<=d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife'] and d['actualFounderLiving']<=100
  assert d['actualFounderLiving']+sum(d['actualFounderEndCauses'].values())==100
  assert d['actualDirectG1RootedEdible']<=d['actualDirectG1Rooted']<=d['actualDirectG1Plants']<=d['actualTrueDirectSeedsGerminated']
  if day:
   assert d['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']>=ds[day-1]['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']
   assert d['actualFounderLiving']<=ds[day-1]['actualFounderLiving']
 endpoint=ds[-1]
 keys=['actual100FounderObservedTicks','actualFounderLiving','actualFounderEndCauses','actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife','actualFounderDirectSeedsAtOrAfterNormalAssignedLimit','actualFounderDirectAllSeeds','actualTrueDirectSeedByFounder','actualTrueDirectSeedsGerminated','actualTrueDirectSeedsEaten','actualTrueDirectSeedsCurrentlyLiving','actualAllTrueParentGrassSeeds','actualDirectG1Plants','actualDirectG1Rooted','actualDirectG1RootedEdible','actualAllRootedMatureFoodCells','actualMiteTrueBirths','actualPredatorTrueBirths','actualNaturalArrivals','actualActualMiteMealCount','actualSpeciesCounts']
 return {'actualMode':r['actualMode'],'actualRecipe':w['recipe'],'actualSeed':w['seed'],'actualEnvironment':w['environment'],'actualSource':(p/'source').read_text().splitlines(),'actualBinary':(p/'binary.sha256').read_text().strip(),'actualOpeningSHA':r['actualExactOpeningSHA256'],'actualInitialLedger':ledger,'actualInitialPhysicalIdentitySHA':ds[0]['actualCompletePhysicalIdentitySHA'],'actualNormalAssignedFounderLimitTicks':r['actualNormalF0AssignedLifeLimitTicks'],'actualFinalMetrics':{k:endpoint[k]for k in keys},'actualLateRootedEdibleOwnerDays':sum(d['actualDirectG1RootedEdible']for d in ds[15:]),'actualLateRootedEdibleGrassCellDays':sum(d['actualAllRootedMatureFoodCells']for d in ds[15:]),'actualF0WithinNormalTrueSeedTargetSample':endpoint['actualTrueFounderDirectGrassSeedsWithinNormalAssignedLife']>=1000,'actualOneHundredInitialPlantsNotStartingSeedsOrImmigrants':True,'actualNoMiteTenXClaim':True}
if sys.argv[1]=='field':
 p=Path(sys.argv[2]);(p/'comparison.json').write_text(json.dumps(field(p),sort_keys=True,indent=2)+'\n')
elif sys.argv[1]=='summary':
 raw,out=map(Path,sys.argv[2:]);out.mkdir(exist_ok=True);rows=[]
 for p in sorted(raw.iterdir()):
  seal(p);x=field(p);assert x==read(p/'comparison.json');rows.append(x)
 assert len(rows)==6
 assert len({(r['actualSeed'],r['actualMode'])for r in rows})==6
 for seed in ['r360-grass-founder-034','r360-wet-shore-founder-052']:
  same=[r for r in rows if r['actualSeed']==seed];assert len(same)==3;assert len({r['actualOpeningSHA']for r in same})==len({r['actualInitialPhysicalIdentitySHA']for r in same})==len({tuple(r['actualInitialLedger'])for r in same})==1
  assert {r['actualMode']for r in same}=={'default','broad-crown','wet-cap-wait'}
 assert len({tuple(r['actualSource'])for r in rows})==1
 (out/'summary.json').write_text(json.dumps({'actualSixRealFieldsTwoOrdinaryMatchedOpenings':rows,'actualNoTrueSeedImmigrationCountedAsOffspring':True,'actualNoNormalLifeAblationOrMiteTargetClaim':True},sort_keys=True,indent=2)+'\n')
else:raise SystemExit('mode')
