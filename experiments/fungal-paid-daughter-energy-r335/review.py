"""Exact prior one-pocket versus new physically paid mature litter daughters."""
from pathlib import Path
import importlib.util,hashlib,json,os,sys
read=lambda p:json.loads(p.read_bytes());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
prior_source=['d96e06e20321fa9f61c73b772dc1d0294734b613','e614268410156524599eac1d78f204b9e817d289','1ee5e966ff4c34e70884cc944ecb43ce88589757']
prior_bin='66dca2fc64568de286a10d3c5012396dea3d350e9fa76fe587236f5adc75c7ff'
p=Path(__file__).resolve().parent.parent/'whole-seed-pocket-r316'/'review.py'
spec=importlib.util.spec_from_file_location('prior_ordinary',p);old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
def metric(v):
 d=old.metric(v);days=v['days'];d.update(actualFungusBirths=days[-1]['fungusBirths'], actualFungusPeak=max(x['fungi']for x in days),actualFungusCellDays=sum(x['fungi']for x in days),actualFungusMeals=days[-1]['typedMeals'][2],actualLateFungusMeals=days[-1]['typedMeals'][2]-days[42]['typedMeals'][2],actualLateFungusCellDays=sum(x['fungi']for x in days[43:]));return d
def pair(A,B):
 a,b=read(A/'native.json'),read(B/'native.json');old.check_observer(a,False);old.check_observer(b,False)
 assert a['case']==b['case'] and a['arm']==b['arm'];assert not a['untreated'] and not b['untreated']
 assert (A/'opening.json').read_bytes()==(B/'opening.json').read_bytes()
 assert (A/'source').read_text().splitlines()==prior_source and (A/'binary.sha256').read_text().strip()==prior_bin
 assert (B/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*prior_source[1:]]
 for k in ('opening','budget','identicalBrushPlacementSHA'):assert a[k]==b[k]
 assert [x[:2]for x in a['initialSeeds']]==[x[:2]for x in b['initialSeeds']] and a['days'][0]==b['days'][0]
 rows=b['r321ActualFungalLitterReceipts'];ids=set();last=-1
 for x in rows:
  t=x['actualTick'];assert t>=last and b['days'][0]['tick']<=t<=b['days'][-1]['tick'];last=t
  i,j=x['actualParentPosition'],x['actualLitterPosition'];assert max(abs(i//450-j//450),abs(i%450-j%450))<=1 and i!=j
  p,c=x['actualLitterBefore'],x['actualChildCell'];assert p['species']=='Organic' and c['species']=='Fungus'
  before=x['actualParentEnergyBeforePaidColonization'];after=x['actualParentEnergyAfterPaidColonization'];cost=x['actualEnergyDebit'];w=x['actualParentWaterBefore'];nw=x['actualParentWaterAfter'];cw=p['ra']&15;cn=p['ra']>>4
  assert cn>=1 and before-after==cost and after+c['ra']==before+10 and nw+(c['rb']&15)==w+cw and (c['rb']>>4)+1==cn and w-nw==(cw==0)
  if x['actualIndependentDaughter']:
   extra=x['actualExtraPaidDaughterEnergy'];assert extra in (0,8) and (extra==8)==(before>=63 and nw>0)
   assert x['actualParentMature'] and x['actualParentStage']==1 and before>=55 and after>=35 and cost==20+extra and c['ra']==30+extra
   assert x['actualParent']!=x['actualChild'] and x['actualChild'] not in ids and x['actualNewLifeIdentity'] and x['actualChildBirthStamp']>0
   ids.add(x['actualChild'])
  else:
   assert cost==10 and c['ra']==20 and x['actualExtraPaidDaughterEnergy']==0 and x['actualParent']==x['actualChild'] and not x['actualNewLifeIdentity'] and x['actualChildBirthStamp']==x['actualParentBirthStamp']
 first=next((r['actualTick']for r in rows if r['actualIndependentDaughter']),None)
 # Any actual first extra transfer must be the first physically changed
 # event. No generation or terrain selector is used.
 extra_rows=[r for r in rows if r['actualExtraPaidDaughterEnergy']==8]
 first_effect=extra_rows[0]['actualTick'] if extra_rows else None
 prefix=sum(x['tick']<(first_effect if first_effect is not None else b['days'][-1]['tick']+1)for x in a['days']);assert a['days'][:prefix]==b['days'][:prefix]
 normalize=lambda r:{k:v for k,v in r.items()if k!='actualExtraPaidDaughterEnergy'}
 oldrows=a['r321ActualFungalLitterReceipts']
 if first_effect is None:
  assert oldrows==[normalize(r)for r in rows]
  assert a=={k:([normalize(r)for r in v]if k=='r321ActualFungalLitterReceipts'else v)for k,v in b.items()}
 else:
  n=next(i for i,r in enumerate(rows)if r['actualExtraPaidDaughterEnergy']==8);assert oldrows[:n]==[normalize(r)for r in rows[:n]]
  oldr=oldrows[n];newr=rows[n];keys=('actualTick','actualParent','actualChild','actualIndependentDaughter','actualParentPosition','actualLitterPosition','actualLitterBefore','actualParentEnergyBeforePaidColonization','actualParentWaterBefore','actualParentWaterAfter','actualParentStoredMineralUnchanged','actualParentBirthStamp','actualChildBirthStamp')
  assert all(oldr[k]==newr[k]for k in keys)
  assert oldr['actualEnergyDebit']==20 and newr['actualEnergyDebit']==28 and oldr['actualParentEnergyAfterPaidColonization']==newr['actualParentEnergyAfterPaidColonization']+8
  assert {k:v for k,v in oldr['actualChildCell'].items()if k!='ra'}=={k:v for k,v in newr['actualChildCell'].items()if k!='ra'} and oldr['actualChildCell']['ra']==30 and newr['actualChildCell']['ra']==38
 ledger={'actualPaidExtraEnergyTotal':8*len(extra_rows),'actualDistinctRecipients':len({r['actualChild']for r in extra_rows}),'actualDistinctDonors':len({r['actualParent']for r in extra_rows}),'actualFirstPaidExtraEnergyTick':first_effect}
 assert ledger['actualDistinctRecipients']==len(extra_rows)
 A1,B1=metric(a),metric(b);assert B1['actualFungusBirths']>=len(ids)
 # Additional passive observations were made only in this new candidate,
 # not fabricated for the exact old raw fields. Actual natural-root depth
 # is distinct from a stated 100-F0 user target for other species.
 R=b['r321ActualFungalLineages'];M=b['r321ActualFungalMeals'];T=b['r321ActualFungalTissueDaily']
 records={x['actualFungus']:x for x in R};assert len(records)==len(R)
 horizon=b['days'][-1]['tick'];day=b['days'][1]['tick']-b['days'][0]['tick']
 generations={}
 for i,x in records.items():
  assert b['days'][0]['tick']<=x['actualBirth']<=horizon;g=x['actualDepth'];k=i;depth=0
  while records[k]['actualParent'] is not None:
   q=records[k]['actualParent'];assert q<k and q in records
   parent=records[q];child=records[k];assert parent['actualBirth']<=child['actualBirth'] and (parent['actualFinish'] is None or child['actualBirth']<=parent['actualFinish'][0]);k=q;depth+=1
  assert (k,depth,records[k]['actualArrival'])==(x['actualAncestor'],g,x['actualAncestorArrival'])
  if x['actualArrival']:assert x['actualParent'] is None
  z=generations.setdefault(('natural' if x['actualAncestorArrival'] else 'resident')+':'+str(g),{'records':0,'actualIndependentBirths':0,'actualNaturalArrivals':0,'aliveAtEnd':0,'actualObservedLifeTicks':0,'actualPaidLitterDaughters':0})
  z['records']+=1;z['actualIndependentBirths']+=x['actualParent'] is not None;z['actualNaturalArrivals']+=x['actualArrival'];z['actualPaidLitterDaughters']+=i in ids
  f=x['actualFinish'];z['aliveAtEnd']+=f is None;end=horizon if f is None else f[0];assert end>=x['actualBirth'];z['actualObservedLifeTicks']+=end-x['actualBirth']
  assert (x['actualRemainingParts'][0]>0)==(f is None)
 assert sum(v['actualIndependentBirths']for v in generations.values())==B1['actualFungusBirths']
 assert sum(v['actualNaturalArrivals']for v in generations.values())==b['days'][-1]['arrivalsNotBirths'][3]-b['days'][0]['arrivalsNotBirths'][3]
 for r in rows:
  if r['actualIndependentDaughter']:assert records[r['actualChild']]['actualParent']==r['actualParent'] and records[r['actualChild']]['actualBirth']==r['actualTick']
 assert len(M)==B1['actualFungusMeals'];food_generation={};consumer_generation={};actual_n=structural_only=actual_w=actual_e=0
 for m in M:
  donor=records[m['actualDonor']];origin=[donor['actualAncestor'],donor['actualDepth'],donor['actualAncestorArrival']]
  assert m['actualDonorLineage']==origin and donor['actualBirth']<=m['actualTick']<=horizon
  a0,a1,c,rem=(m[k]for k in ('actualEaterBefore','actualEaterAfter','actualFungusBefore','actualRemainingMatter'))
  assert a0['species']==a1['species']=='Mite' and c['species']=='Fungus' and rem['species']in ('Organic','Empty')
  w0,n0=a0['rb']&15,a0['rb']>>4;w1,n1=a1['rb']&15,a1['rb']>>4;cw,cn=c['rb']&15,c['rb']>>4
  lw,ln=(rem['ra']&15,rem['ra']>>4)if rem['species']=='Organic'else(0,0)
  assert m['actualGainW']==w1-w0 and m['actualGainN']==n1-n0 and m['actualGainE']==a1['ra']-a0['ra'] and m['actualDonorStoredN']==cn
  assert w1-w0+lw==cw and n1-n0+ln==cn+1
  if m['actualDonorWholeFinishAfterMeal'] is not None:assert m['actualDonorWholeFinishAfterMeal']==[m['actualTick'],'Eaten'] and m['actualDonorRemainingParts'][0]==0
  actual_n+=m['actualGainN'];actual_w+=m['actualGainW'];actual_e+=m['actualGainE'];structural_only+=m['actualGainN'] if cn==0 else 0
  for target,lin in ((food_generation,origin),(consumer_generation,m['actualEaterLineage'])):
   key=('natural' if lin[2] else 'resident')+':'+str(lin[1]);o=target.setdefault(key,{'meals':0,'realTransferredN':0});o['meals']+=1;o['realTransferredN']+=m['actualGainN']
 assert len(T)==57
 for j,(x,d)in enumerate(zip(T,b['days'])):assert (x['day'],x['tick'],x['actualFungusCells'])==(j,d['tick'],d['fungi']) and x['actualLivingStructuralFungusN']==x['actualFungusCells'] and x['actualFungusWholeIndividuals']<=x['actualFungusCells']
 extra={'actualNewTrueFungusNaturalOrResidentFounderGenerationRecords':generations,'actualNewFungusMealsByDonorGeneration':food_generation,'actualNewFungusMealsByMiteGeneration':consumer_generation,
 'actualNewFungusMealTransferredN':actual_n,'actualNewKnownStructuralOnlyNFromZeroStoredFungus':structural_only,'actualNewFungusMealTransferredW':actual_w,'actualNewFungusMealReceivedE':actual_e,
 'actualNewFungusStoredNCellDays':sum(v['actualLivingStoredFungusN']for v in T),'actualNewFungusStructuralNCellDays':sum(v['actualLivingStructuralFungusN']for v in T),
 'actualOldExtraReceiptDetailsUnknownNotInPriorRaw':False,'actualNewPassiveReceiptConservationAndIdentityChecked':True,"actualOldDirectPaidDaughterIds":[r['actualChild']for r in a['r321ActualFungalLitterReceipts']if r['actualIndependentDaughter']],
 "actualOldFungusMealTransferN":sum(m['actualGainN']for m in a['r321ActualFungalMeals']),"actualOldFungusMealTransferW":sum(m['actualGainW']for m in a['r321ActualFungalMeals']),
 "actualOldFungusMealTransferE":sum(m['actualGainE']for m in a['r321ActualFungalMeals']),"actualOldFungusMealKnownStructuralOnlyN":sum(m['actualGainN']for m in a['r321ActualFungalMeals']if m['actualDonorStoredN']==0),
 "actualOldPaidFungalDescendantMeals":sum(m['actualDonor']in {r['actualChild']for r in a['r321ActualFungalLitterReceipts']if r['actualIndependentDaughter']}for m in a['r321ActualFungalMeals']),
 "actualNewPaidFungalDescendantMeals":sum(m['actualDonor']in ids for m in M),"actualOldFungalDaughterDeaths":[[r['actualFinish'],r['actualEndpoint']]for r in a['r321ActualFungalLineages']if r['actualFungus']in {x['actualChild']for x in a['r321ActualFungalLitterReceipts']if x['actualIndependentDaughter']}],
 "actualNewFungalDaughterDeaths":[[r['actualFinish'],r['actualEndpoint']]for r in R if r['actualFungus']in ids],
 "actualOldFungalStoredNCellDays":sum(v['actualLivingStoredFungusN']for v in a['r321ActualFungalTissueDaily']),"actualOldFungalStructuralNCellDays":sum(v['actualLivingStructuralFungusN']for v in a['r321ActualFungalTissueDaily'])}
 return {'case':a['case'],'replicate':a['arm'],'actualOld':A1,'actualNew':B1,'actualSameLitterEvents':len(rows),'actualPaidNewIndependentDaughterIds':sorted(ids),'actualFirstPaidIndependentDaughterTick':first,'actualEqualPhysicalDaysBeforeFirst':prefix,'actualFirstPaidExtraEnergyTick':first_effect,'actualExtraPaidDaughterEnergyLedger':ledger,'actualTrueMaterialEnergyAndLineageReceipts':True,'actualNewAdditionalPassiveFungusEvidence':extra}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);old.seal(A);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,previous,out=map(Path,sys.argv[2:]);assert sha(previous/'summary.json')=='6b76fa506d6aae7e27de8fcb5c2ef52f43ccca4a418a37c0fe981791e70128e6'
  hist=read(previous/'summary.json');assert hist['actualSource']==prior_source[0] and hist['actualNativeBinarySHA']==prior_bin and len(hist['results'])==4;rows=[];native=None
  for label,arm in [('lake-s','replicate-a'),('grass-u','replicate-a'),('grass-u','replicate-b')]:
   d=raw/('r335-field-'+label+'-'+arm);old.seal(d);v=read(d/'comparison.json');assert v['case']==label and v['replicate']==arm and v['actualTrueMaterialEnergyAndLineageReceipts']
   assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*prior_source[1:]]
   sig=(d/'binary.sha256').read_text().strip();native=sig if native is None else native;assert native==sig
   q=next(x for x in hist['results']if x['case']==label and x['replicate']==arm);assert all(v['actualOld'][k]==x for k,x in q['actualNew'].items())
   rows.append(v)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':native,'actualNewOrdinaryWorlds':3,'actualPriorLakeBZeroEligibleOnlyHistoricalNotFreshRun':True,'actualOldComparatorsReusedNotRerun':True,'exactPriorRun':51830829806,'actualTrueResourceIdentityAndClassification':True,'noProductOrPublish':True,'results':rows},indent=2,sort_keys=True)+'\n')
