"""Exact prior one-pocket versus new physically paid mature litter daughters."""
from pathlib import Path
import importlib.util,hashlib,json,os,sys
read=lambda p:json.loads(p.read_bytes());sha=lambda p:hashlib.sha256(p.read_bytes()).hexdigest()
prior_source=['b03cd193792a561db0993b77c28a6aea4dc3b314','e614268410156524599eac1d78f204b9e817d289','1ee5e966ff4c34e70884cc944ecb43ce88589757']
prior_bin='b197e4a033437044ba537c2e05083d8e540e15ca538a608d174b77fc97fd028c'
p=Path(__file__).resolve().parent.parent/'whole-seed-pocket-r316'/'review.py'
spec=importlib.util.spec_from_file_location('prior_ordinary',p);old=importlib.util.module_from_spec(spec);spec.loader.exec_module(old)
def metric(v):
 d=old.metric(v);days=v['days'];d.update(actualFungusBirths=days[-1]['fungusBirths'], actualFungusPeak=max(x['fungi']for x in days),actualFungusCellDays=sum(x['fungi']for x in days),actualFungusMeals=days[-1]['typedMeals'][2],actualLateFungusMeals=days[-1]['typedMeals'][2]-days[42]['typedMeals'][2],actualLateFungusCellDays=sum(x['fungi']for x in days[43:]));return d
def pair(A,B):
 a,b=read(A/'native.json'),read(B/'native.json');old.check_observer(a,False);old.check_observer(b,False)
 assert a['case']==b['case'] and a['arm']==b['arm'];assert a['untreated'] and not b['untreated']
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
   assert x['actualParentMature'] and x['actualParentStage']==1 and before>=55 and after>=35 and cost==20 and c['ra']==30
   assert x['actualParent']!=x['actualChild'] and x['actualChild'] not in ids and x['actualNewLifeIdentity'] and x['actualChildBirthStamp']>0
   ids.add(x['actualChild'])
  else:
   assert cost==10 and c['ra']==20 and x['actualParent']==x['actualChild'] and not x['actualNewLifeIdentity'] and x['actualChildBirthStamp']==x['actualParentBirthStamp']
 first=next((r['actualTick']for r in rows if r['actualIndependentDaughter']),None)
 prefix=sum(x['tick']<(first if first is not None else b['days'][-1]['tick']+1)for x in a['days']);assert a['days'][:prefix]==b['days'][:prefix]
 if first is None:
  physical=lambda x:{k:v for k,v in x.items()if k not in ('r321ActualFungalLitterReceipts','r321ActualFungalLineages','r321ActualFungalMeals','r321ActualFungalTissueDaily','untreated')}
  assert physical(a)==physical(b)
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
 'actualOldExtraReceiptDetailsUnknownNotInPriorRaw':True,'actualNewPassiveReceiptConservationAndIdentityChecked':True}
 return {'case':a['case'],'replicate':a['arm'],'actualOld':A1,'actualNew':B1,'actualSameLitterEvents':len(rows),'actualPaidNewIndependentDaughterIds':sorted(ids),'actualFirstPaidIndependentDaughterTick':first,'actualEqualPhysicalDaysBeforeFirst':prefix,'actualTrueMaterialEnergyAndLineageReceipts':True,'actualNewAdditionalPassiveFungusEvidence':extra}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);old.seal(A);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,previous,out=map(Path,sys.argv[2:]);assert sha(previous/'summary.json')=='37ebdc60381752dd7e9fad61e4488e194bf68e3b4c5d2501e7ba61ae1d229253'
  hist=read(previous/'summary.json');assert hist['source']==prior_source and hist['actualNativeBinarySHA']==prior_bin and len(hist['results'])==4;rows=[];native=None
  for label in ('lake-s','grass-u'):
   for arm in ('replicate-a','replicate-b'):
    d=raw/('r321b-field-'+label+'-'+arm);old.seal(d);v=read(d/'comparison.json');assert v['case']==label and v['replicate']==arm and v['actualTrueMaterialEnergyAndLineageReceipts']
    assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*prior_source[1:]]
    sig=(d/'binary.sha256').read_text().strip();native=sig if native is None else native;assert native==sig
    q=next(x for x in hist['results']if x['case']==label and x['replicate']==arm);assert all(v['actualOld'][k]==x for k,x in q['control'].items())
    rows.append(v)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':native,'actualNewOrdinaryWorlds':4,'actualOldFourReusedNotRerun':True,'exactPriorRun':51813284456,'actualTrueResourceIdentityAndClassification':True,'noProductOrPublish':True,'results':rows},indent=2,sort_keys=True)+'\n')
