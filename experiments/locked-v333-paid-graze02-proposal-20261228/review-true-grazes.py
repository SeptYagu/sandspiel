#!/usr/bin/env python3
"""Actual new field versus precommitted intact #133 second reserve: treatment is the existing paid low-graze alone. Only read game data."""
from pathlib import Path
import sys,json,hashlib,collections
P,base,ref,scene=map(str,sys.argv[1:5]);P=Path(P);M=json.loads(Path(base).read_text())[scene];H=json.loads(Path(ref).read_text())[scene]
def rows(n):return list(map(json.loads,(P/n).read_text().splitlines()))
def ch(r):return hashlib.sha256(json.dumps(r,sort_keys=True,separators=(',',':'),ensure_ascii=True).encode()).hexdigest()
raw=rows('actual-native-lineage.ndjson');states=[r for r in raw if r['kind']in('actual-native-D0','actual-native-day')];payments=rows('actual-organic-payment-days.ndjson');links=rows('actual-proven-low-grazes.ndjson');D0=1199;end=404399;dl=331200;day=9600
assert len(states)==44 and len(payments)==len(links)==43 and len(raw)==46
assert H['artifact']==M['artifact'] and H['ZIPsha256']==M['originalZIPsha256'] and H['actualNativeArm']=='second'
crit=raw[-1];assert crit['noExpiry']is False and crit['individualF0']==100 and crit['lastTick']==end and crit['deadline']==dl and crit['observerOffOnD1Exact']
d1=[r for r in raw if r['kind']=='actual-native-D1-observer-off'];assert len(d1)==1 and d1[0]['physical']==states[1]['physical']
T=json.loads((P/'actual-terminal-trial.json').read_text());assert T['no_expiry']is False;R=T['records'];assert all(r['species']=='Plant'and r['birth']==D0 and r['parent']is None and not r['arrival']for r in R[:100])
opened=M['metrics']['opening'];assert states[0]['physical']['cellsSha']==opened['physicalCells'] and states[0]['physical']['birthSha']==opened['birth'];assert all(s['physical']['stats'][25:27]==opened['wholeStock']for s in states)
seed={i:r for i,r in enumerate(R)if r['species']=='Seed'and r['parent']is not None};mine={i:r for i,r in seed.items()if r['parent']<100}
assert {(i,r['birth'],r['parent'])for i,r in mine.items()}=={(r['seedId'],r['birthTick'],r['parentF0'])for r in states[-1]['lineage']['directF0SeedIds']}
g1={i:r for i,r in enumerate(R)if r['species']=='Plant'and r['parent']in mine};assert {v['parent']for v in g1.values()}=={i for i,v in mine.items()if (v['finish']or[0,None])[1]=='Germinated'}
f0_seeds=sum(r['birth']<=dl for r in mine.values());assert f0_seeds==states[-1]['lineage']['directF0SeedCountByNormalDeadline']
def group(i):return 'F0'if i<100 else 'G1'if i in g1 else 'OtherPlant'
biteCounts=collections.Counter();energy=collections.Counter();water=collections.Counter();mineral=collections.Counter()
owners=collections.defaultdict(dict);eat_ids=set();first=None;prev=D0;totalN=0;totalExtra=0
for ix,(z,pp)in enumerate(zip(links,payments)):
 en=states[ix+1]['physical']['tick'];assert (z['startTick'],z['endTick'])==(prev,en)==(pp['startTick'],pp['endTick'])
 assert z['count']==len(z['actualPaidGrazes'])and pp['paid']==len(pp['actualPayments'])
 actualExtra=0
 for pp0 in pp['actualPayments']:
  assert prev<pp0['tick']<=en and pp0['rootMineralBefore']in (0,1)and pp0['rootMineralAfter']==pp0['rootMineralBefore']+1 and pp0['donorMineralAfter']==pp0['donorMineralBefore']-1
  actualExtra+=int(pp0['rootMineralBefore']==1)
 assert actualExtra==pp['secondReservePaid'];totalN+=pp['paid'];totalExtra+=actualExtra
 for r in z['actualPaidGrazes']:
  t=r['tick'];assert prev<t<=en;first=t if first is None else min(first,t)
  ei,pi=r['eater'],r['plant'];a,b=r['eaterBefore'],r['plantBefore'];c,d=r['eaterAfter'],r['plantAfter']
  assert a[0]==c[0]==15 and b[0]==d[0]==11 and R[ei]['species']=='Mite'and R[pi]['species']=='Plant'
  for i in (ei,pi):assert R[i]['birth']<=t<=(R[i]['finish']or[end])[0]
  ae,aw,an=a[1],a[2]&15,a[2]>>4;be,bw,bn=b[1],b[2]&15,b[2]>>4
  bite=min(24,100-ae,be-22);dw=min(bw,1,6-aw);dn=min(bn,1,14-an)
  assert 23<=be<46 and an>0 and (aw>0 or bw>0) and bite>0 and ae+bite>=72
  assert (r['biteE'],r['waterPaid'],r['storedMineralPaid'])==(bite,dw,dn)
  assert c==[a[0],ae+bite,(an+dn)*16+aw+dw,a[3]]and d==[b[0],be-bite,(bn-dn)*16+bw-dw,b[3]]and d[1]>=22
  g=group(pi);biteCounts[g]+=1;energy[g]+=bite;water[g]+=dw;mineral[g]+=dn;eat_ids.add(ei);owners[g][pi]=min(t,owners[g].get(pi,t))
 prev=en
assert totalN==crit['actualPaidOrganicMinerals']and totalExtra==crit['actualSecondReservePays']
nc=pc=0;firstDifferent=None
for s,h in zip(states,H['states']):
 t=s['physical']['tick'];assert t==h['tick'];same=ch(s)==h['fullCanonicalSHA256']
 if first is None or t<first:assert same
 if firstDifferent is None and not same:firstDifferent=t
 nc+=int(same)
for s,h in zip(payments,H['payments']):
 t=s['endTick'];assert t==h['endTick'];same=ch(s)==h['fullCanonicalSHA256']
 if first is None or t<first:assert same
 pc+=int(same)
assert ch(states[0])==H['states'][0]['fullCanonicalSHA256']
f0=[int((r['finish']or[end])[0])-r['birth'] for r in R[:100]]
assert all(x>=0 for x in f0)
mites={i:r for i,r in enumerate(R)if r['species']=='Mite'};m_children={i:r for i,r in mites.items()if r['parent']is not None and R[r['parent']]['species']=='Mite'and not r['arrival']}
now=dict(normalDeadlineDirectF0Seeds=f0_seeds,allParentTrueSeedIDs=len(seed),trueG1Germinated=len(g1),trueG1AliveD42=sum(r['finish']is None for r in g1.values()),allMiteRealDirectChildren=len(m_children),meanF0ObservedOrFinishedDays=sum(f0)/len(f0)/day,F0TerminalFates=dict(collections.Counter((r['finish']or[0,'living'])[1]for r in R[:100])),D42Grass=states[-1]['physical']['stats'][11],D42Mites=states[-1]['physical']['stats'][15],D42Predators=states[-1]['physical']['stats'][24],D42Liquid=states[-1]['physical']['water'][0],organicPaymentsTotal=totalN,secondReservePayments=totalExtra)
prior=M['metrics']['secondReserve']
life={}
for g,oo in owners.items():
 life[g]=dict(uniquePaidPlants=len(oo),survivingAtLeast8MoreTicksAfterFirstPayment=sum((R[i]['finish']or[end])[0]>=t+8 for i,t in oo.items()),survivingAtLeast1MoreDayAfterFirstPayment=sum((R[i]['finish']or[end])[0]>=t+day for i,t in oo.items()),uniqueRealBotanicalChildrenLater=sum(v['parent']in oo and v['birth']>oo[v['parent']]for v in seed.values()),D42Alive=sum(R[i]['finish']is None for i in oo))
print(json.dumps(dict(scene=scene,originalBaselineRun=H['run'],originalBaselineArtifact=H['artifact'],scope='Fresh actual prior #133 second reserve vs only existing finite low-graze additionally enabled, identical funded opening, no global or per-bite causal life/seed attribution',baseline={k:prior[k]for k in now},actual=now,firstNewActualPartialBite=first,firstDifferentFullSample=firstDifferent,wholeFullStateLineageRowsExact=nc,wholeOrganicPaymentRowsExact=pc,allSamplesBeforeFirstNewPhysicalPaymentExact=True,actualPaidGrazeEventsByRealRecipientPlant=dict(biteCounts),actualEnergyFromPlant=dict(energy),actualWaterFromPlant=dict(water),actualStoredMineralFromPlant=dict(mineral),uniqueEaters=len(eat_ids),actualLongerObservationOfPaidOwners=life,notLIFE120=True,notMite100FounderAcceptance=True),indent=2))
