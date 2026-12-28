#!/usr/bin/env python3
"""Review new complete real native pair. Decreases, no paid receipts, or no offspring are valid outcomes; missing data are failures."""
import json,sys,collections,statistics,hashlib
from pathlib import Path
p=Path(sys.argv[1]);M=json.loads(Path(sys.argv[2]).read_text());scene=sys.argv[3];stamp=M[scene]
def rows(path):return list(map(json.loads,path.read_text().splitlines()))
def histogram(R,ids):
 f=collections.Counter((R[i]['finish']or[None,'still-live'])[1]for i in ids)
 return dict(sorted(f.items()))
def read(arm):
 q=p/arm
 L=rows(q/'actual-native-lineage.ndjson');day=[x for x in L if x['kind']in('actual-native-day','actual-native-D0')]
 finish=L[-1]; init=1199; deadline=331200;end=404399;points=sorted({init,deadline}|{init+j*9600 for j in range(1,43)})
 assert len(L)==46 and [w['physical']['tick']for w in day]==points
 assert {k:finish[k]for k in ['kind','arm','individualF0','noExpiry','deadline','lastTick','observerOffOnD1Exact']}=={'kind':'actual-complete','arm':arm,'individualF0':100,'noExpiry':False,'deadline':deadline,'lastTick':end,'observerOffOnD1Exact':True}
 d1=[r for r in L if r['kind']=='actual-native-D1-observer-off'];assert len(d1)==1 and d1[0]['physical']==day[1]['physical']
 assert day[0]['physical']['cellsSha']==stamp['physicalCells'] and day[0]['physical']['birthSha']==stamp['birth']
 data=json.loads((q/'actual-terminal-trial.json').read_text());assert data['no_expiry']is False;R=data['records']
 assert all(r['species']=='Plant' and r['parent']is None and not r['arrival'] and r['birth']==init for r in R[:100])
 by=[r for r in R[:100]]; seed={i:r for i,r in enumerate(R) if r['species']=='Seed' and r['parent']is not None}
 assert all(R[r['parent']]['species']=='Plant' and r['parent']<i and not r['arrival'] for i,r in seed.items())
 mine={i:r for i,r in seed.items() if r['parent']<100};on_time={i:r for i,r in mine.items()if r['birth']<=deadline}
 assert set((r['seedId'],r['parentF0'],r['birthTick'])for r in day[-1]['lineage']['directF0SeedIds'])=={(i,r['parent'],r['birth'])for i,r in mine.items()}
 assert len(on_time)==day[-1]['lineage']['directF0SeedCountByNormalDeadline']and len(seed)==day[-1]['lineage']['allParentTrueSeedIds']
 g1={i:r for i,r in enumerate(R)if r['species']=='Plant'and r['parent']in mine};germs={i for i,r in mine.items()if r['finish']and r['finish'][1]=='Germinated'}
 assert {r['parent']for r in g1.values()}==germs and len(g1)==len(germs)
 mites={i:r for i,r in enumerate(R)if r['species']=='Mite'}; mite_children={i:r for i,r in mites.items()if r['parent']is not None and R[r['parent']]['species']=='Mite'and not r['arrival']}
 fec=collections.Counter(r['parent']for r in mite_children.values());assert sum(fec.values())==len(mite_children)
 paid=rows(q/'actual-organic-payment-days.ndjson');assert len(paid)==43
 payments=[];extra=[]
 for j,r in enumerate(paid):
  assert (r['startTick'],r['endTick'])==(points[j],points[j+1])
  pp=r['actualPayments'];ex=[x for x in pp if x['rootMineralBefore']==1]
  assert len(ex)==r['secondReservePaid']and len(pp)==r['paid']
  for x in pp:
   i,t=x['owner'],x['tick'];assert r['startTick']<t<=r['endTick']and R[i]['species']=='Plant'and R[i]['birth']<=t<=(R[i]['finish']or[end])[0]
   assert x['donorMineralAfter']==x['donorMineralBefore']-1 and x['rootMineralAfter']==x['rootMineralBefore']+1 and x['rootMineralBefore']in([0]if arm=='root'else[0,1])
  payments.extend(pp);extra.extend(ex)
 assert len(payments)==finish['actualPaidOrganicMinerals']and len(extra)==finish['actualSecondReservePays']
 for d in day: assert d['physical']['stats'][25:27]==stamp['wholeStock']
 age={}
 for n in [1,3,7,14]:
  ticks=9600*n;eligible=[r for r in g1.values()if r['birth']<=end-ticks];age[str(n)]={'eligibleByFollowupWindow':len(eligible),'observedToAge':sum((r['finish']or[end])[0]-r['birth']>=ticks for r in eligible)}
 f0life=[((r['finish']or[end])[0]-r['birth'])/9600 for r in by]
 ss=collections.Counter(r['parent'] for r in on_time.values());st=[ss.get(i,0) for i in range(100)];assert sum(st)==len(on_time)
 return day,paid,extra,dict(normalDeadlineDirectF0Seeds=len(on_time),allParentTrueSeedIDs=len(seed),directF0ByMother=st,mothersAtLeastTen=sum(c>=10 for c in st),allF0SeedFates=histogram(R,mine),trueG1Germinated=len(germs),trueG1AliveD42=sum(g['finish']is None for g in g1.values()),trueG1FromF0AtDays=age,F0TerminalFates=histogram(R,range(100)),meanF0ObservedOrFinishedDays=statistics.mean(f0life),allF0Finished=all(r['finish']is not None for r in by),organicPaymentsTotal=len(payments),secondReservePayments=len(extra),extraPaymentsByTrueOwnerType=dict(collections.Counter('F0'if x['owner']<100 else 'G1'if x['owner']in g1 else 'OtherPlant' for x in extra)),allMiteRealDirectChildren=len(mite_children),naturalMiteArrivals=sum(bool(m['arrival'])for m in mites.values()),maxActualMiteDirectChildren=max(fec.values(),default=0),miteParentsWithTen=sum(x>=10 for x in fec.values()),D42Grass=day[-1]['physical']['stats'][11],D42Mites=day[-1]['physical']['stats'][15],D42Predators=day[-1]['physical']['stats'][24],D42Liquid=day[-1]['physical']['water'][0])
a,pa,_,sa=read('root');b,pb,ex,sb=read('second')
assert a[0]==b[0] and len(a)==len(b)==44
first=min((x['tick']for x in ex),default=None);du={}
for ra,rb in zip(a,b):
 t=ra['physical']['tick'];assert t==rb['physical']['tick']
 if first is None or t<first:assert ra==rb
 for k in ra['physical']:
  if k not in du and ra['physical'][k]!=rb['physical'][k]:du[k]=t
 if ra['lineage']!=rb['lineage'] and 'trueLineage'not in du:du['trueLineage']=t
for ra,rb in zip(pa,pb):
 if first is None or ra['endTick']<first:assert ra==rb
i0=sa['normalDeadlineDirectF0Seeds'];i1=sb['normalDeadlineDirectF0Seeds'];pairs=[y-x for x,y in zip(sa['directF0ByMother'],sb['directF0ByMother'])]
print(json.dumps(dict(scope='Fresh actual locked v333 native root-only vs second reserve; predeclared WORLD-02 terrain, same exact opening. Not a release, pooled target acceptance, or general field effect.',scene=scene,opening=stamp,normalDeadline=331200,rootOnly=sa,secondReserve=sb,firstActualExtraPayment=first,firstDifferentSampledTickByField=du,F0Outcome=dict(change=i1-i0,mothersUp=sum(v>0 for v in pairs),mothersDown=sum(v<0 for v in pairs),mothersTied=pairs.count(0)),realControls=dict(fullD0PairExact=True,D1TrackOnOffBothExact=True,eachArm44FullPhysicalLineageRows=True,eachArm43ClosedPaymentIntervals=True,actualF0NormalLifespanPreserved=True),notMite100MotherDenominator=True,notLIFE120=True),indent=2))
