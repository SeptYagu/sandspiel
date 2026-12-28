"""Exact alternating seed/plant descent from the original 100 F0, plus fixed sufficient-duration G1 cohorts. Not total unrelated grass."""
from pathlib import Path
import json,sys,collections
E=404399;day=9600;B=1199
def one(p):
 R=json.loads((Path(p)/'actual-terminal-trial.json').read_text())['records'];direct=collections.defaultdict(list);gen={};f0={}
 for i,x in enumerate(R):
  if i<100:assert x['species']=='Plant'and x['parent']is None and not x['arrival']and x['birth']==B;gen[i]=0;f0[i]=i;continue
  j=x['parent']
  if j not in gen:continue
  if x['species']=='Seed'and R[j]['species']=='Plant':g=gen[j]
  elif x['species']=='Plant'and R[j]['species']=='Seed':g=gen[j]+1;assert R[j]['finish']==[x['birth'],'Germinated']
  else:continue
  assert j<i and not x['arrival'] and R[j]['birth']<=x['birth']<=(R[j]['finish']or[E])[0]
  direct[j].append(i);gen[i]=g;f0[i]=f0[j]
 out={}
 for g in range(max(gen.values())+1):
  plants=[i for i,z in gen.items()if z==g and R[i]['species']=='Plant'];seeds=[i for i,z in gen.items()if z==g and R[i]['species']=='Seed'];total=len(plants)
  assert set(seeds)=={j for i in plants for j in direct[i]if R[j]['species']=='Seed'};germ=[j for i in seeds for j in direct[i]if R[j]['species']=='Plant']
  assert len(germ)==sum((R[i]['finish']or[0,None])[1]=='Germinated'for i in seeds)
  out[str(g)]=dict(realPlants=total,plantsWithAnyTrueDirectSeeds=sum(bool(direct[i])for i in plants),trueSeedsProduced=len(seeds),theseSeedsActuallyGerminated=len(germ),founderFamiliesRetained=len({f0[i]for i in plants}),founderFamiliesWithGerminatedOffspring=len({f0[i]for i in germ}),stillLivingD42=sum(not R[i]['finish']for i in plants),fates=dict(collections.Counter((R[i]['finish']or[0,'living'])[1]for i in plants)))
 g1=[i for i in gen if gen[i]==1 and R[i]['species']=='Plant'];fixed={}
 for d in (1,3,7,14,21):
  h=d*day;q=[i for i in g1 if R[i]['birth']<=E-h];life=[i for i in q if (R[i]['finish']or[E])[0]>=R[i]['birth']+h]
  kids=[j for i in q for j in direct[i] if R[j]['species']=='Seed'and R[j]['birth']<=R[i]['birth']+h]
  fixed[str(d)]=dict(allG1BornWithEnoughHorizon=len(q),actuallySurvivedToAge=len(life),actuallyDiedEarlier=len(q)-len(life),trueSeedBirthsFromTheseG1WithinAgeWindow=len(kids),distinctG1WithSeedWithinAgeWindow=len({R[j]['parent']for j in kids}),lateBornExcluded=len(g1)-len(q))
 return dict(byActualPlantGeneration=out,allG1WithinFixedAgeWindows=fixed,allTrackedFounderFamilyTrueSeeds=sum(R[i]['species']=='Seed'for i in gen))
print(json.dumps({'prior':one(sys.argv[1]),'new':one(sys.argv[2]),'scope':'Only 100 true D0 founder families and alternating genuine seed→germinated Plant→new Seed. Lifetime counts at fixed age exclude later births without sufficient common observation time; no causal allocation of extra children to an individual bite.'},indent=2))
