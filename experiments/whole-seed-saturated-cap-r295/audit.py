'''Actual ordinary stock, archived broad intact cap and future narrower product source.
No generated ecological outcomes; direct whole identities and genuine native W/N.
'''
from pathlib import Path
import json,zipfile,hashlib,collections,sys
D=9600

def audit(v,mode='stock',prior=None):
 assert v['normalAge'] and v['untreated']==(mode in ('stock','external-stock'))
 I={x[0]:x for x in v['initialSeeds']};M={x[0]:x for x in v['originalParents']};S={x[0]:x for x in v['newRealDirectSeeds']};G={x[1]:x for x in v['realGerminatedDirectChildren']}
 assert len(I)==100 and len(M)==len({x[1]for x in M.values()})==len(v['originalParents']) and len(S)==len(v['newRealDirectSeeds']) and len(G)==len(v['realGerminatedDirectChildren']) and not set(I)&set(S)
 assert all(I[p][2]==[b,'Germinated'] for _,p,b,_ in M.values())
 assert all(p in M and M[p][2]<=b and (M[p][3]is None or b<=M[p][3][0])for _,p,b,_ in S.values())
 assert all(S[s][3]==[g[2],'Germinated']for s,g in G.items());days=v['days'];assert len(days)==57
 for k,x in enumerate(days):
  assert x['day']==k and x['tick']==days[0]['tick']+k*D and x['budget']==v['budget'];assert [sum(x['water']),sum(x['minerals'])]==v['budget']
 for s,g in G.items():
  if g[4]:assert (not g[4][1]or g[4][0]) and 7*D<=g[4][2]-g[2]<8*D
 if prior:
  for k in ('budget','opening','identicalBrushPlacementSHA'):assert v[k]==prior[k]
  assert days[0]==prior['days'][0] and [x[:2]for x in I.values()]==[x[:2]for x in prior['initialSeeds']]
 key='r293' if mode in ('active','persistent','hydration') else 'r235';ev=v[key+'Chutes']if mode!='external-stock'else [];own=v[key+'FounderAge7']if mode!='external-stock'else {};moved=[];allpaid=set();direct=set();excluded=[]
 for k,q in own.items():
  root,food,t=q;assert int(k)in M and (not food or root) and 7*D<=t-M[int(k)][2]<8*D;assert M[int(k)][3]is None or t<M[int(k)][3][0]
 for q in ev:
  t=q['tick'];o=q['owner'];i=q['source'];j=q['gap'];k=q['bed'];cap=q['upper'];bed=q['bedCell'];new=q['seedId'];assert days[0]['tick']<=t<=days[-1]['tick'] and t>q['oldBirth'] and t>=q['parentBirth'] and cap['species']=='Seed' and q['lower']['species']=='Plant' and q['gapCell']['species']=='Empty' and abs(i-1-j)==450 and k//450==j//450 and k-j>=2
  assert all(3<=q[tkey]<=42 for tkey in ('bedTemp','landingTemp')) and q['oldStamp']>0 and (q['oldFinish']is None or q['oldFinish'][0]>=t)
  assert bed['species']in ('Soil','Organic');n,w=(bed['ra'],bed['rb'])if bed['species']=='Soil'else (bed['ra']>>4,bed['ra']&15);assert n>0 and w>0
  if q['oldId']in S:assert [q['oldParent'],q['oldBirth'],q['oldFinish']]==S[q['oldId']][1:] and not q['oldArrival']
  if mode in ('active','persistent','hydration'):
   land=k-1;expected_side_positions=[j for j in (land-450,land+450)if 0<=j<450*450]
   sides=q['landingSideRows'];assert [r[0]for r in sides]==expected_side_positions
   expected_side=next((j for j,c,t in sides if c['species']=='Soil'and c['ra']>0 and t>0),None)if n<2 else None
   allowed=n>=2 or expected_side is not None
   assert q['actualMineralAtFirstPhysicalBed']==n and q['actualAdjacentMineralSource']==expected_side and q['scopeMineralAllowed']==allowed
   if mode in ('persistent','hydration'):
    age=((t//1200)%65535+1+65535-q['oldStamp'])%65535
    assert age==q['actualCapAgePhases'] and (age>=4)==q['scopePersistentlyLodged'] and age>0
    if mode=='hydration':
     assert q['actualCapWater']==(cap['rb']&15) and q['scopeHydrationAllowed']==((cap['rb']&15)<6 or age>=4)
     allowed=allowed and q['scopeHydrationAllowed']
    else:allowed=allowed and age>=4
   assert (new is not None)==allowed
  elif mode=='stock':assert new is None
  else:assert new is not None
  if mode in ('active','persistent','hydration') and not allowed:excluded.append(q)
  if new is None:continue
  assert new not in allpaid and new!=q['oldId'] and (q['newFinish']is None or q['newFinish'][0]>=t);allpaid.add(new);moved.append(q)
  if o in M:assert q['parentBirth']==M[o][2] and S[new][1:3]==[o,t];direct.add(new)
 assert direct==allpaid&S.keys()
 def children(ids):return {'germs':len(ids),'rooted7':sum(bool(G[k][4]and G[k][4][0])for k in ids),'edible7':sum(bool(G[k][4]and G[k][4][1])for k in ids),'endAlive':sum(G[k][3]is None for k in ids),'detached':sum(bool(G[k][3]and G[k][3][1]=='Detached')for k in ids)}
 wins={}
 for lo,hi in ((1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)):
  a,b=days[lo-1],days[hi];meals=[q-p for p,q in zip(a['typedMeals'],b['typedMeals'])];assert min(meals)>=0;wins[f'{lo}-{hi}']={'actualMealEventsByType':meals,'miteBirths':b['miteBirths']-a['miteBirths'],'predatorBirths':b['predatorBirths']-a['predatorBirths'],'foliageDaySum':sum(x['foliage']for x in days[lo:hi+1]),'wetFertileSurfaceDaySum':sum(x['wetFertileSurface']for x in days[lo:hi+1])}
 result={'motherCount':len(M),'actualLifetimeTicks':sum((q[3][0]if q[3]else days[-1]['tick'])-q[2]for q in M.values()),'completeMaternalLives':sum(q[3]is not None for q in M.values()),'actualDirectSeeds':len(S),'maternalOwn7Edible':sum(bool(q[1])for q in own.values()),'G1':children(set(G)),'actualBroadPhysicalVisits':len(ev),'oldCapsMoved':len(moved),'actualRetainedOriginalF0ChildSeeds':len(direct),'paidNewDirectG1':children(direct&G.keys()),'excludedRealN1Visits':sum(not q['scopeMineralAllowed']for q in excluded) if mode in ('persistent','hydration')else len(excluded),'actualRealN1WithAdjacentMineral':sum(bool(mode in ('active','persistent','hydration')and q.get('actualAdjacentMineralSource')is not None)for q in moved),'originalGerminatedMovedCaps':sum(bool(q['oldFinish']and q['oldFinish'][1]=='Germinated')for q in moved),'newPaidWholeSeedFates':dict(collections.Counter(q['newFinish'][1]if q['newFinish']else 'Alive'for q in moved)),'windows':wins}
 if mode=='hydration':
  result.update(excludedSaturatedYoungActuallyFertileVisits=sum(q['scopeMineralAllowed'] and not q['scopeHydrationAllowed'] for q in excluded),distinctExcludedSaturatedYoungActuallyFertileCaps=len({q['oldId'] for q in excluded if q['scopeMineralAllowed'] and not q['scopeHydrationAllowed']}),actualMovedCapAgePhases=[q['actualCapAgePhases'] for q in moved],actualMovedCapWater=[q['actualCapWater'] for q in moved])
 if mode=='persistent':
  result.update(excludedYoungActuallyFertileVisits=sum(q['scopeMineralAllowed'] and not q['scopePersistentlyLodged'] for q in excluded),actualMovedCapAgePhases=[q['actualCapAgePhases']for q in moved],distinctExcludedYoungActuallyFertileCaps=len({q['oldId']for q in excluded if q['scopeMineralAllowed'] and not q['scopePersistentlyLodged']}))
 if mode=='external-stock':
  for k in ('maternalOwn7Edible','actualBroadPhysicalVisits','oldCapsMoved','actualRetainedOriginalF0ChildSeeds','paidNewDirectG1','excludedRealN1Visits','actualRealN1WithAdjacentMineral','originalGerminatedMovedCaps','newPaidWholeSeedFates'):result[k]=None
 return result

if __name__=='__main__':
 # Verify original actual broad and stock archive evidence, not a future field run.
 locks={}
 for p in sorted(Path('sand-r235b-evidence-20261224').glob('*-r235-*.zip')):
  if 'summary'in p.name:continue
  with zipfile.ZipFile(p)as z:
   assert z.testzip()is None;m={n:h for h,n in (l.split('  ./',1)for l in z.read('evidence.sha256').decode().splitlines())};assert set(m)==set(z.namelist())-{'evidence.sha256'} and all(hashlib.sha256(z.read(n)).hexdigest()==h for n,h in m.items())
   o=json.loads(z.read('base.json'));b=json.loads(z.read('chute.json'));case=o['case']+'-'+o['arm'];a=audit(o);r=audit(b,'broad',o);actual=json.loads(z.read('result.json'));assert a['actualDirectSeeds']==actual['base']['direct'] and r['actualDirectSeeds']==actual['chute']['direct'] and a['actualLifetimeTicks']==actual['base']['normalLifetimeTicks'] and r['actualLifetimeTicks']==actual['chute']['normalLifetimeTicks'] and a['G1']['germs']==actual['base']['trueGerm'] and r['G1']['germs']==actual['chute']['trueGerm']
   locks[case]={'artifactId':int(p.name.split('-')[0]),'zipSHA':hashlib.sha256(p.read_bytes()).hexdigest(),'stockSHA':m['base.json'],'broadSHA':m['chute.json'],'openingSHA':m['opening.json'],'sourceSHA':m['source'],'resultSHA':m['result.json']};print(case,a['actualDirectSeeds'],r['actualDirectSeeds'],a['G1'],r['G1'],'actual cap moved',r['oldCapsMoved'])
 print(json.dumps(locks,indent=2,sort_keys=True))
