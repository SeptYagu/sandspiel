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
  physical=lambda x:{k:v for k,v in x.items()if k not in ('r321ActualFungalLitterReceipts','untreated')}
  assert physical(a)==physical(b)
 A1,B1=metric(a),metric(b);assert B1['actualFungusBirths']>=len(ids)
 return {'case':a['case'],'replicate':a['arm'],'actualOld':A1,'actualNew':B1,'actualSameLitterEvents':len(rows),'actualPaidNewIndependentDaughterIds':sorted(ids),'actualFirstPaidIndependentDaughterTick':first,'actualEqualPhysicalDaysBeforeFirst':prefix,'actualTrueMaterialEnergyAndLineageReceipts':True}
if __name__=='__main__':
 if sys.argv[1]=='pair':
  A,B=map(Path,sys.argv[2:]);old.seal(A);(B/'comparison.json').write_text(json.dumps(pair(A,B),indent=2,sort_keys=True)+'\n')
 else:
  assert sys.argv[1]=='summary';raw,previous,out=map(Path,sys.argv[2:]);assert sha(previous/'summary.json')=='37ebdc60381752dd7e9fad61e4488e194bf68e3b4c5d2501e7ba61ae1d229253'
  hist=read(previous/'summary.json');assert hist['source']==prior_source and hist['actualNativeBinarySHA']==prior_bin and len(hist['results'])==4;rows=[];native=None
  for label in ('lake-s','grass-u'):
   for arm in ('replicate-a','replicate-b'):
    d=raw/('r321-field-'+label+'-'+arm);old.seal(d);v=read(d/'comparison.json');assert v['case']==label and v['replicate']==arm and v['actualTrueMaterialEnergyAndLineageReceipts']
    assert (d/'source').read_text().splitlines()==[os.environ['GITHUB_SHA'],*prior_source[1:]]
    sig=(d/'binary.sha256').read_text().strip();native=sig if native is None else native;assert native==sig
    q=next(x for x in hist['results']if x['case']==label and x['replicate']==arm);assert all(v['actualOld'][k]==x for k,x in q['control'].items())
    rows.append(v)
  out.mkdir(parents=True,exist_ok=True);(out/'summary.json').write_text(json.dumps({'actualSource':os.environ['GITHUB_SHA'],'actualNativeBinarySHA':native,'actualNewOrdinaryWorlds':4,'actualOldFourReusedNotRerun':True,'exactPriorRun':51813284456,'actualTrueResourceIdentityAndClassification':True,'noProductOrPublish':True,'results':rows},indent=2,sort_keys=True)+'\n')
