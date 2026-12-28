"""Real wet-soil secondary mineral payment and complete native current ecology. Optional local comparison to earlier intact field."""
from pathlib import Path
import json,sys,collections
P=Path(sys.argv[1]);BASE=Path(sys.argv[2])if len(sys.argv)>2 else None;D=9600;B=1199;END=404399;DL=331200
def read(p,n):return [json.loads(s)for s in(p/n).read_text().splitlines()]
def tr(p):return json.loads((p/'actual-terminal-trial.json').read_text())
R=tr(P);assert not R['no_expiry']and not R['rest']and R['cooldown']==0;rr=R['records']
z=read(P,'actual-native-lineage.ndjson');snap=[q for q in z if q['kind']in ('actual-native-D0','actual-native-day')];assert len(snap)==44 and snap[0]['physical']['tick']==B and snap[-1]['physical']['tick']==END and z[-1]['individualF0']==100 and z[-1]['deadline']==DL and z[-1]['observerOffOnD1Exact'];assert [q['physical']for q in z if q['kind']=='actual-native-D1-observer-off']==[snap[1]['physical']]
assert all(q['physical']['stats'][25:27]==snap[0]['physical']['stats'][25:27]for q in snap)
assert all(q['species']=='Plant'and not q['arrival']and q['parent'] is None and q['birth']==B for q in rr[:100])
orig=[q for q in rr if q['species']=='Seed'];germ={i for i,q in enumerate(rr)if q['species']=='Seed'and q['parent']in range(100)};g1={i for i,q in enumerate(rr)if q['species']=='Plant'and q['parent']in germ}
payments=read(P,'actual-secondary-soil-n.ndjson');assert len(payments)==43;events=[];counts=collections.Counter();owners=collections.defaultdict(set);daily=collections.Counter();first=None
for k,q in enumerate(payments):
 st=snap[k]['physical']['tick'];ed=snap[k+1]['physical']['tick'];assert(q['startTick'],q['endTick'])==(st,ed)
 for x in q['actualSecondarySoilMinerals']:
  t,i,j,d=x['tick'],x['rootSite'],x['transitSite'],x['donorSite'];owner=x['owner'];a,b,c,e,f=(x[n]for n in ('rootBefore','transit','donorBefore','rootAfter','donorAfter'))
  assert st<t<=ed and rr[owner]['species']=='Plant'and rr[owner]['birth']<=t<=(rr[owner]['finish']or[END])[0]
  assert a[0]==e[0]==11 and b[0]==c[0]==f[0]==22 and a[2]&15>0 and a[2]>>4==0 and b[1]==0 and b[2]>0 and c[1]>=2 and c[2]>0 and x['transitTemperature']>0 and x['donorTemperature']>0
  assert e==[a[0],a[1],a[2]+16,a[3]]and f==[c[0],c[1]-1,c[2],c[3]]and f[1]>0
  assert (j//300,j%300)in ((i//300,i%300+1),(i//300-1,i%300),(i//300+1,i%300))
  assert (d//300,d%300)in ((j//300,j%300+1),(j//300-1,j%300),(j//300+1,j%300))
  label='F0'if owner<100 else'G1'if owner in g1 else'other'
  counts[label]+=1;owners[label].add(owner);daily[str((t-B+D-1)//D)]+=1;events.append(x);first=t if first is None else min(first,t)
def ecology(r,ss):
 f0={i:q for i,q in enumerate(r)if q['species']=='Seed' and q['parent']in range(100)};g={i:q for i,q in enumerate(r)if q['species']=='Plant'and q['parent']in f0};f1={i:q for i,q in enumerate(r)if q['species']=='Seed' and q['parent']in g};g2={i:q for i,q in enumerate(r)if q['species']=='Plant'and q['parent']in f1};mites={i:q for i,q in enumerate(r)if q['species']=='Mite'}
 now=dict(realF0DirectNormalSeeds=sum(q['birth']<=DL for q in f0.values()),trueG1Germinated=len(g),trueG1AliveD42=sum(not q['finish']for q in g.values()),trueG1SeedBirths=len(f1),trueG2Germinated=len(g2),allTrueMiteChildren=sum(q['parent']in mites and not q['arrival']for q in mites.values()),F0MeanObservedDays=sum((q['finish']or[END])[0]-q['birth']for q in r[:100])/D/100,D42AllGrass=ss[-1]['physical']['stats'][11],D42Mites=ss[-1]['physical']['stats'][15],D42Predators=ss[-1]['physical']['stats'][24],D42Liquid=ss[-1]['physical']['water'][0]);assert now['realF0DirectNormalSeeds']==ss[-1]['lineage']['directF0SeedCountByNormalDeadline'];return now
later=collections.defaultdict(list)
for i,q in enumerate(rr):
 if q['species']=='Seed' and q['parent'] is not None and not q['arrival']:later[q['parent']].append(q['birth'])
first_owner={}
for x in events:
 i=x['owner'];first_owner[i]=min(x['tick'],first_owner.get(i,x['tick']))
group_details={k:dict(actualPayments=counts[k],uniqueRootOwners=len(oo),actualDirectSeedsLater=sum(t>first_owner[i]for i in oo for t in later[i]))for k,oo in owners.items()}
o=dict(actualPaid=len(events),distinctRealRootOwners=len(first_owner),uniqueSoilDonorPositions=len({x['donorSite']for x in events}),firstActualNewPayment=first,actualByFounderGeneration=group_details,actualByDay=daily,actualDonorsRetainedLastMineralExactlyOne=sum(x['donorAfter'][1]==1 for x in events),wholeStocksConserved=True,candidate=ecology(rr,snap),scope='Actual finite payment, not projected births or rescued owners. No LIFE120, no independently 100-fed mite-founder qualification, no formal release.')
if BASE:
 r0=tr(BASE)['records'];prior=[q for q in read(BASE,'actual-native-lineage.ndjson')if q['kind']in ('actual-native-D0','actual-native-day')];o['prior']=ecology(r0,prior);pfx={}
 for n in ('actual-native-lineage.ndjson','actual-organic-payment-days.ndjson','actual-proven-low-grazes.ndjson','actual-detrital-energy.ndjson','actual-crown-renewals.ndjson'):
  a,b=read(P,n),read(BASE,n)
  if n=='actual-native-lineage.ndjson':a=[q for q in a if q['kind']!='actual-complete'];b=[q for q in b if q['kind']!='actual-complete']
  assert len(a)==len(b);v=0
  for x,y in zip(a,b):
   t=x['physical']['tick']if n=='actual-native-lineage.ndjson'else x['endTick']
   if first is None or t<first:assert x==y;v+=1
  pfx[n]=v
 o['exactRawPriorSamplesUntilNewDebit']=pfx
 if first is None:assert rr==r0
print(json.dumps(o,indent=2))
