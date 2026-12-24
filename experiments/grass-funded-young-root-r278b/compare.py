"""Actual exact control plus eight original paid-germination candidate worlds. No production."""
from pathlib import Path
from hashlib import sha256
from collections import Counter
import json,os,re,sys
root,out,oldroot,prior277=map(Path,sys.argv[1:]);parent='3704d79955030cc188ad031eafab149bd6c24a2c'
dg=lambda b:sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());canon=lambda v:dg(json.dumps(v,sort_keys=True,separators=(',',':')).encode())
configuration=read(Path(__file__).with_name('old-lock.json'));lock=configuration['cases']
assert set(lock)=={'300-r1','300-r2','450-r1','450-r2','300-s1','300-s2','450-s1','450-s2'}
def seal(d,head=None,base=parent):
 m={}
 for l in (d/'evidence.sha256').read_text().splitlines():
  h,n=l.split('  ./',1);assert re.fullmatch('[0-9a-f]{64}',h) and not Path(n).is_absolute() and '..'not in Path(n).parts and n not in m;assert dg((d/n).read_bytes())==h;m[n]=h
 assert set(m)=={p.relative_to(d).as_posix()for p in d.rglob('*')if p.is_file()}-{'evidence.sha256'}
 assert (d/'source').read_text().splitlines()[:2]==[head or os.environ['GITHUB_SHA'],base]
def raw(t,k):return [l[len(k)+1:]for l in t.splitlines()if l.startswith(k+' ')]
def one(t,k):s,=raw(t,k);return json.loads(s)
def days(t):return list(map(json.loads,raw(t,'WET_BANK_NATIVE_DAY')))
def parse(txt,c,a):
 o=one(txt,'WET_BANK_NATIVE_OPEN');e=one(txt,'WET_BANK_NATIVE_CLOSED');f=one(txt,'WET_BANK_NATIVE_FATES')['openingPlants'];rr=one(txt,'WET_BANK_NATIVE_RESIDUAL');dd=days(txt);m=o['meta'];size=m['size'];start=o['start']
 assert o['caseNumber']==e['caseNumber']==m['caseNumber']==c and o['arm']==e['arm']==m['arm']==a and len(dd)==43 and e['end']==start+42*9600
 assert o['nativeBudget']==[m['stock']['water'],m['stock']['mineral']]
 assert (dd[0]['physicalBasin'][0],dd[0]['physicalBasin'][3])==(m['stock']['liquid'],m['initialDepth'])
 for i,v in enumerate(dd):
  assert v['caseNumber']==c and v['arm']==a and v['day']==i and v['time']==start+9600*i and v['budget']==o['nativeBudget'] and sum(v['waterPhases'])==v['budget'][0]
  assert v['day4CohortRootedEdible']<=v['day4CohortActuallyRooted']<=v['openingDay4CohortTotal']<=m['stock']['grass'] and v['trueGrassG2Age7']<=v['trueGrassG2RootedAge7'] and len(v['meals'])==6
  if i:assert all(y>=x for x,y in zip(dd[i-1]['meals'],v['meals']))
 assert len(f)==dd[-1]['openingGrassGerminated'] and len({r['id']for r in f})==len({r['openingSeed']for r in f})==len(f)
 assert all(r['alive']==(r['finish']is None)and start<=r['born']<=e['end']and (not r['finish'] or r['born']<=r['finish'][0]<=e['end']) and r['openingSeed'] in o['fundedSeeds'] for r in f)
 for r in rr:
  p,w,x=r['seed'],r['whole'],r['origin'];assert p['species']=='TreeSeed' and p['parent'] is None and not p['arrival'] and p['residual_tree_origin']==x
  assert x['owner']<r['id'] and x['source_cell']['species']=='TreeLeaf'and w['species']=='TreeStem'and x['whole_finish']==w['finish']and w['finish'][0]<p['birth']
  assert x['source_owner_parts'][0]>0 and (not x['source_owner_parts'][1]or not x['source_owner_parts'][2])and x['source_cell']['rb']&15>=2 and x['source_cell']['rb']>>4>=2
  for q in r['children']:assert q['id']>r['id']and q['species']=='TreeStem'and q['birth']>=p['birth']
 return o,dd,f,e,rr
def receipt(w,o,ds,f):
 assert w['enabled'] and w['initial']==o['start'] and w['opening']==sum(o['meta']['stock'][k]for k in ('grass','tree','fungi'))
 rows=w['receipts'];by_owner={v['owner']for v in rows};original={v['id']:v for v in f};size=o['meta']['size'];end=o['start']+42*9600
 for q in rows:
  ow,seed,birth,t,i,j=q['owner'],q['parent_seed'],q['birth'],q['tick'],q['source'],q['root'];a,b,deep,c,d=(q[k]for k in ('source_before','bed_before','deep_before','source_after','root_after'))
  assert (seed is None or ow>seed>=0) and o['start']<=birth<=t<=end and j==i+1 and 0<=i<j<size*size and i%size+2<size and 0<i//size<size-1
  assert a['species']==c['species']==d['species']=='Plant' and b['species']==deep['species']=='Soil' and a['ra']>=64 and c['ra']>=46 and a['ra']-c['ra']==18==d['ra'] and a['rb']==c['rb']
  assert b['rb']==(d['rb']&15) and b['ra']==(d['rb']>>4)+1 and 4<=b['rb']<=6 and 1<=b['ra']<=15 and deep['ra']>0 and deep['rb']>0 and q['stamp']>0
  assert q['original_opening']==(seed is not None and seed<w['opening']) and (ow in original)==q['original_opening']
  if q['original_opening']:assert original[ow]['openingSeed']==seed and original[ow]['born']==birth
 root,ed,tip=[set(w[k])for k in ('rootedPlacement7','ediblePlacement7','tipSamePositionOwnerPlacement7')]
 eligible={q['owner']for q in rows if q['tick']+7*9600<=end}
 assert ed<=root<=eligible and all(0<=t<len(rows)and rows[t]['owner']in root and rows[t]['tick']+7*9600<=end for t in tip)
 early={t for t,q in enumerate(rows)if q['original_opening']and q['birth']<=o['start']+4*9600};earlyowners={rows[t]['owner']for t in early}
 return {'allPaidYoungRoots':len(rows),'distinctOwners':len(by_owner),'actualOriginalOpeningPlacements':sum(q['original_opening']for q in rows),'earlyActualOriginalPlacements':len(early),'sameRootPositionPlacement7':len(tip),'sameRootPositionPlacement7EarlyOriginal':len(tip&early),'sameOwnerRootedPlacement7':len(root),'sameOwnerEdiblePlacement7':len(ed),'sameOwnerRootedPlacement7EarlyOriginal':len(root&earlyowners),'sameOwnerEdiblePlacement7EarlyOriginal':len(ed&earlyowners),'actualBedWaterCounts':dict(Counter(q['bed_before']['rb']for q in rows)),'rows':rows}
def sumrange(d,lo,hi,fn):return sum(fn(v)for v in d[lo:hi+1])
def meals(d,lo,hi,cols):return sum(d[hi]['meals'][i]-d[lo]['meals'][i]for i in cols)
def endpoint(f,start,day):
 cut=start+day*9600;c=Counter()
 for v in f:
  if v['born']>start+4*9600:continue
  c[v['finish'][1] if v['finish'] and v['finish'][0]<=cut else 'Alive']+=1
 return dict(c)
def loss(old,new,a,p):return old-new>=a and old>0 and (old-new)*100>old*p
def metrics(z,f,start):
 return {'D4Born':z[4]['openingDay4CohortTotal'],'D12Fates':endpoint(f,start,12),'D42Fates':endpoint(f,start,42),'D12Root':z[12]['day4CohortActuallyRooted'],'D12Edible':z[12]['day4CohortRootedEdible'],'D35TrueDirectSeed':z[35]['actualOpeningGrassDaughterSeeds'],'G2Rooted7':z[42]['trueGrassG2RootedAge7'],'G2Edible7':z[42]['trueGrassG2Age7'],'lateActualExposedFood':sumrange(z,15,35,lambda x:x['rootedFood'][1]),'lateTypedMeals':[z[35]['meals'][i]-z[14]['meals'][i]for i in range(6)],'waterD1to14':sumrange(z,1,14,lambda x:x['physicalBasin'][0]),'waterD15to35':sumrange(z,15,35,lambda x:x['physicalBasin'][0]),'actualWaterByDay':[[x['day'],*x['physicalBasin']]for x in z],'rootAndEdibleByDay':[[x['day'],x['day4CohortActuallyRooted'],x['day4CohortRootedEdible']]for x in z],'actualOpeningFates':f}
def gaps(od,nd,base,new,pool):
 fails=[]
 def g(label,x,y,a,p):
  if loss(x,y,a,p):fails.append([label,x,y])
 if base['D4Born']!=new['D4Born']:fails.append(['unequal early actual birth denominator',base['D4Born'],new['D4Born']])
 if base['D42Fates'].get('Detached',0)<new['D42Fates'].get('Detached',0):fails.append(['greater actual final early-cohort detachment',base['D42Fates'].get('Detached',0),new['D42Fates'].get('Detached',0)])
 for d in (12,21,28,35):
  for fld in ('day4CohortActuallyRooted','day4CohortRootedEdible'):g(fld+str(d),od[d][fld],nd[d][fld],3,20)
 for field in ('G2Rooted7','G2Edible7'):g(field,base[field],new[field],2,20)
 g('D35TrueDirectSeed',base['D35TrueDirectSeed'],new['D35TrueDirectSeed'],6,20)
 for w,lo,hi in [('w3',14,21),('w4',21,28),('w5',28,35)]:
  g(w+'-late-exposed-food',sumrange(od,lo+1,hi,lambda v:v['rootedFood'][1]),sumrange(nd,lo+1,hi,lambda v:v['rootedFood'][1]),8,25)
  for field,cc,mi,pc in [('mite-meals',range(5),8,25),('mite-leaf-meals',[0,2],6,25),('fungus-meals',[4],3,33),('predator-meals',[5],3,33)]:g(w+'-'+field,meals(od,lo,hi,cc),meals(nd,lo,hi,cc),mi,pc)
  for field,func,mi,pc in [('mite-days',lambda v:v['liveGuild'][3]>0,2,33),('natural-fungi',lambda v:v['liveIndependentNaturalFungi'],3,30),('predator-days',lambda v:v['liveGuild'][4]>0,2,33)]:g(w+'-'+field,sumrange(od,lo+1,hi,func),sumrange(nd,lo+1,hi,func),mi,pc)
 early=[i for i in range(1,15)if nd[i]['physicalBasin'][0]*10<pool];late=[i for i in (21,28,35)if nd[i]['physicalBasin'][0]*20<pool]
 hydro=pool==0 or (not(early or late)and 10*new['waterD1to14']>=9*base['waterD1to14']and 10*new['waterD15to35']>=9*base['waterD15to35'])
 if not hydro:fails.append(['literal original-water floor or interval loss',early,late])
 return fails,hydro
bld=root/'r278b-build';seal(bld);bd=(bld/'binary.sha256').read_text();assert re.fullmatch('[0-9a-f]{64}\n',bd)and dg((bld/'sandtable-native').read_bytes())==bd.strip()
assert (bld/'observer-source').read_text().splitlines()==['85c92bba3a6373ce297ad3c9f929e67a9bceb1c3','2b0fff5d1dc7b5c5b86cb10d45d666495ac6c8b1'];assert 'test result: ok. 1 passed; 0 failed' in (bld/'guard.log').read_text()and 'nine native negatives identical' in (bld/'guard.log').read_text()
sp=oldroot/'r274-summary'/'summary.json';pp=prior277/'r277-summary'/'summary.json';assert dg(sp.read_bytes())==configuration['originalSummarySha']and dg(pp.read_bytes())==configuration['prior277SummarySha'];original=read(sp);prior=read(pp);assert original['source']=='85c92bba3a6373ce297ad3c9f929e67a9bceb1c3'and prior['source']=='0bdedeeeab32c0959733b06a3c54f646d7edb56e' and not prior['candidateScopeAdmission']
results=[];calibration=False
for c in sorted(lock):
 l=lock[c];a=l['arm'];d=root/('r278b-'+c);q=oldroot/('r274-'+c);seal(d);seal(q,'85c92bba3a6373ce297ad3c9f929e67a9bceb1c3','b8aa15a7b5a40d67770dd7a12ae2c9c56e985974')
 assert (d/'binary.sha256').read_text()==bd
 oldb=(q/(a+'.log')).read_bytes();assert dg(oldb)==l['fileSha'];old=oldb.decode();new=(d/(a+'.log')).read_text();o,od,of,oe,orr=parse(old,c,a);n,nd,nf,ne,nrr=parse(new,c,a)
 assert n==o and o['initialState']==l['initial']and all(o['meta'][k]==l[k]for k in ('cells','temperature','rngSeed','start')) and nd[0]==od[0]
 assert canon(od)==l['daysDigest']and canon({'openingPlants':of})==l['fatesDigest']and canon(oe)==l['endDigest']and canon(orr)==l['residualDigest']
 if c=='300-s1':
  ctrl=(d/'control.log').read_text();co,cd,cf,ce,cr=parse(ctrl,c,a)
  assert co==o and raw(ctrl,'WET_BANK_NATIVE_DAY')==raw(old,'WET_BANK_NATIVE_DAY') and cf==of and ce==oe and cr==orr
  w=one(ctrl,'WET_BANK_YOUNG_ROOT');assert not w['enabled']and w['initial']==o['start'] and all(not w[i]for i in ('receipts','rootedPlacement7','ediblePlacement7','tipSamePositionOwnerPlacement7'));calibration=True
 wr=one(new,'WET_BANK_YOUNG_ROOT');r=receipt(wr,n,nd,nf)
 if not r['allPaidYoungRoots']:assert raw(new,'WET_BANK_NATIVE_DAY')==raw(old,'WET_BANK_NATIVE_DAY') and nf==of and ne==oe and nrr==orr
 base=metrics(od,of,o['start']);cand=metrics(nd,nf,n['start']);g,h=gaps(od,nd,base,cand,o['meta']['stock']['liquid'])
 waterref=next(v for v in original['cases']if v['case']==c);assert waterref['waterDays1to14']['bed']==l['oldBedWaterD1to14']and waterref['waterDays15to35']['bed']==l['oldBedWaterD15to35']
 bed_retained=not o['meta']['stock']['liquid'] or (10*cand['waterD1to14']>=9*l['oldBedWaterD1to14']and 10*cand['waterD15to35']>=9*l['oldBedWaterD15to35'])
 if not bed_retained:g.append(['previous R274 bed-reference literal water interval loss',l['oldBedWaterD1to14'],cand['waterD1to14'],l['oldBedWaterD15to35'],cand['waterD15to35']])
 h=h and bed_retained
 past=None;priorg=[]
 if 'prior277FileSha'in l:
  pastdir=prior277/('r277-'+c);seal(pastdir,'0bdedeeeab32c0959733b06a3c54f646d7edb56e',parent);pastb=(pastdir/(a+'.log')).read_bytes();assert dg(pastb)==l['prior277FileSha'];po,pd,pf,pe,pr=parse(pastb.decode(),c,a);assert po==o;past=metrics(pd,pf,o['start'])
  if c=='450-s2':
   prrow=next(v for v in prior['cases']if v['case']==c and v['arm']==a);assert prrow['relatedRegressions']==[] and prrow['actualEarlyDetachmentAndFoodGain']
   priorg,_=gaps(pd,nd,past,cand,o['meta']['stock']['liquid'])
 gain=(base['D4Born']==cand['D4Born'] and cand['D12Fates'].get('Detached',0)<base['D12Fates'].get('Detached',0) and r['sameRootPositionPlacement7EarlyOriginal']>0 and (cand['D12Root']>base['D12Root']or cand['D12Fates'].get('Alive',0)>base['D12Fates'].get('Alive',0)or cand['lateActualExposedFood']>base['lateActualExposedFood']))
 results.append({'case':c,'arm':a,'freshProspective':'-r'in c,'size':o['meta']['size'],'actualReceipts':r,'old':base,'candidate':cand,'prior277':past,'nativeBudget':n['nativeBudget'],'sameExactOpening':True,'actualEarlyDetachmentAndFoodGain':gain,'hydrologyRetained':h,'priorR274BedWaterRetained':bed_retained,'relatedRegressions':g,'priorBest450s2Regressions':priorg})
assert calibration and len(results)==8 and sum(r['freshProspective']for r in results)==4
positive={r['case']for r in results if r['actualEarlyDetachmentAndFoodGain']and r['freshProspective']};admit=len(positive)>=2 and {r['size']for r in results if r['actualEarlyDetachmentAndFoodGain']and r['freshProspective']}=={300,450} and all(not r['relatedRegressions']and not r['priorBest450s2Regressions']for r in results)
report={'source':os.environ['GITHUB_SHA'],'priorExactRun':51580844671,'priorPaidRootRun':51595107694,'binarySha256':bd.strip(),'actualNativeGuard':True,'exactDisabledFull42Calibration':calibration,'newActualWorlds':8,'untouchedOriginalWorldsReused':8,'absolutePositiveProspectiveTerrainCases':sorted(positive),'candidateScopeAdmission':admit,'releaseCandidate':False,'cases':results}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print('Young root actual receipts',[(r['case'],r['arm'],r['actualReceipts']['allPaidYoungRoots'],r['actualReceipts']['sameRootPositionPlacement7EarlyOriginal'],r['old']['D12Fates'],r['candidate']['D12Fates'])for r in results],'admit',admit,'full control',calibration)
