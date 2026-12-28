"""Only original paid warm unfinished donor advances by 4 and supplies 8E. No supplied N in this arm; count but do not pay the separate spare option."""
from pathlib import Path
import sys,json,hashlib,collections
P=Path(sys.argv[1]);k=sys.argv[2];H=json.loads(Path(sys.argv[3]).read_text())[k];prev=json.loads(Path(sys.argv[4]).read_text())['maps'][k]['gameOnlyCandidateAndReference']['actual']
def rows(n):return [json.loads(x)for x in(P/n).read_text().splitlines()]
def h(z):return hashlib.sha256(json.dumps(z,sort_keys=True,separators=(',',':')).encode()).hexdigest()
line=rows('actual-native-lineage.ndjson');st=[z for z in line if z['kind']in ('actual-native-D0','actual-native-day')];org=rows('actual-organic-payment-days.ndjson');gra=rows('actual-proven-low-grazes.ndjson');de=rows('actual-detrital-energy.ndjson')
assert (len(st),len(org),len(gra),len(de))==(44,43,43,43);dl=331200;end=404399;D=9600;B=1199
assert line[-1]['noExpiry']is False and line[-1]['individualF0']==100 and line[-1]['lastTick']==end and line[-1]['deadline']==dl and line[-1]['observerOffOnD1Exact']
assert len([v for v in line if v['kind']=='actual-native-D1-observer-off'and v['physical']==st[1]['physical']])==1
assert all(z['physical']['stats'][25:27]==st[0]['physical']['stats'][25:27]for z in st)
Tr=json.loads((P/'actual-terminal-trial.json').read_text());R=Tr['records'];assert not Tr['no_expiry'] and not Tr['rest'] and Tr['cooldown']==0
assert all(r['species']=='Plant'and r['birth']==B and r['parent']is None and not r['arrival']for r in R[:100])
first=None;visits=collections.Counter();own=collections.defaultdict(set);sites=set();children=collections.defaultdict(list);m=0;nb=0
for i,r in enumerate(R):
 if r['parent']is not None and not r['arrival']:children[r['parent']].append(i)
for i,(d,g,o)in enumerate(zip(de,gra,org)):
 start,stop=st[i]['physical']['tick'],st[i+1]['physical']['tick'];assert all(z['startTick']==start and z['endTick']==stop for z in (d,g,o))
 for v in d['actualPaid']:
  t=v['tick'];eid=v['mite'];a,b,A,C=v['miteBefore'],v['donorBefore'],v['miteAfter'],v['donorAfter'];assert start<t<=stop and R[eid]['species']=='Mite'and R[eid]['birth']<=t<=(R[eid]['finish']or[end])[0]
  assert v['existingWarmUnfinishedCeiling']==96 and v['donorTemperature']>0 and a[0]==15 and b[0]==23 and a[1]<72 and b[2]<=92
  assert A==[a[0],a[1]+8,a[2],a[3]] and C==[b[0],b[1],b[2]+4,b[3]]
  assert v['existingSpareNCriterionOnly']==(a[2]>>4==0 and b[1]>>4>=2)
  si,sj=v['site'],v['donorSite'];assert max(abs(si//300-sj//300),abs(si%300-sj%300))==1
  first=t if first is None else min(first,t);m+=1;sites.add(sj);nb+=int(v['existingSpareNCriterionOnly'])
  for label in ['all']+(['crossedEnergy72']if a[1]<72<=A[1]else[])+(['crossed72WithOriginalWAndN']if a[1]<72<=A[1]and min(a[2]&15,a[2]>>4)>0 else[])+(['EwnConditionWouldPermitSpareNNotPaid']if v['existingSpareNCriterionOnly']else[])+(['D10to12']if 97199<t<=116399 else[])+(['D10to20']if 97199<t<=193199 else[]):
   visits[label]+=1;own[label].add(eid)
def exactPrefix(a,H,key):
 same=0;prior=0
 for z in a:
  t=z['physical']['tick']if key=='stateAndLineage'else z['endTick'];matched=h(z)==H[key][str(t)];same+=int(matched)
  if first is None or t<first:assert matched;prior+=1
 return {'beforeFirstPaidCheckedExact':prior,'allExactRows':same,'allRows':len(a)}
recheck=dict(state=exactPrefix(st,H,'stateAndLineage'),ordinaryOrganicMineral=exactPrefix(org,H,'realPaidOrganicMineral'),genuineLowGraze=exactPrefix(gra,H,'realPaidLowGraze'))
seed={i:r for i,r in enumerate(R)if r['species']=='Seed'and r['parent']is not None};fse={i:r for i,r in seed.items()if r['parent']in range(100)};g1={i:r for i,r in enumerate(R)if r['species']=='Plant'and r['parent']in fse};g1se={i:r for i,r in seed.items()if r['parent']in g1};g2={i:r for i,r in enumerate(R)if r['species']=='Plant'and r['parent']in g1se}
assert {(i,v['birth'],v['parent'])for i,v in fse.items()}=={(q['seedId'],q['birthTick'],q['parentF0'])for q in st[-1]['lineage']['directF0SeedIds']}
assert {v['parent']for v in g1.values()}=={i for i,v in fse.items()if (v['finish']or[0,None])[1]=='Germinated'}
mites={i:v for i,v in enumerate(R)if v['species']=='Mite'};mi=[i for i,v in mites.items()if v['parent']is not None];assert all(R[mites[i]['parent']]['species']=='Mite'and not mites[i]['arrival']for i in mi)
norm=sum(v['birth']<=dl for v in fse.values());assert norm==st[-1]['lineage']['directF0SeedCountByNormalDeadline']
stats=st[-1]['physical']['stats'];now=dict(normalDeadlineDirectF0Seeds=norm,allParentTrueSeedIDs=len(seed),trueG1Germinated=len(g1),trueG1AliveD42=sum(not v['finish']for v in g1.values()),allMiteRealDirectChildren=len(mi),meanF0ObservedOrFinishedDays=sum((v['finish']or[end])[0]-v['birth']for v in R[:100])/100/D,F0TerminalFates=dict(collections.Counter((v['finish']or[0,'living'])[1]for v in R[:100])),D42Grass=stats[11],D42Mites=stats[15],D42Predators=stats[24],D42Liquid=st[-1]['physical']['water'][0],organicPaymentsTotal=sum(y['paid']for y in org),secondReservePayments=sum(y['secondReservePaid']for y in org))
assert set(now)==set(prev)
print(json.dumps(dict(scene=k,referenceOriginal=H['originalArtifact'],firstActualPaidTick=first,allPaidEvents=m,actualMiteRecipients=len(own['all']),actualDifferentDonorGridSites=len(sites),truePaidDecayAdvance=m*4,actualEnergyReceived=m*8,actualMineralReceivedFromThisRule=0,actualWaterReceivedFromThisRule=0,actualPaidMealCategories={q:[v,len(own[q])]for q,v in visits.items()},sourcePreviouslyStoredSpareNEventsOnlyNotTransferred=nb,originalPrefix=recheck,prior=prev,new=now,genuineG1Seeds=len(g1se),genuineNewG2=len(g2),d10Through20ActualMiteBirths=sum(97199<mites[i]['birth']<=193199 for i in mi),D10D17D20Mites=[st[j]['physical']['stats'][15]for j in (10,17,20)],allLowPlantPayments=sum(g['count']for g in gra),notLIFE120=True,notMite100FounderAcceptance=True,noCounterfactualOffspringCredited=True),indent=2))
