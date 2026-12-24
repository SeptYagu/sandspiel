"""Actual preserved wet root / energy refinement against exact R274 and R277 same inputs; no production."""
from pathlib import Path
from hashlib import sha256
from collections import Counter
import json,os,re,sys
root,out,oldroot,priorroot,cap18root=map(Path,sys.argv[1:]);parent="8d82235f24ff8fc1169010b9e5c86921f14d6c5f"
dg=lambda b:sha256(b).hexdigest();read=lambda p:json.loads(p.read_bytes());canon=lambda v:dg(json.dumps(v,sort_keys=True,separators=(',',':')).encode())
lock=read(Path(__file__).with_name('old-lock.json'))
assert set(lock)=={'300-s1','300-s2','450-s1','450-s2'}
prior_lock=read(Path(__file__).with_name('prior-lock.json'));assert set(prior_lock)==set(lock)
cap18_lock=read(Path(__file__).with_name("actual-r282-lock.json"));assert set(cap18_lock)==set(lock)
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
 rows=w['receipts'];by={v['owner']:v for v in rows};assert len(rows)==len(by)
 original={v['id']:v for v in f};size=o['meta']['size'];end=o['start']+42*9600
 for q in rows:
  ow,seed,birth,t,i,j=q['owner'],q['parent_seed'],q['birth'],q['tick'],q['source'],q['root'];a,b,c,d=(q[k]for k in ('source_before','bed_before','source_after','root_after'))
  assert ow>seed>=0 and o['start']<=birth==t<=end and j==i+1 and 0<=i<j<size*size and i%size+2<size and 0<i//size<size-1
  assert a['species']==c['species']==d['species']=='Plant' and b['species']=='Soil' and a['ra']-c['ra']==18==d['ra'] and a['rb']==c['rb']
  assert b['rb']==(d['rb']&15) and b['ra']==(d['rb']>>4)+1 and 0<b['rb']<=6 and 1<=b['ra']<=15 and q['stamp']>0
  assert q['original_opening']==(seed<w['opening']) and (ow in original)==q['original_opening']
  if q['original_opening']:assert original[ow]['openingSeed']==seed and original[ow]['born']==birth
 root,ed,tip=[set(w[k])for k in ('rootedOwn7','edibleOwn7','tipSamePositionOwner7')]
 assert ed<=root<=set(by) and tip<=root and all(by[v]['birth']+7*9600<=end for v in root)
 early={v for v,q in by.items() if q['original_opening']and q['birth']<=o['start']+4*9600}
 return {'allPaidPrimaryRoots':len(rows),'actualOriginalOpeningPrimaryRoots':sum(q['original_opening']for q in rows),'earlyActualOriginalPrimaryRoots':len(early),'sameRootPositionAge7':len(tip),'sameRootPositionAge7EarlyOriginal':len(early&tip),'sameOwnerRootedAge7':len(root),'sameOwnerEdibleAge7':len(ed),'sameOwnerRootedAge7EarlyOriginal':len(root&early),'sameOwnerEdibleAge7EarlyOriginal':len(ed&early),'rows':rows}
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
 return {'D4Born':z[4]['openingDay4CohortTotal'],'D12Fates':endpoint(f,start,12),'D42Fates':endpoint(f,start,42),'D12Root':z[12]['day4CohortActuallyRooted'],'D12Edible':z[12]['day4CohortRootedEdible'],'D35TrueDirectSeed':z[35]['actualOpeningGrassDaughterSeeds'],'G2Rooted7':z[42]['trueGrassG2RootedAge7'],'G2Edible7':z[42]['trueGrassG2Age7'],'lateActualExposedFood':sumrange(z,15,35,lambda x:x['rootedFood'][1]),'lateTypedMeals':[z[35]['meals'][i]-z[14]['meals'][i]for i in range(6)],'waterD1to14':sumrange(z,1,14,lambda x:x['physicalBasin'][0]),'waterD15to35':sumrange(z,15,35,lambda x:x['physicalBasin'][0]),'actualWaterByDay':[[x['day'],*x['physicalBasin']]for x in z],'actualWaterPhasesByDay':[[x['day'],*x['waterPhases']]for x in z],'lateWaterPhaseDays':[sumrange(z,15,35,lambda x:x['waterPhases'][i])for i in range(8)],'rootAndEdibleByDay':[[x['day'],x['day4CohortActuallyRooted'],x['day4CohortRootedEdible']]for x in z],'actualOpeningFates':f}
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
def energy(w,rows,n,ceiling):
 e=w['energyLimits'];assert 0<=e['known_paid_roots']<=e['matched_owners']<=e['limited'];assert 0<=e['source_preserved_edible']<=e['limited'] and e['source_energy_retained']>=e['limited']
 if ceiling==46:
  assert 0<=e['known_paid_roots']<=e['eligible_known']<=e['eligible'] and e['limited']<=e['eligible']
  a,b=e['lower_energy_bands'],e['eligible_known_bands'];assert len(a)==len(b)==4 and sum(a)==e['eligible'] and sum(b)==e['eligible_known'] and all(x>=y>=0 for x,y in zip(a,b))
  assert e['source_preserved_edible']==0 # With this existing threshold, the source never crosses E46 by equalizing to a lower already near E46.
 assert set(e['owners'])<={r['owner']for r in rows};assert (e['first'] is not None)==(e['limited']>0);assert (e['first_cross_owner']is not None)==(e['matched_owners']<e['limited'])
 for q in (e['first'],e['first_cross_owner']):
  if q is None:continue
  assert 0<=q['source']<q['root']<n['meta']['size']**2 and q['root']==q['source']+1 and n['start']<=q['tick']<=n['start']+42*9600
  assert q['ordinary']==(q['before'][0]-q['before'][1])//4>q['actual']>=0 and q['actual']==min(q['ordinary'],max(0,ceiling-q['before'][1]))
  assert q['after']==[q['before'][0]-q['actual'],q['before'][1]+q['actual']] and sum(q['before'])==sum(q['after'])
 return e

def deltas(before,after):
 fields=('D4Born','D12Root','D12Edible','D35TrueDirectSeed','G2Rooted7','G2Edible7','lateActualExposedFood','waterD1to14','waterD15to35')
 d={k:after[k]-before[k]for k in fields};d['D12Fates']={k:after['D12Fates'].get(k,0)-before['D12Fates'].get(k,0)for k in set(before['D12Fates'])|set(after['D12Fates'])};d['lateTypedMeals']=[n-o for o,n in zip(before['lateTypedMeals'],after['lateTypedMeals'])];d['lateWaterPhaseDays']=[n-o for o,n in zip(before['lateWaterPhaseDays'],after['lateWaterPhaseDays'])];assert sum(d['lateWaterPhaseDays'])==0;return d

bld=root/'r285-build';seal(bld);bd=(bld/'binary.sha256').read_text();assert re.fullmatch('[0-9a-f]{64}\n',bd)and dg((bld/'sandtable-native').read_bytes())==bd.strip()
assert (bld/'observer-source').read_text().splitlines()[:1]==['85c92bba3a6373ce297ad3c9f929e67a9bceb1c3'];assert 'test result: ok. 1 passed; 0 failed' in (bld/'guard.log').read_text()and 'real low-energy delivery and exact physical surplus cap' in (bld/'guard.log').read_text()
pb=priorroot/'r277-build';seal(pb,'0bdedeeeab32c0959733b06a3c54f646d7edb56e','3704d79955030cc188ad031eafab149bd6c24a2c');pbd=(pb/'binary.sha256').read_text();assert dg((pb/'sandtable-native').read_bytes())==pbd.strip()
cb=cap18root/'r282-build';seal(cb,'a89270071e963d27206e15cbb8da1713ab2d11bc','9df391fffd208afb250a80f360b5e5330ecf6b10');cbd=(cb/'binary.sha256').read_text();assert dg((cb/'sandtable-native').read_bytes())==cbd.strip()
results=[];calibration=False
for c in sorted(lock):
 d=root/('r285-'+c);histdir=cap18root/('r282-'+c);seal(histdir,'a89270071e963d27206e15cbb8da1713ab2d11bc','9df391fffd208afb250a80f360b5e5330ecf6b10');assert (histdir/'binary.sha256').read_text()==cbd;q=oldroot/('r274-'+c);p=priorroot/('r277-'+c);seal(d);seal(q,'85c92bba3a6373ce297ad3c9f929e67a9bceb1c3','b8aa15a7b5a40d67770dd7a12ae2c9c56e985974');seal(p,'0bdedeeeab32c0959733b06a3c54f646d7edb56e','3704d79955030cc188ad031eafab149bd6c24a2c')
 bo,bw,bf,be,br=parse((q/'bed.log').read_text(),c,'bed');assert bo['meta']['stock']['liquid']==one((q/'near.log').read_text(),'WET_BANK_NATIVE_OPEN')['meta']['stock']['liquid']
 assert (d/'binary.sha256').read_text()==bd and (p/'binary.sha256').read_text()==pbd
 for a in ('near','nearwet'):
  l=lock[c][a];oldb=(q/(a+'.log')).read_bytes();priorb=(p/(a+'.log')).read_bytes();assert dg(oldb)==l['fileSha'] and dg(priorb)==prior_lock[c][a]
  old=oldb.decode();past=priorb.decode();new=(d/(a+'.log')).read_text();o,od,of,oe,orr=parse(old,c,a);v,vd,vf,ve,vrr=parse(past,c,a);n,nd,nf,ne,nrr=parse(new,c,a)
  cap18b=(histdir/(a+'.log')).read_bytes();exact=cap18_lock[c][a];assert dg(cap18b)==exact['sha256'] and len(cap18b.splitlines())==exact['lines'];historical=cap18b.decode();z,zd,zf,ze,zrr=parse(historical,c,a)
  assert v==n==z==o and zd[0]==od[0] and o['initialState']==l['initial']and all(o['meta'][k]==l[k]for k in ('cells','temperature','rngSeed','start')) and nd[0]==vd[0]==od[0]
  assert canon(od)==l['daysDigest']and canon({'openingPlants':of})==l['fatesDigest']and canon(oe)==l['endDigest']and canon(orr)==l['residualDigest']
  if c=='300-s1' and a=='near':
   ctrl=(d/'control.log').read_text();co,cd,cf,ce,cr=parse(ctrl,c,a)
   assert co==o and raw(ctrl,'WET_BANK_NATIVE_DAY')==raw(old,'WET_BANK_NATIVE_DAY') and cf==of and ce==oe and cr==orr
   w=one(ctrl,'WET_BANK_PRIMARY_ROOT_ENERGY');assert not w['enabled']and w['initial']==o['start'] and all(not w[i]for i in ('receipts','rootedOwn7','edibleOwn7','tipSamePositionOwner7')) and w['energyLimits']['limited']==0
   calibration=True
  pr=receipt(one(past,'WET_BANK_PRIMARY_ROOT'),v,vd,vf)
  
  cap18w=one(historical,'WET_BANK_PRIMARY_ROOT_ENERGY');cap18r=receipt(cap18w,z,zd,zf);assert all(q['bed_before']['rb']>=4 for q in cap18r['rows']);ce=energy(cap18w,cap18r['rows'],z,18);assert (len(cap18r['rows']),ce['limited'],ce['known_paid_roots'],ce['source_energy_retained'],ce['first'])==(exact['receiptCount'],exact['energyLimited'],exact['actualKnownPaidRoots'],exact['sourceRetained'],exact['first'])
  w=one(new,'WET_BANK_PRIMARY_ROOT_ENERGY');r=receipt(w,n,nd,nf);assert all(q['bed_before']['rb']>=4 for q in r['rows']);e=energy(w,r['rows'],n,46)
  base=metrics(od,of,o['start']);prior=metrics(vd,vf,v['start']);cap18=metrics(zd,zf,z['start']);cand=metrics(nd,nf,n['start'])
  # Explicitly report actual differences and all historic comparator measurements. 
  # Prior exploratory thresholds are annotations only, never a gate blocking independently validated source gains.
  g,h=gaps(od,nd,base,cand,o['meta']['stock']['liquid']);pg,ph=gaps(vd,nd,prior,cand,o['meta']['stock']['liquid'])
  results.append({'case':c,'arm':a,'size':o['meta']['size'],'actualReceipts':r,'priorRootReceipts':pr,'energyLimits':e,'old':base,'prior':prior,'candidate':cand,'candidateMinusOld':deltas(base,cand),'candidateMinusPrior':deltas(prior,cand),'nativeBudget':n['nativeBudget'],'sameExactOpening':True,'oldExploratoryFlagsForReview':g,'priorExploratoryFlagsForReview':pg,'literalHydrologyAgainstOld':h,'literalHydrologyAgainstPrior':ph,'oldR277RootW':dict(Counter(q['bed_before']['rb']for q in pr['rows'])),'historicalCap18':cap18,'historicalCap18Receipts':cap18r,'historicalCap18Energy':ce,'candidateMinusCap18':deltas(cap18,cand),'exploratoryCap18Flags':gaps(zd,nd,cap18,cand,o['meta']['stock']['liquid'])[0]})
assert calibration and len(results)==8
report={'source':os.environ['GITHUB_SHA'],'referenceExactRun':51580844671,'priorExactRun':51595107694,'cap18ExactRun':51616973528,'binarySha256':bd.strip(),'actualNativeGuard':True,'exactDisabledFull42Calibration':calibration,'newActualWorlds':8,'untouchedExactR274R277R282HistoricalWorldsReused':24,'releaseCandidate':False,'cases':results}
(out/'summary.json').write_text(json.dumps(report,indent=2,sort_keys=True)+'\n')
print('R285 actual relaxed root energy, detachment, exhaustion and food comparisons',[(r['case'],r['arm'],r['energyLimits']['limited'],r['energyLimits']['known_paid_roots'],r['actualReceipts']['sameRootPositionAge7EarlyOriginal'],r['old']['D12Fates'],r['prior']['D12Fates'],r['candidate']['D12Fates'],r['candidateMinusCap18']['lateActualExposedFood'],r['candidateMinusCap18']['lateTypedMeals'])for r in results])
