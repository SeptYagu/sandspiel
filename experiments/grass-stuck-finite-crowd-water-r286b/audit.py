"""Real native packet and meal accounting reused for a proposed sole-soil-water refinement.
No new worlds; local self-test reads certified R256 original ZIPs only.
"""
from collections import Counter
import re,json,glob,sys,zipfile
D=9600
def audit(v,reference=None):
 assert v['normalAge'] and not v['untreated']
 day=v['days'];x=v['r239'];pd=x['days'];initial={q[0]:q for q in v['initialSeeds']};M={q[0]:q for q in v['originalParents']};S={q[0]:q for q in v['newRealDirectSeeds']};G={q[1]:q for q in v['realGerminatedDirectChildren']}
 assert len(initial)==100 and len(M)==len({q[1]for q in M.values()}) and len(S)==len(v['newRealDirectSeeds']) and len(G)==len(v['realGerminatedDirectChildren'])==len({q[0]for q in G.values()})
 assert all(initial[q[1]][2]==[q[2],'Germinated']for q in M.values())
 assert all(p in M and M[p][2]<=t and(not M[p][3]or t<=M[p][3][0])for k,p,t,z in S.values())
 for k,g in G.items():
  assert S[k][3]==[g[2],'Germinated']
  if g[4]:
   rt,food,t=g[4];assert(not food or rt)and 7*D<=t-g[2]<8*D
 if reference:
  for k in ('budget','opening','identicalBrushPlacementSHA'):assert v[k]==reference[k]
  assert day[0]==reference['days'][0] and [q[:2]for q in v['initialSeeds']]==[q[:2]for q in reference['initialSeeds']]
 assert len(day)==len(pd)==57
 for j,(a,b)in enumerate(zip(day,pd)):
  assert a['day']==b['day']==j and a['tick']==b['tick']==day[0]['tick']+j*D
  assert b['totalWQ']==[v['budget'][0],4*v['budget'][1]];co=b['coarse'];la=b['layerOnly']
  assert co==[sum(a['water']),sum(a['minerals'])] and [co[0]+la[0],4*co[1]+la[1]]==b['totalWQ'] and min(la)>=0 and re.fullmatch('[0-9a-f]{64}',b['physical'])
  assert la[1]==b['actual']['quarterInLayer']
 physical={};direc=set()
 for t,i,p,e,ids in x['packets']:
  assert e>=76 and len(ids)==len(set(ids))==4 and not set(physical).intersection(ids)
  for sid in ids:physical[sid]=(p,t)
  if p in M:
   assert all(S[k][1:3]==[p,t]for k in ids);direc.update(ids)
 assert direc==set(S)&set(physical) and len(physical)==pd[-1]['actual']['realBirths']
 qe=x['quarterEvents'];assert not qe['roots']and not qe['grownFull']and not qe['actualLateral']
 st={q[0]:q for q in qe['stockWholePayments']};sr={q[0]:q for q in v['r243']['settled']}
 assert len(st)==len(qe['stockWholePayments'])==len(sr)==len(v['r243']['settled']) and set(st)==set(sr)<=set(physical)
 unchangedW={};actualOwn={}
 for sid,pid,t,i,j,n,n2,w,w2 in st.values():
  q=sr[sid];assert q[:3]==[sid,pid,t]and q[5:]==[n,n2,w,w2] and i+1==j and n-n2==1
  gw,plantw=q[3:5];assert gw in (0,1)and plantw==gw+w-w2
  if w==w2:
   assert gw==plantw==1 and w in (0,1);unchangedW[sid]=w
  else:assert w-w2==1
  if sid in direc:assert G[sid][:3]==[pid,sid,t]
 oldOwn={q[1] for q in v['r251']['facts']['paid']};assert oldOwn=={sid for sid,w in unchangedW.items() if w==0}
 h=v['r256']['facts'];ready={q[1]:q for q in h['firstReady']};hit=set();preserved=set();r286=v.get('r286',{'mode':'historical','paid':[]});receipts={q[1]:q for q in r286['paid']};assert len(receipts)==len(r286['paid'])
 for r,siblings in h['paid']:
  t,s,pid,mom,i,j,occ,n,n2,w,w2,pre,post=r;assert s in ready and ready[s][0]<=t and i+1==j and pre!=post and s not in hit and 2<=occ<=4 and len(siblings)+1==occ
  assert st[s]==[s,pid,t,i,j,n,n2,w,w2] and physical[s][0]==mom
  assert len({q[2]for q in siblings})==len({tuple(q[:2])for q in siblings})==len(siblings)
  assert all(z!=s and z in physical and (a//2)*450+b//2==i for a,b,z in siblings)
  hit.add(s)
  if w==w2==1:
   assert s in receipts and sr[s][3:5]==[1,1];preserved.add(s)
   assert receipts[s]==[t,s,pid,mom,i,j,occ,1,1,n,n2,1,1,pre,post]
  else:assert w-w2==1 and s not in receipts
 assert preserved==set(receipts)=={sid for sid,w in unchangedW.items()if w==1};assert r286['mode']in ('preserve','last-or-two') or not preserved
 if r286['mode']=='last-or-two':assert all(row[9:11]==[1,0]or row[6]==2 for row in receipts.values())
 assert direc&set(st)==direc&set(G)
 meals=v['r244']['days'];assert len(meals)==57 and all(a['tick']==b['tick'] and a['meals'][:3]==b['typedMeals'][:3]for a,b in zip(meals,day))
 win={}
 for lo,hi in ((1,7),(8,14),(15,28),(29,42),(43,56),(15,56),(1,56)):
  a,b=day[lo-1],day[hi];A,B=meals[lo-1],meals[hi];tiny=pd[hi]['actual']['actualEaten']-pd[lo-1]['actual']['actualEaten'];assert tiny>=0;coarse=sum(B['calories'][:4])-sum(A['calories'][:4]);assert coarse>=0
  win[f'{lo}-{hi}']={'food':coarse+7*tiny,'leafMeals':B['meals'][0]-A['meals'][0],'leafEnergy':B['calories'][0]-A['calories'][0],'mites':b['miteBirths']-a['miteBirths'],'tiny':tiny}
 alive=sum(q[3]is None for q in G.values());roots=lambda ids,j:sum(bool(G[k][4]and G[k][4][j])for k in ids)
 def roots_stats(ids):
  a=set(ids)&set(G);return {'germs':len(a),'eligibleOwn7':sum(G[k][2]+7*D<=day[-1]['tick']for k in a),'rooted7':roots(a,0),'edible7':roots(a,1)}
 return {'parents':len(M),'complete':sum(q[3]is not None for q in M.values()),'direct':len(S),'germs':len(G),'lifetimeTicks':sum((q[3][0]if q[3]else day[-1]['tick'])-q[2]for q in M.values()),'rooted7':roots(G,0),'edible7':roots(G,1),'endG1':alive,'paid':len(hit),'sameSiblings':sum(len(q[1])for q in h['paid']),'paidF0':roots_stats(hit),'preservedWater':len(preserved),'preservedF0':roots_stats(preserved),'historicalExposureOwn1Bed1':sum(sr[s][3]==1 and st[s][-2]==1 for s in hit),'windows':win}
if __name__=='__main__':
 if len(sys.argv)>1:
  p=sys.argv[1];v=json.load(open(p));ref=json.load(open(sys.argv[2]))if len(sys.argv)>2 else None;print(json.dumps(audit(v,ref),indent=2,sort_keys=True));sys.exit()
 for f in sorted(glob.glob('sand-r256-evidence-20261224/*-r256-*.zip')):
  if 'summary' in f:continue
  z=zipfile.ZipFile(f);assert not z.testzip();hist=json.loads(z.read('result.json'))
  for arm in ('normal','stuck'):
   v=json.loads(z.read(arm+'.json'));r=audit(v);h=hist['arms'][arm];m=h['metric']
   for k in ('parents','complete','direct','germs','lifetimeTicks','rooted7','edible7'):assert r[k]==m[k],(k,r[k],m[k])
   for k,w in r['windows'].items():
    assert w['food']==h['inclusiveFood'][k]and w['leafMeals']==h['transactions'][k]['leafMeals']and w['leafEnergy']==h['transactions'][k]['leafEnergyActuallyDelivered']
    if k in m['windows']:assert w['mites']==m['windows'][k]['miteBirths']and w['tiny']==m['windows'][k]['independentTinyBites']
   print(hist['case'],arm,r['paid'],r['historicalExposureOwn1Bed1'],r['preservedWater'],r['rooted7'],r['windows']['29-42']['food'])
 print('All 8 certified archived historical controls reproduced; no new native simulation.')
