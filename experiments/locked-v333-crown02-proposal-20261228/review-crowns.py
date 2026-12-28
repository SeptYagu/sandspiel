"""Actual old cap displacement, old identity and genuine new payable crown seed. Optional local prior comparison. No production claim."""
import json,sys,collections
from pathlib import Path
P=Path(sys.argv[1]);old=Path(sys.argv[2])if len(sys.argv)>2 else None;END=404399;DL=331200;B=1199;D=9600
def rows(p,n):return [json.loads(s)for s in(p/n).read_text().splitlines()]
def trial(p):return json.loads((p/'actual-terminal-trial.json').read_text())
L=rows(P,'actual-native-lineage.ndjson');states=[x for x in L if x['kind'] in ('actual-native-D0','actual-native-day','actual-native-D1-observer-off')];DAYS=[x for x in states if x['kind']!='actual-native-D1-observer-off']
Q=rows(P,'actual-crown-renewals.ndjson');assert len(states)==45 and len(DAYS)==44 and len(Q)==43 and L[-1]['lastTick']==END and not L[-1]['noExpiry'];assert states[1]['physical']==states[2]['physical']
assert all(y['physical']['stats'][25:27]==DAYS[0]['physical']['stats'][25:27]for y in DAYS)
tr=trial(P);assert tr['no_expiry']is False and not tr['rest'] and tr['cooldown']==0;R=tr['records'];assert all(v['species']=='Plant' and v['birth']==B and v['parent'] is None and not v['arrival']for v in R[:100])
groups=collections.Counter();oldcap=set();newids=set();paid_by=collections.defaultdict(set);allmov=[];first=None;gdays=collections.Counter()
for ix,z in enumerate(Q):
 st,en=DAYS[ix]['physical']['tick'],DAYS[ix+1]['physical']['tick'];assert z['startTick']==st and z['endTick']==en
 for q in z['actualRenewals']:
  t=q['tick'];p,oc,nc=q['parent'],q['oldSeed'],q['newSeed'];assert st<t<=en
  assert all(R[i]['birth']<=t<=(R[i]['finish']or[END])[0] for i in (p,oc,nc))
  assert R[p]['species']=='Plant' and R[oc]['species']==R[nc]['species']=='Seed' and oc!=nc and nc not in newids
  assert R[nc]['parent']==p and R[nc]['birth']==t and not R[nc]['arrival']
  oldcap.add(oc);newids.add(nc);first=t if first is None else min(t,first);allmov.append(q)
  a,b=q['oldBefore'],q['oldAfter'];assert a[:3]==b[:3]and a[0]==19
  e,w,n=q['actualPaidHeadBeforeEWN'];assert q['headAfter'][:3]==[19,min(e,30),n*16+w]
  bed=q['bedBefore'];assert bed[0] in (22,23)
  bw,bn=(bed[1]&15,bed[1]>>4)if bed[0]==23 else (bed[2],bed[1]);assert (bw,bn)==(q['bedW'],q['bedN'])and bw>0 and bn>0
  if bn<2:assert q['side'] and q['side']['state'][1]>0 and q['side']['temperature']>0
  else:assert q['side']is None
  j,k,s=q['target'],q['landingBed'],q['oldCapSite'];assert j%300==s%300 and abs(j//300-s//300)==1 and k>=j+2 and k//300==j//300
  group='F0'if p<100 else'other';groups[group]+=1;paid_by[group].add(p);gdays[str((t-B+D-1)//D)]+=1
def summary(rr):
 seeds={i:r for i,r in enumerate(rr)if r['species']=='Seed'and r['parent']is not None};f0={i:r for i,r in seeds.items()if r['parent']in range(100)};g1={i:r for i,r in enumerate(rr)if r['species']=='Plant'and r['parent']in f0};s1={i:r for i,r in seeds.items()if r['parent']in g1};g2={i:r for i,r in enumerate(rr)if r['species']=='Plant'and r['parent']in s1};mites={i:r for i,r in enumerate(rr)if r['species']=='Mite'};return dict(realF0SeedCountBeforeNormalLimit=sum(r['birth']<=DL for r in f0.values()),allParentSeedIDs=len(seeds),trueG1Germinated=len(g1),trueG1AliveD42=sum(not r['finish']for r in g1.values()),trueG1ProducedSeeds=len(s1),trueG2Germinated=len(g2),allRealMiteBirths=sum(r['parent']in mites and not r['arrival']for r in mites.values()),actualMitesAliveD42=sum(not r['finish']for r in mites.values()),F0MeanLifetimeDays=sum((r['finish']or[END])[0]-r['birth']for r in rr[:100])/100/D)
new=summary(R);assert new['realF0SeedCountBeforeNormalLimit']==DAYS[-1]['lineage']['directF0SeedCountByNormalDeadline']
o=dict(onlyActualAdditionalCrownMoves=len(allmov),actualUniqueOldSeedIDs=len(oldcap),actualUniqueNewSeedIDs=len(newids),firstActualCrownTick=first,trueNewSeedParents={k:[v,len(paid_by[k])]for k,v in groups.items()},actualOldSeedTerminalOutcomes=dict(collections.Counter((R[i]['finish']or[0,'living'])[1]for i in oldcap)),actualNewSeedTerminalOutcomes=dict(collections.Counter((R[i]['finish']or[0,'living'])[1]for i in newids)),actualRenewalsByPhysicalDay=gdays,actual=new,wholePhysicalStocksConserved=True)
if old is not None:
 rr=trial(old)['records'];o['prior']=summary(rr);re={}
 for n in ('actual-native-lineage.ndjson','actual-organic-payment-days.ndjson','actual-proven-low-grazes.ndjson','actual-detrital-energy.ndjson'):
  a,b=rows(P,n),rows(old,n)
  if n=='actual-native-lineage.ndjson':a=[x for x in a if x['kind']!='actual-complete'];b=[x for x in b if x['kind']!='actual-complete']
  assert len(a)==len(b);same=0
  for x,y in zip(a,b):
   t=x['physical']['tick']if n=='actual-native-lineage.ndjson'else x['endTick']
   if first is None or t<first:assert x==y;same+=1
  re[n]=same
 if first is None:assert R==rr
 o['directlyMatchedOriginalRowsBeforeFirstNewIntervention']=re
 print(json.dumps(o,indent=2))
else:print(json.dumps(o,indent=2))
