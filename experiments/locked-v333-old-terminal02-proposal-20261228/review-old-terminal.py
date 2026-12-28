"""Independently reconstruct actual natural old age, real paid new head seeds and whole native truth; optionally compare local originals."""
import json,sys,collections
from pathlib import Path
P=Path(sys.argv[1]);O=Path(sys.argv[2])if len(sys.argv)>2 else None;END=404399;DL=331200;B=1199;D=9600
def rows(p,n):return [json.loads(x)for x in(p/n).read_text().splitlines()]
def term(p):
 v=json.loads((p/'actual-terminal-trial.json').read_text());assert not v['no_expiry']and not v['rest']and v['cooldown']==0;return v['records']
R=term(P);assert all(v['species']=='Plant'and v['birth']==B and v['parent']is None and not v['arrival']for v in R[:100])
L=rows(P,'actual-native-lineage.ndjson');ss=[x for x in L if x['kind']in ('actual-native-D0','actual-native-day')];assert len(ss)==44 and ss[0]['physical']['tick']==B and ss[-1]['physical']['tick']==END and not L[-1]['noExpiry']and L[-1]['deadline']==DL and L[-1]['individualF0']==100;assert [x['physical']for x in L if x['kind']=='actual-native-D1-observer-off']==[ss[1]['physical']]
assert all(x['physical']['stats'][25:27]==ss[0]['physical']['stats'][25:27]for x in ss)
p=rows(P,'actual-old-terminal-normalseeds.ndjson');assert len(p)==43;owners=collections.defaultdict(list);ids=set();first=None;groups=collections.Counter();actual=[]
for i,v in enumerate(p):
 a,b=ss[i]['physical']['tick'],ss[i+1]['physical']['tick'];assert (v['startTick'],v['endTick'])==(a,b)
 for z in v['actualOldTerminalSeeds']:
  t,owner,seed,age,stamp=z['tick'],z['parent'],z['seedId'],z['physicalAgePhases'],z['parentOldBirthStamp'];assert a<t<=b and seed not in ids and t%8==0
  assert R[owner]['species']=='Plant' and R[owner]['birth']<=t<=(R[owner]['finish']or[END])[0]
  assert R[seed]['species']=='Seed'and R[seed]['parent']==owner and R[seed]['birth']==t and not R[seed]['arrival']
  jitter=(((stamp*0x97f4a7c1)&0xffffffff)>>16)%32;assert age==(((t//1200)%65535+1+65535-stamp)%65535)and 192+jitter<=age<256+jitter
  x,y=divmod(z['site'],300);assert 0<y<299 and (x+t//D)%4==0 and (t//8+x*13)%96==0
  assert z['headBefore'][0]==z['belowPlant'][0]==11;E,W,N=z['paidHeadEWN'];assert E>=12 and z['seedAfter'][:3]==[19,min(E,30),16*N+W];assert z['aboveAdmitted'][0]in (0,4,20,21)
  first=t if first is None else min(first,t);owners[owner].append(seed);ids.add(seed);actual.append(z)
def summary(rr,states):
 f0={i:q for i,q in enumerate(rr)if q['species']=='Seed'and q['parent']in range(100)};g1={i:q for i,q in enumerate(rr)if q['species']=='Plant'and q['parent']in f0};s1={i:q for i,q in enumerate(rr)if q['species']=='Seed'and q['parent']in g1};g2={i:q for i,q in enumerate(rr)if q['species']=='Plant'and q['parent']in s1};mites={i:q for i,q in enumerate(rr)if q['species']=='Mite'};norm=sum(q['birth']<=DL for q in f0.values());assert norm==states[-1]['lineage']['directF0SeedCountByNormalDeadline']
 return dict(realF0DirectNormalSeeds=norm,F0SeedAfter30CompleteDaysUntilNormalDeadline=sum(B+30*D<q['birth']<=DL for q in f0.values()),trueG1Germinated=len(g1),trueG1AliveD42=sum(not q['finish']for q in g1.values()),trueG1SeedBirths=len(s1),trueG2Germinated=len(g2),allTrueMiteChildren=sum(q['parent']in mites and not q['arrival']for q in mites.values()),F0MeanObservedDays=sum((q['finish']or[END])[0]-q['birth']for q in rr[:100])/D/100,D42Grass=states[-1]['physical']['stats'][11],D42Mites=states[-1]['physical']['stats'][15],D42Liquid=states[-1]['physical']['water'][0])
g1parents={i for i,q in enumerate(R)if q['species']=='Plant'and q['parent']is not None and R[q['parent']]['species']=='Seed'and R[q['parent']]['parent']in range(100)}
detail={}
for k in ('F0','G1','other'):
 own={i for i in owners if ('F0'if i<100 else'G1'if i in g1parents else'other')==k};kids={i for m in own for i in owners[m]};newg={i for i,v in enumerate(R)if v['species']=='Plant'and v['parent']in kids};assert len(newg)==sum((R[i]['finish']or[None,None])[1]=='Germinated'for i in kids)
 detail[k]=dict(actualOwners=len(own),actualNewOldHeadSeeds=len(kids),actualSeedsBornAfter30CompleteDaysBeforeFounderDeadline=sum(B+30*D<R[i]['birth']<=DL for i in kids),actualTerminalSeedFates=collections.Counter((R[i]['finish']or[None,'living'])[1]for i in kids),genuineDirectGerminatedChildren=len(newg),genuineDirectGerminationLivingD42=sum(not R[i]['finish']for i in newg))
o=dict(actualPaidOldTerminalSeeds=len(ids),actualDistinctRealParents=len(owners),actualFirstNewOldHeadTick=first,actualByTrueFounderGeneration=detail,candidate=summary(R,ss),scope='Actual finite old head conversion before the unchanged assigned expiry, not additional counterfactual seed count or production acceptance.')
if O is not None:
 r0=term(O);old=[q for q in rows(O,'actual-native-lineage.ndjson')if q['kind']in ('actual-native-D0','actual-native-day')];o['prior']=summary(r0,old);pfx={}
 for name in ('actual-native-lineage.ndjson','actual-organic-payment-days.ndjson','actual-proven-low-grazes.ndjson','actual-detrital-energy.ndjson','actual-crown-renewals.ndjson','actual-secondary-soil-n.ndjson'):
  a,b=rows(P,name),rows(O,name)
  if name=='actual-native-lineage.ndjson':a=[x for x in a if x['kind']!='actual-complete'];b=[x for x in b if x['kind']!='actual-complete']
  assert len(a)==len(b);n=0
  for x,y in zip(a,b):
   t=x['physical']['tick']if name=='actual-native-lineage.ndjson'else x['endTick']
   if first is None or t<first:assert x==y;n+=1
  pfx[name]=n
 o['actualOriginalFullRowsUntilFirstNewOldSeed']=pfx
 if first is None:assert r0==R
print(json.dumps(o,indent=2))
